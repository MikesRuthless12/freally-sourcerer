//! SRC-N12 — archive properties.
//!
//! The archive-peek extractor already opens these three formats to list
//! entry *names* for the content lens. What it throws away on the way
//! past is what this keeps: how many entries there are, how well they
//! compressed, whether opening one will ask for a password, and whether
//! this file is one piece of a set.
//!
//! Reading the central directory is all of it. No entry is decompressed
//! — `compression-ratio` divides two numbers the directory already
//! states, which is also why it is honest about a store-only archive
//! (ratio 1.0) rather than pretending to have measured something.

use std::io::BufReader;
use std::path::Path;

use crate::error::PropertyError;
use crate::map::PropertyMap;
use crate::registry::PropertyId;

use super::util::read_head;
use super::{ExtractOpts, Format};

/// Entries walked before the count is reported as a floor. The
/// archive-peek extractor uses the same ceiling for the same reason.
const MAX_ENTRIES: usize = 100_000;

pub(crate) fn extract(
    path: &Path,
    format: Format,
    opts: &ExtractOpts,
) -> Result<PropertyMap, PropertyError> {
    let mut props = PropertyMap::new();
    match format {
        Format::Zip => zip_archive(path, &mut props, opts)?,
        Format::SevenZ => sevenz(path, &mut props)?,
        Format::Tar => tar_archive(path, &mut props, opts)?,
        _ => {
            return Err(PropertyError::malformed(
                "archive",
                path,
                "format does not route here",
            ));
        }
    }
    if props.is_empty() {
        return Err(PropertyError::malformed(
            "archive",
            path,
            "no archive directory recognised",
        ));
    }
    props.insert(PropertyId::MultiVolume, is_multi_volume(path));
    Ok(props)
}

fn zip_archive(
    path: &Path,
    props: &mut PropertyMap,
    opts: &ExtractOpts,
) -> Result<(), PropertyError> {
    let file = std::fs::File::open(path).map_err(|e| PropertyError::io(path, e))?;
    let on_disk = file.metadata().map(|m| m.len()).unwrap_or(0);
    let mut zip = match zip::ZipArchive::new(BufReader::new(file)) {
        Ok(z) => z,
        Err(e) => return Err(PropertyError::malformed("zip", path, e.to_string())),
    };
    let count = zip.len();
    props.insert(PropertyId::EntryCount, count as i64);

    let mut uncompressed = 0u64;
    let mut encrypted = false;
    for i in 0..count.min(MAX_ENTRIES) {
        if i % 512 == 0 && opts.expired() {
            break;
        }
        // `by_index_raw` reads the directory entry without setting up a
        // decompressor — which also means an encrypted entry does not
        // fail here, it just reports that it is encrypted.
        let Ok(entry) = zip.by_index_raw(i) else {
            continue;
        };
        uncompressed = uncompressed.saturating_add(entry.size());
        encrypted |= entry.encrypted();
    }
    props.insert(PropertyId::UncompressedSize, uncompressed);
    props.insert(PropertyId::EncryptedArchive, encrypted);
    set_ratio(props, uncompressed, on_disk);
    Ok(())
}

fn sevenz(path: &Path, props: &mut PropertyMap) -> Result<(), PropertyError> {
    let file = std::fs::File::open(path).map_err(|e| PropertyError::io(path, e))?;
    let on_disk = file.metadata().map(|m| m.len()).unwrap_or(0);
    let mut reader = BufReader::new(file);
    // A 7z with an encrypted *header* cannot be listed without the
    // password. That failure is itself the answer: the archive is
    // encrypted, and the entry count is unknowable from here.
    //
    // Only a password failure says so. Any 7z that could not be read was
    // marked encrypted, so `encrypted-archive:yes` found every broken,
    // truncated or misnamed `.7z` (Gemini's review, B-31).
    let archive = match sevenz_rust2::Archive::read(&mut reader, &sevenz_rust2::Password::empty()) {
        Ok(a) => a,
        Err(sevenz_rust2::Error::PasswordRequired | sevenz_rust2::Error::MaybeBadPassword(_)) => {
            props.insert(PropertyId::EncryptedArchive, true);
            return Ok(());
        }
        Err(e) => return Err(PropertyError::malformed("7z", path, e.to_string())),
    };
    props.insert(PropertyId::EntryCount, archive.files.len() as i64);
    let uncompressed: u64 = archive
        .files
        .iter()
        .take(MAX_ENTRIES)
        .map(|f| f.size())
        .fold(0u64, |a, b| a.saturating_add(b));
    props.insert(PropertyId::UncompressedSize, uncompressed);
    props.insert(PropertyId::EncryptedArchive, false);
    set_ratio(props, uncompressed, on_disk);
    Ok(())
}

fn tar_archive(
    path: &Path,
    props: &mut PropertyMap,
    opts: &ExtractOpts,
) -> Result<(), PropertyError> {
    let file = std::fs::File::open(path).map_err(|e| PropertyError::io(path, e))?;
    let on_disk = file.metadata().map(|m| m.len()).unwrap_or(0);
    let mut archive = tar::Archive::new(BufReader::new(file));
    let Ok(entries) = archive.entries() else {
        return Err(PropertyError::malformed("tar", path, "no entry list"));
    };
    let mut count = 0i64;
    let mut uncompressed = 0u64;
    for (i, entry) in entries.take(MAX_ENTRIES).enumerate() {
        if i % 512 == 0 && opts.expired() {
            break;
        }
        let Ok(entry) = entry else { break };
        count += 1;
        uncompressed = uncompressed.saturating_add(entry.header().size().unwrap_or(0));
    }
    props.insert(PropertyId::EntryCount, count);
    props.insert(PropertyId::UncompressedSize, uncompressed);
    // A tar is not compressed. Saying so beats leaving the property
    // absent, because `compression-ratio:1` is a real query: "which of
    // these archives is not actually saving me anything".
    props.insert(PropertyId::EncryptedArchive, false);
    set_ratio(props, uncompressed, on_disk);
    Ok(())
}

/// Uncompressed bytes per byte on disk. Greater than one means the
/// archive saved space; exactly one means it stored.
fn set_ratio(props: &mut PropertyMap, uncompressed: u64, on_disk: u64) {
    if on_disk == 0 || uncompressed == 0 {
        return;
    }
    props.insert(
        PropertyId::CompressionRatio,
        uncompressed as f64 / on_disk as f64,
    );
}

/// Whether this file is one piece of a split archive.
///
/// Two signals, both cheap. The naming conventions — `.z01`, `.7z.001`,
/// `.part2.rar` — and, for zip specifically, the spanning signature
/// that a split archive carries in its first four bytes.
fn is_multi_volume(path: &Path) -> bool {
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().to_ascii_lowercase())
        .unwrap_or_default();
    let numbered_suffix = name
        .rsplit('.')
        .next()
        .is_some_and(|last| last.len() == 3 && last.chars().all(|c| c.is_ascii_digit()));
    if numbered_suffix || name.contains(".part") {
        return true;
    }
    // Siblings: `archive.zip` beside `archive.z01`.
    if let Some(stem) = path.file_stem() {
        let sibling = path.with_file_name(format!("{}.z01", stem.to_string_lossy()));
        if sibling.exists() {
            return true;
        }
    }
    // PK\x07\x08 — the spanning marker.
    matches!(read_head(path, 4).as_deref(), Ok(b"PK\x07\x08"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::extract::extract as extract_path;
    use crate::value::PropertyValue;
    use std::io::Write;
    use tempfile::TempDir;

    fn zip_file(dir: &TempDir, name: &str, entries: &[(&str, &[u8])]) -> std::path::PathBuf {
        let p = dir.path().join(name);
        let f = std::fs::File::create(&p).unwrap();
        let mut zip = zip::ZipWriter::new(f);
        let opts: zip::write::SimpleFileOptions = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated);
        for (entry_name, body) in entries {
            zip.start_file(*entry_name, opts).unwrap();
            zip.write_all(body).unwrap();
        }
        zip.finish().unwrap();
        p
    }

    #[test]
    fn a_password_protected_zip_says_so_without_opening_an_entry() {
        // Build 5, TASK-015. The encrypted flag (general purpose bit 0) set
        // in every local and central header, as a zip tool sets it: the
        // directory answers, and nothing is decrypted or extracted to.
        let dir = TempDir::new().unwrap();
        let p = zip_file(
            &dir,
            "locked.zip",
            &[("one.txt", b"alpha"), ("two.txt", b"bravo")],
        );
        let mut bytes = std::fs::read(&p).unwrap();
        for i in 0..bytes.len().saturating_sub(10) {
            match bytes[i..i + 4] {
                [0x50, 0x4B, 0x03, 0x04] => bytes[i + 6] |= 1,
                [0x50, 0x4B, 0x01, 0x02] => bytes[i + 8] |= 1,
                _ => {}
            }
        }
        std::fs::write(&p, &bytes).unwrap();
        let props = extract_path(&p).unwrap();
        assert_eq!(
            props.get(PropertyId::EncryptedArchive),
            Some(&PropertyValue::Bool(true))
        );
        assert_eq!(
            props.get(PropertyId::EntryCount),
            Some(&PropertyValue::Int(2))
        );
    }

    /// B-31 (Gemini, 2026-12-01): any 7z that could not be read was marked
    /// encrypted, so `encrypted-archive:yes` found every broken, truncated
    /// or misnamed `.7z`. Only a password failure says encrypted.
    #[test]
    fn a_7z_that_is_broken_or_misnamed_is_not_called_encrypted() {
        let dir = TempDir::new().unwrap();
        let renamed = dir.path().join("renamed.7z");
        std::fs::write(&renamed, b"just some notes, not an archive").unwrap();
        let real = dir.path().join("real.7z");
        let mut writer = sevenz_rust2::ArchiveWriter::create(&real).unwrap();
        writer
            .push_archive_entry(
                sevenz_rust2::ArchiveEntry::new_file("a.txt"),
                Some("alpha ".repeat(2000).as_bytes()),
            )
            .unwrap();
        writer.finish().unwrap();
        let bytes = std::fs::read(&real).unwrap();
        let truncated = dir.path().join("truncated.7z");
        std::fs::write(&truncated, &bytes[..bytes.len() / 2]).unwrap();
        for p in [&renamed, &truncated] {
            let props = extract_path(p).unwrap();
            assert_ne!(
                props.get(PropertyId::EncryptedArchive),
                Some(&PropertyValue::Bool(true)),
                "{}",
                p.display()
            );
        }

        // A real one, its header encrypted by default, still says so.
        let locked = dir.path().join("locked.7z");
        let mut writer = sevenz_rust2::ArchiveWriter::create(&locked).unwrap();
        writer.set_content_methods(vec![
            sevenz_rust2::encoder_options::AesEncoderOptions::new(sevenz_rust2::Password::new(
                "pw",
            ))
            .into(),
            sevenz_rust2::encoder_options::Lzma2Options::default().into(),
        ]);
        writer
            .push_archive_entry(
                sevenz_rust2::ArchiveEntry::new_file("secret.txt"),
                Some("secret ".repeat(100).as_bytes()),
            )
            .unwrap();
        writer.finish().unwrap();
        assert_eq!(
            extract_path(&locked)
                .unwrap()
                .get(PropertyId::EncryptedArchive),
            Some(&PropertyValue::Bool(true))
        );
    }

    #[test]
    fn a_7z_counts_its_entries_and_says_it_is_not_encrypted() {
        let dir = TempDir::new().unwrap();
        let p = dir.path().join("pack.7z");
        let mut writer = sevenz_rust2::ArchiveWriter::create(&p).unwrap();
        for (name, body) in [
            ("a.txt", "alpha ".repeat(2000)),
            ("b.txt", "bravo ".repeat(2000)),
        ] {
            writer
                .push_archive_entry(
                    sevenz_rust2::ArchiveEntry::new_file(name),
                    Some(body.as_bytes()),
                )
                .unwrap();
        }
        writer.finish().unwrap();
        let props = extract_path(&p).unwrap();
        assert_eq!(
            props.get(PropertyId::EntryCount),
            Some(&PropertyValue::Int(2))
        );
        assert_eq!(
            props.get(PropertyId::UncompressedSize),
            Some(&PropertyValue::Int(24_000))
        );
        assert_eq!(
            props.get(PropertyId::EncryptedArchive),
            Some(&PropertyValue::Bool(false))
        );
        assert!(
            matches!(props.get(PropertyId::CompressionRatio), Some(PropertyValue::Float(r)) if *r > 1.0),
            "{props:?}"
        );
        assert_eq!(
            props.get(PropertyId::MultiVolume),
            Some(&PropertyValue::Bool(false))
        );
    }

    #[test]
    fn zip_counts_entries_and_measures_the_ratio() {
        let dir = TempDir::new().unwrap();
        // Highly compressible content, so the ratio is unambiguous.
        let body = vec![b'a'; 100_000];
        let p = zip_file(&dir, "logs.zip", &[("one.txt", &body), ("two.txt", &body)]);
        let props = extract_path(&p).unwrap();
        assert_eq!(
            props.get(PropertyId::EntryCount),
            Some(&PropertyValue::Int(2))
        );
        assert_eq!(
            props.get(PropertyId::UncompressedSize),
            Some(&PropertyValue::Int(200_000))
        );
        assert_eq!(
            props.get(PropertyId::EncryptedArchive),
            Some(&PropertyValue::Bool(false))
        );
        let ratio = props
            .get(PropertyId::CompressionRatio)
            .and_then(PropertyValue::as_f64)
            .unwrap();
        assert!(ratio > 5.0, "ratio was {ratio}");
    }

    #[test]
    fn tar_counts_entries_without_a_ratio_worth_bragging_about() {
        let dir = TempDir::new().unwrap();
        let p = dir.path().join("bundle.tar");
        {
            let f = std::fs::File::create(&p).unwrap();
            let mut builder = tar::Builder::new(f);
            for name in ["a.txt", "b.txt", "c.txt"] {
                let body = b"contents";
                let mut header = tar::Header::new_gnu();
                header.set_size(body.len() as u64);
                header.set_mode(0o644);
                header.set_cksum();
                builder.append_data(&mut header, name, &body[..]).unwrap();
            }
            builder.finish().unwrap();
        }
        let props = extract_path(&p).unwrap();
        assert_eq!(
            props.get(PropertyId::EntryCount),
            Some(&PropertyValue::Int(3))
        );
        let ratio = props
            .get(PropertyId::CompressionRatio)
            .and_then(PropertyValue::as_f64)
            .unwrap();
        assert!(ratio < 1.0, "a tar adds padding; ratio was {ratio}");
    }

    #[test]
    fn multi_volume_is_detected_from_the_name() {
        let dir = TempDir::new().unwrap();
        assert!(is_multi_volume(&dir.path().join("big.7z.001")));
        assert!(is_multi_volume(&dir.path().join("big.part2.rar")));
        assert!(!is_multi_volume(&dir.path().join("plain.zip")));
    }

    #[test]
    fn multi_volume_is_detected_from_a_sibling_part() {
        let dir = TempDir::new().unwrap();
        let main = zip_file(&dir, "split.zip", &[("a", b"x")]);
        assert!(!is_multi_volume(&main));
        std::fs::write(dir.path().join("split.z01"), b"part").unwrap();
        assert!(is_multi_volume(&main));
    }

    #[test]
    fn a_file_that_is_not_a_zip_is_not_an_error() {
        let dir = TempDir::new().unwrap();
        let p = dir.path().join("fake.zip");
        std::fs::write(&p, b"not a zip at all").unwrap();
        assert!(extract_path(&p).unwrap().is_empty());
    }

    #[test]
    fn an_empty_zip_reports_zero_rather_than_nothing() {
        let dir = TempDir::new().unwrap();
        let p = zip_file(&dir, "empty.zip", &[]);
        let props = extract_path(&p).unwrap();
        assert_eq!(
            props.get(PropertyId::EntryCount),
            Some(&PropertyValue::Int(0))
        );
        // No ratio: dividing by an archive with no content would be a
        // number with no meaning.
        assert!(!props.contains(PropertyId::CompressionRatio));
    }
}
