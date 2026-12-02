//! SRC-N10 — installer and package properties.
//!
//! Four formats, four containers, one set of answers: what is this
//! package called, what version is it, who built it, what architecture
//! is it for. "Which MSI is the v2.3 installer" should be a query.
//!
//! - **MSI** — a compound file holding a small relational database. The
//!   `msi` crate reads its `Property` table, which is where
//!   `ProductName` / `ProductVersion` / `Manufacturer` live. The
//!   SummaryInformation stream alone carries no version, which is why
//!   this is the one format here that uses a crate rather than a
//!   hand-rolled reader.
//! - **deb** — an `ar` archive whose second member is a compressed tar
//!   holding one RFC-822 `control` file.
//! - **rpm** — a lead, a signature header, and a header, each an index
//!   of tags into a data store.
//! - **pkg** — a xar archive whose table of contents is zlib-compressed
//!   XML naming the bundle identifier and version.

use std::io::Read;
use std::path::Path;

use crate::error::PropertyError;
use crate::map::PropertyMap;
use crate::registry::PropertyId;

use super::util::{Bytes, cstr, read_head};
use super::{ExtractOpts, Format};

/// A `control` file is a few hundred bytes; a TOC a few kilobytes. This
/// bound is what a decompressor is allowed to produce, so a package
/// that inflates to a terabyte stops here.
const MAX_INFLATED: u64 = 4 * 1024 * 1024;

pub(crate) fn extract(
    path: &Path,
    format: Format,
    opts: &ExtractOpts,
) -> Result<PropertyMap, PropertyError> {
    let mut props = PropertyMap::new();
    match format {
        Format::Msi => msi(path, &mut props),
        Format::Deb => deb(path, &mut props, opts)?,
        Format::Rpm => rpm(path, &mut props)?,
        Format::Pkg => pkg(path, &mut props)?,
        _ => {
            return Err(PropertyError::malformed(
                "package",
                path,
                "format does not route here",
            ));
        }
    }
    if props.is_empty() {
        return Err(PropertyError::malformed(
            "package",
            path,
            "no package metadata recognised",
        ));
    }
    Ok(props)
}

// ---------------------------------------------------------------- MSI

fn msi(path: &Path, props: &mut PropertyMap) {
    let Ok(mut package) = msi::open(path) else {
        return;
    };
    props.insert(PropertyId::PackageFormat, "msi");

    {
        let info = package.summary_info();
        if let Some(v) = info.author() {
            props.insert_text(PropertyId::PackageVendor, v);
        }
        if let Some(v) = info.subject() {
            props.insert_text(PropertyId::PackageName, v);
        }
        if let Some(v) = info.creating_application() {
            props.insert_text(PropertyId::CreatedWith, v);
        }
        if let Some(v) = info.arch() {
            props.insert_text(PropertyId::PackageArch, v);
        }
    }

    // The Property table is the authoritative source, and overwrites the
    // summary stream's guesses where the two disagree.
    if !package.has_table("Property") {
        return;
    }
    let Ok(rows) = package.select_rows(msi::Select::table("Property")) else {
        return;
    };
    for row in rows {
        if row.len() < 2 {
            continue;
        }
        let (Some(key), Some(value)) = (row[0].as_str(), row[1].as_str()) else {
            continue;
        };
        match key {
            "ProductName" => props.insert_text(PropertyId::PackageName, value),
            "ProductVersion" => props.insert_text(PropertyId::PackageVersion, value),
            "Manufacturer" => props.insert_text(PropertyId::PackageVendor, value),
            "ProductCode" => props.insert_text(PropertyId::BundleId, value),
            _ => {}
        }
    }
}

// ---------------------------------------------------------------- deb

fn deb(path: &Path, props: &mut PropertyMap, opts: &ExtractOpts) -> Result<(), PropertyError> {
    let body = read_head(path, 2 * 1024 * 1024)?;
    let b = Bytes::new(&body);
    if !b.starts_with(b"!<arch>\n") {
        return Ok(());
    }
    props.insert(PropertyId::PackageFormat, "deb");

    let mut at = 8usize;
    for _ in 0..32 {
        if opts.expired() {
            break;
        }
        let Some(name_raw) = b.slice(at, 16) else {
            break;
        };
        let Some(size_raw) = b.slice(at + 48, 10) else {
            break;
        };
        let name = cstr(name_raw);
        let name = name.trim().trim_end_matches('/');
        let Ok(size) = cstr(size_raw).trim().parse::<usize>() else {
            break;
        };
        let data_at = at + 60;

        if name.starts_with("control.tar") {
            if let Some(raw) = b.slice(data_at, size) {
                if let Some(tar) = decompress(name, raw) {
                    read_control_tar(&tar, props);
                }
            }
            break;
        }
        // `ar` pads every member to an even offset.
        let Some(next) = data_at.checked_add(size + (size & 1)) else {
            break;
        };
        at = next;
    }
    Ok(())
}

/// A `Write` that keeps at most `limit` bytes and refuses the rest, so a
/// decoder that writes into it stops at the cap.
struct Capped {
    out: Vec<u8>,
    limit: usize,
}

impl std::io::Write for Capped {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        let room = self.limit - self.out.len();
        if room == 0 && !buf.is_empty() {
            return Err(std::io::Error::other("inflated past the cap"));
        }
        let n = buf.len().min(room);
        self.out.extend_from_slice(&buf[..n]);
        Ok(n)
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

/// Inflate a `control.tar.*` member. Bounded so a decompression bomb
/// costs four megabytes rather than the machine.
fn decompress(name: &str, raw: &[u8]) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    match name.rsplit('.').next()? {
        "tar" => return Some(raw.to_vec()),
        "gz" => {
            let dec = flate2::read::GzDecoder::new(raw);
            dec.take(MAX_INFLATED).read_to_end(&mut out).ok()?;
        }
        "xz" => {
            let mut reader = std::io::BufReader::new(raw);
            // lzma-rs writes into a `Write`, so the cap is enforced as it
            // writes: a 2 MiB xz bomb used to inflate whole into memory and
            // only then be truncated (Gemini's review, S-11). Reaching the
            // cap is not a failure: the first MAX_INFLATED bytes are kept,
            // as the other formats' `take` keeps them.
            let mut capped = Capped {
                out: Vec::new(),
                limit: MAX_INFLATED as usize,
            };
            let done = lzma_rs::xz_decompress(&mut reader, &mut capped);
            if done.is_err() && capped.out.len() < capped.limit {
                return None;
            }
            out = capped.out;
        }
        "zst" => {
            let dec = zstd::stream::read::Decoder::new(raw).ok()?;
            dec.take(MAX_INFLATED).read_to_end(&mut out).ok()?;
        }
        _ => return None,
    }
    Some(out)
}

fn read_control_tar(tar: &[u8], props: &mut PropertyMap) {
    let mut archive = tar::Archive::new(std::io::Cursor::new(tar));
    let Ok(entries) = archive.entries() else {
        return;
    };
    for entry in entries.take(64).flatten() {
        let is_control = entry
            .path()
            .ok()
            .and_then(|p| p.file_name().map(|n| n == "control"))
            .unwrap_or(false);
        if !is_control {
            continue;
        }
        let mut text = String::new();
        if entry.take(256 * 1024).read_to_string(&mut text).is_ok() {
            read_control_fields(&text, props);
        }
        return;
    }
}

/// Debian control files are RFC-822: `Key: value`, with continuation
/// lines indented. Only the four single-line fields matter here.
fn read_control_fields(text: &str, props: &mut PropertyMap) {
    for line in text.lines() {
        if line.starts_with(' ') || line.starts_with('\t') {
            continue;
        }
        let Some((key, value)) = line.split_once(':') else {
            continue;
        };
        let value = value.trim();
        match key.trim().to_ascii_lowercase().as_str() {
            "package" => props.insert_text(PropertyId::PackageName, value),
            "version" => props.insert_text(PropertyId::PackageVersion, value),
            "architecture" => props.insert_text(PropertyId::PackageArch, value),
            "maintainer" => props.insert_text(PropertyId::PackageVendor, value),
            "description" => props.insert_text(PropertyId::Subject, value),
            _ => {}
        }
    }
}

// ---------------------------------------------------------------- rpm

const RPM_TAG_NAME: u32 = 1000;
const RPM_TAG_VERSION: u32 = 1001;
const RPM_TAG_RELEASE: u32 = 1002;
const RPM_TAG_SUMMARY: u32 = 1004;
const RPM_TAG_VENDOR: u32 = 1011;
const RPM_TAG_ARCH: u32 = 1022;

fn rpm(path: &Path, props: &mut PropertyMap) -> Result<(), PropertyError> {
    let body = read_head(path, 1024 * 1024)?;
    let b = Bytes::new(&body);
    if !b.starts_with(&[0xED, 0xAB, 0xEE, 0xDB]) {
        return Ok(());
    }
    props.insert(PropertyId::PackageFormat, "rpm");

    // Lead is a fixed 96 bytes, then the signature header, then the
    // real header — which starts on the next 8-byte boundary.
    let Some(sig_end) = header_end(&b, 96) else {
        return Ok(());
    };
    let header_at = (sig_end + 7) & !7;
    let mut version = None;
    let mut release = None;

    let Some((entries, store)) = header_index(&b, header_at) else {
        return Ok(());
    };
    for (tag, typ, offset) in entries {
        // 6 = STRING, 9 = I18NSTRING. Both are NUL-terminated in the
        // store; an array (8) starts with its first element there too.
        if !matches!(typ, 6 | 8 | 9) {
            continue;
        }
        let Some(rest) = b.slice(store + offset, b.len().saturating_sub(store + offset)) else {
            continue;
        };
        let value = cstr(rest);
        match tag {
            RPM_TAG_NAME => props.insert_text(PropertyId::PackageName, &value),
            RPM_TAG_VERSION => version = Some(value),
            RPM_TAG_RELEASE => release = Some(value),
            RPM_TAG_ARCH => props.insert_text(PropertyId::PackageArch, &value),
            RPM_TAG_VENDOR => props.insert_text(PropertyId::PackageVendor, &value),
            RPM_TAG_SUMMARY => props.insert_text(PropertyId::Subject, &value),
            _ => {}
        }
    }
    // RPM versions are conventionally written `version-release`, and
    // that is the string a user would type.
    if let Some(v) = version {
        let full = match release {
            Some(r) if !r.is_empty() => format!("{v}-{r}"),
            _ => v,
        };
        props.insert_text(PropertyId::PackageVersion, full);
    }
    Ok(())
}

/// One RPM header index entry: the tag, its type, and where its value
/// sits in the data store that follows the index.
type RpmIndexEntry = (u32, u32, usize);

/// Every index entry, plus where the data store begins.
fn header_index(b: &Bytes<'_>, at: usize) -> Option<(Vec<RpmIndexEntry>, usize)> {
    if b.slice(at, 3) != Some(&[0x8E, 0xAD, 0xE8]) {
        return None;
    }
    let count = b.be_u32(at + 8)? as usize;
    if count > 4_096 {
        return None;
    }
    let index_at = at + 16;
    let store = index_at + count * 16;
    let mut out = Vec::with_capacity(count);
    for i in 0..count {
        let e = index_at + i * 16;
        out.push((b.be_u32(e)?, b.be_u32(e + 4)?, b.be_u32(e + 8)? as usize));
    }
    Some((out, store))
}

/// End offset of the header that starts at `at`.
fn header_end(b: &Bytes<'_>, at: usize) -> Option<usize> {
    if b.slice(at, 3) != Some(&[0x8E, 0xAD, 0xE8]) {
        return None;
    }
    let count = b.be_u32(at + 8)? as usize;
    let size = b.be_u32(at + 12)? as usize;
    at.checked_add(16)?
        .checked_add(count * 16)?
        .checked_add(size)
}

// ---------------------------------------------------------------- pkg

fn pkg(path: &Path, props: &mut PropertyMap) -> Result<(), PropertyError> {
    let head = read_head(path, 1024 * 1024)?;
    let b = Bytes::new(&head);
    if !b.starts_with(b"xar!") {
        return Ok(());
    }
    props.insert(PropertyId::PackageFormat, "pkg");

    let header_size = b.be_u16(4).unwrap_or(28) as usize;
    let toc_compressed = b.be_u64(8).unwrap_or(0) as usize;
    let Some(raw) = b.slice(header_size, toc_compressed.min(head.len())) else {
        return Ok(());
    };
    let mut xml = Vec::new();
    if flate2::read::ZlibDecoder::new(raw)
        .take(MAX_INFLATED)
        .read_to_end(&mut xml)
        .is_err()
    {
        return Ok(());
    }
    read_pkg_toc(&xml, props);
    Ok(())
}

/// The TOC names the payload; `pkg-info` and `bundle` carry the two
/// things worth indexing.
fn read_pkg_toc(xml: &[u8], props: &mut PropertyMap) {
    use quick_xml::events::Event;
    use quick_xml::reader::Reader;

    let mut reader = Reader::from_reader(xml);
    let mut buf = Vec::new();
    let mut events = 0usize;
    loop {
        events += 1;
        if events > 100_000 {
            return;
        }
        let event = reader.read_event_into(&mut buf);
        let start = match &event {
            Ok(Event::Start(e)) | Ok(Event::Empty(e)) => e.clone(),
            Ok(Event::Eof) | Err(_) => return,
            _ => {
                buf.clear();
                continue;
            }
        };
        let name = start.name();
        let local = name.as_ref().rsplit(|&c| c == b':').next().unwrap_or(b"");
        if matches!(local, b"pkg-info" | b"bundle") {
            for attr in start.attributes().with_checks(false).flatten() {
                let value = String::from_utf8_lossy(&attr.value).to_string();
                match attr.key.as_ref() {
                    b"identifier" | b"id" | b"CFBundleIdentifier" => {
                        props.insert_text(PropertyId::BundleId, &value);
                        // A `.pkg` has no other name; the identifier is
                        // what Installer shows and what a user searches.
                        if !props.contains(PropertyId::PackageName) {
                            props.insert_text(PropertyId::PackageName, &value);
                        }
                    }
                    b"version" | b"CFBundleShortVersionString" => {
                        props.insert_text(PropertyId::PackageVersion, &value)
                    }
                    _ => {}
                }
            }
        }
        buf.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::extract::extract as extract_path;
    use crate::value::PropertyValue;
    use std::io::Write;

    /// S-11 (Gemini, 2026-12-01): an xz member that inflates far past the cap
    /// keeps its first MAX_INFLATED bytes and stops there, like the other
    /// formats, instead of inflating whole first.
    #[test]
    fn an_xz_bomb_stops_at_the_cap() {
        let big = vec![0u8; MAX_INFLATED as usize * 4];
        let mut xz = Vec::new();
        // lzma-rs' own encoder hardly compresses, so this is a long member
        // rather than a small bomb; the cap is the same either way.
        lzma_rs::xz_compress(&mut &big[..], &mut xz).unwrap();
        let out = decompress("control.tar.xz", &xz).expect("the head is kept");
        assert_eq!(out.len(), MAX_INFLATED as usize);
        // A small member comes back whole.
        let mut small = Vec::new();
        lzma_rs::xz_compress(&mut &b"hello"[..], &mut small).unwrap();
        assert_eq!(decompress("control.tar.xz", &small).unwrap(), b"hello");
        // The writer itself refuses past its cap.
        let mut capped = Capped {
            out: Vec::new(),
            limit: 3,
        };
        assert_eq!(capped.write(b"abcd").unwrap(), 3);
        assert!(capped.write(b"e").is_err());
    }
    use tempfile::TempDir;

    #[test]
    fn msi_reads_its_summary_and_its_property_table() {
        // Build 5, TASK-015: the summary stream gives the vendor and the
        // architecture; the Property table, authoritative, the name, the
        // version, the maker and the product code.
        let dir = TempDir::new().unwrap();
        let p = dir.path().join("setup.msi");
        let file = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(true)
            .open(&p)
            .unwrap();
        let mut package = msi::Package::create(msi::PackageType::Installer, file).unwrap();
        package.summary_info_mut().set_author("Summary Vendor");
        package.summary_info_mut().set_arch("x64");
        package
            .summary_info_mut()
            .set_creating_application("srcfx builder");
        package
            .create_table(
                "Property",
                vec![
                    msi::Column::build("Property").primary_key().id_string(72),
                    msi::Column::build("Value").nullable().formatted_string(0),
                ],
            )
            .unwrap();
        package
            .insert_rows(
                msi::Insert::into("Property")
                    .row(vec![
                        msi::Value::from("ProductName"),
                        msi::Value::from("Engine Tools"),
                    ])
                    .row(vec![
                        msi::Value::from("ProductVersion"),
                        msi::Value::from("2.4.1"),
                    ])
                    .row(vec![
                        msi::Value::from("Manufacturer"),
                        msi::Value::from("Lovelace Works"),
                    ])
                    .row(vec![
                        msi::Value::from("ProductCode"),
                        msi::Value::from("{8E5A3C1B-0F2D-4E6A-9B7C-1D2E3F4A5B6C}"),
                    ]),
            )
            .unwrap();
        package.flush().unwrap();
        drop(package);

        let props = extract_path(&p).unwrap();
        let text = |id| {
            props
                .get(id)
                .and_then(PropertyValue::as_str)
                .map(str::to_string)
        };
        assert_eq!(text(PropertyId::PackageFormat).as_deref(), Some("msi"));
        assert_eq!(
            text(PropertyId::PackageName).as_deref(),
            Some("Engine Tools")
        );
        assert_eq!(text(PropertyId::PackageVersion).as_deref(), Some("2.4.1"));
        // The table outranks the summary stream.
        assert_eq!(
            text(PropertyId::PackageVendor).as_deref(),
            Some("Lovelace Works")
        );
        assert_eq!(text(PropertyId::PackageArch).as_deref(), Some("x64"));
        assert_eq!(
            text(PropertyId::CreatedWith).as_deref(),
            Some("srcfx builder")
        );
        assert_eq!(
            text(PropertyId::BundleId).as_deref(),
            Some("{8E5A3C1B-0F2D-4E6A-9B7C-1D2E3F4A5B6C}")
        );
    }

    fn ar_member(name: &str, data: &[u8]) -> Vec<u8> {
        let mut v = Vec::new();
        v.extend_from_slice(format!("{name:<16}").as_bytes());
        v.extend_from_slice(b"0           "); // mtime
        v.extend_from_slice(b"0     "); // uid
        v.extend_from_slice(b"0     "); // gid
        v.extend_from_slice(b"100644  "); // mode
        v.extend_from_slice(format!("{:<10}", data.len()).as_bytes());
        v.extend_from_slice(b"`\n");
        v.extend_from_slice(data);
        if data.len() % 2 == 1 {
            v.push(b'\n');
        }
        v
    }

    fn control_tar_gz(control: &str) -> Vec<u8> {
        let mut tar_bytes = Vec::new();
        {
            let mut builder = tar::Builder::new(&mut tar_bytes);
            let mut header = tar::Header::new_gnu();
            header.set_size(control.len() as u64);
            header.set_mode(0o644);
            header.set_cksum();
            builder
                .append_data(&mut header, "./control", control.as_bytes())
                .unwrap();
            builder.finish().unwrap();
        }
        let mut enc = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
        enc.write_all(&tar_bytes).unwrap();
        enc.finish().unwrap()
    }

    #[test]
    fn deb_reads_its_control_file() {
        let dir = TempDir::new().unwrap();
        let control = "Package: freally-sourcerer\nVersion: 0.23.2\nArchitecture: amd64\n\
                       Maintainer: Mike Weaver <m@example.com>\nDescription: One search\n";
        let mut file = b"!<arch>\n".to_vec();
        file.extend(ar_member("debian-binary", b"2.0\n"));
        file.extend(ar_member("control.tar.gz", &control_tar_gz(control)));
        let p = dir.path().join("app.deb");
        std::fs::write(&p, &file).unwrap();

        let props = extract_path(&p).unwrap();
        assert_eq!(
            props.get(PropertyId::PackageName),
            Some(&PropertyValue::Text("freally-sourcerer".into()))
        );
        assert_eq!(
            props.get(PropertyId::PackageVersion),
            Some(&PropertyValue::Text("0.23.2".into()))
        );
        assert_eq!(
            props.get(PropertyId::PackageArch),
            Some(&PropertyValue::Text("amd64".into()))
        );
        assert_eq!(
            props.get(PropertyId::PackageFormat),
            Some(&PropertyValue::Text("deb".into()))
        );
    }

    #[test]
    fn control_continuation_lines_are_not_mistaken_for_fields() {
        let mut props = PropertyMap::new();
        read_control_fields(
            "Package: x\nDescription: short\n Version: not-a-field\n",
            &mut props,
        );
        assert!(!props.contains(PropertyId::PackageVersion));
    }

    fn rpm_header(entries: &[(u32, u32, &str)]) -> Vec<u8> {
        let mut store = Vec::new();
        let mut index = Vec::new();
        for (tag, typ, value) in entries {
            index.extend_from_slice(&tag.to_be_bytes());
            index.extend_from_slice(&typ.to_be_bytes());
            index.extend_from_slice(&(store.len() as u32).to_be_bytes());
            index.extend_from_slice(&1u32.to_be_bytes());
            store.extend_from_slice(value.as_bytes());
            store.push(0);
        }
        let mut v = vec![0x8E, 0xAD, 0xE8, 0x01, 0, 0, 0, 0];
        v.extend_from_slice(&(entries.len() as u32).to_be_bytes());
        v.extend_from_slice(&(store.len() as u32).to_be_bytes());
        v.extend_from_slice(&index);
        v.extend_from_slice(&store);
        v
    }

    #[test]
    fn rpm_reads_name_version_release_and_arch() {
        let dir = TempDir::new().unwrap();
        let mut file = vec![0u8; 96];
        file[0..4].copy_from_slice(&[0xED, 0xAB, 0xEE, 0xDB]);
        file.extend(rpm_header(&[(RPM_TAG_NAME, 6, "ignored-sig")]));
        while file.len() % 8 != 0 {
            file.push(0);
        }
        file.extend(rpm_header(&[
            (RPM_TAG_NAME, 6, "freally"),
            (RPM_TAG_VERSION, 6, "0.23.2"),
            (RPM_TAG_RELEASE, 6, "1.fc40"),
            (RPM_TAG_ARCH, 6, "x86_64"),
            (RPM_TAG_VENDOR, 6, "Havoc Software"),
        ]));
        let p = dir.path().join("app.rpm");
        std::fs::write(&p, &file).unwrap();

        let props = extract_path(&p).unwrap();
        assert_eq!(
            props.get(PropertyId::PackageName),
            Some(&PropertyValue::Text("freally".into()))
        );
        assert_eq!(
            props.get(PropertyId::PackageVersion),
            Some(&PropertyValue::Text("0.23.2-1.fc40".into()))
        );
        assert_eq!(
            props.get(PropertyId::PackageArch),
            Some(&PropertyValue::Text("x86_64".into()))
        );
    }

    #[test]
    fn pkg_reads_the_bundle_identifier_from_its_toc() {
        let dir = TempDir::new().unwrap();
        let toc =
            br#"<xar><toc><pkg-info identifier="com.havoc.freally" version="0.23.2"/></toc></xar>"#;
        let mut enc = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::fast());
        enc.write_all(toc).unwrap();
        let compressed = enc.finish().unwrap();

        let mut file = Vec::new();
        file.extend_from_slice(b"xar!");
        file.extend_from_slice(&28u16.to_be_bytes());
        file.extend_from_slice(&1u16.to_be_bytes());
        file.extend_from_slice(&(compressed.len() as u64).to_be_bytes());
        file.extend_from_slice(&(toc.len() as u64).to_be_bytes());
        file.extend_from_slice(&1u32.to_be_bytes());
        file.extend_from_slice(&compressed);

        let p = dir.path().join("installer.pkg");
        std::fs::write(&p, &file).unwrap();
        let props = extract_path(&p).unwrap();
        assert_eq!(
            props.get(PropertyId::BundleId),
            Some(&PropertyValue::Text("com.havoc.freally".into()))
        );
        assert_eq!(
            props.get(PropertyId::PackageVersion),
            Some(&PropertyValue::Text("0.23.2".into()))
        );
    }

    #[test]
    fn a_file_that_only_claims_to_be_a_package_is_not_an_error() {
        let dir = TempDir::new().unwrap();
        for name in ["fake.deb", "fake.rpm", "fake.pkg", "fake.msi"] {
            let p = dir.path().join(name);
            std::fs::write(&p, b"definitely not a package").unwrap();
            assert!(extract_path(&p).unwrap().is_empty(), "{name}");
        }
    }
}
