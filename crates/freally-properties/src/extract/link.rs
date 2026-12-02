//! SRC-N11 — shortcut and link resolution.
//!
//! Three kinds of indirection, one pair of questions: where does this
//! point, and is what it points at still there.
//!
//! - **`.lnk`** — the Windows shell link binary format. The target can
//!   be recovered from `LinkInfo`'s local base path, and the arguments
//!   from the string-data block that follows it.
//! - **`.desktop`** — a freedesktop INI file whose `Exec=` line is the
//!   command, first token the program and the rest its arguments.
//! - **symlinks** — `read_link`, on every platform, whatever the file
//!   is called.
//!
//! `broken-link:` is the point of all three. A dangling shortcut looks
//! exactly like a working one in a file manager, and the only way to
//! find them is to ask every one of them.

use std::path::{Path, PathBuf};

use crate::error::PropertyError;
use crate::map::PropertyMap;
use crate::registry::PropertyId;

use super::util::{Bytes, cstr, read_head, utf16le_string};
use super::{ExtractOpts, Format};

/// A shell link is a few kilobytes. A `.desktop` is smaller.
const HEAD_BYTES: usize = 64 * 1024;

pub(crate) fn extract(
    path: &Path,
    format: Format,
    opts: &ExtractOpts,
) -> Result<PropertyMap, PropertyError> {
    let head = read_head(path, HEAD_BYTES)?;
    let mut props = PropertyMap::new();
    match format {
        Format::Lnk => lnk(&Bytes::new(&head), &mut props),
        Format::Desktop => desktop(&head, &mut props),
        _ => {
            return Err(PropertyError::malformed(
                "link",
                path,
                "format does not route here",
            ));
        }
    }
    if props.is_empty() {
        return Err(PropertyError::malformed(
            "link",
            path,
            "no link structure recognised",
        ));
    }
    mark_broken(path, &mut props);
    let _ = opts;
    Ok(props)
}

/// Properties for a path that is itself a symlink. Returns `None` for
/// everything else, including a broken `read_link` — the point of the
/// call is that a *dangling* symlink still answers.
pub(crate) fn symlink_properties(path: &Path) -> Option<PropertyMap> {
    let meta = std::fs::symlink_metadata(path).ok()?;
    if !meta.file_type().is_symlink() {
        return None;
    }
    let target = std::fs::read_link(path).ok()?;
    let mut props = PropertyMap::new();
    props.insert(PropertyId::LinkType, "symlink");
    props.insert_text(PropertyId::LinkTarget, target.to_string_lossy());
    // A relative target resolves against the link's own directory, not
    // against the process working directory — which is why this cannot
    // just call `Path::exists`.
    // A symlink's target is attacker-controlled too â one arrives that
    // way inside any archive the user unpacks. Same refusal, same
    // reason as `mark_broken`.
    if is_local_target(&target) {
        let resolved = if target.is_absolute() {
            target
        } else {
            path.parent().unwrap_or(Path::new("")).join(target)
        };
        props.insert(PropertyId::BrokenLink, !resolved.exists());
    }
    Some(props)
}

// ---------------------------------------------------------------- lnk

const HAS_LINK_TARGET_ID_LIST: u32 = 0x01;
const HAS_LINK_INFO: u32 = 0x02;
const HAS_NAME: u32 = 0x04;
const HAS_RELATIVE_PATH: u32 = 0x08;
const HAS_WORKING_DIR: u32 = 0x10;
const HAS_ARGUMENTS: u32 = 0x20;
const IS_UNICODE: u32 = 0x80;

fn lnk(b: &Bytes<'_>, props: &mut PropertyMap) {
    // HeaderSize is always 0x4C, and the CLSID is fixed. Both being
    // right is what distinguishes a shell link from a file that merely
    // ends in `.lnk`.
    if b.le_u32(0) != Some(0x4C) {
        return;
    }
    const LINK_CLSID: [u8; 16] = [
        0x01, 0x14, 0x02, 0x00, 0x00, 0x00, 0x00, 0x00, 0xC0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x46,
    ];
    if b.slice(4, 16) != Some(&LINK_CLSID) {
        return;
    }
    props.insert(PropertyId::LinkType, "lnk");

    let flags = b.le_u32(20).unwrap_or(0);
    let mut at = 0x4Cusize;

    if flags & HAS_LINK_TARGET_ID_LIST != 0 {
        let Some(size) = b.le_u16(at) else { return };
        at += 2 + size as usize;
    }

    if flags & HAS_LINK_INFO != 0 {
        let info = at;
        let Some(info_size) = b.le_u32(info) else {
            return;
        };
        let header_size = b.le_u32(info + 4).unwrap_or(0);
        // Offset 0x10 is the ANSI local base path; 0x1C is its Unicode
        // twin, present only in the extended header.
        let ansi_off = b.le_u32(info + 16).unwrap_or(0) as usize;
        if header_size >= 0x24 {
            let uni_off = b.le_u32(info + 28).unwrap_or(0) as usize;
            if uni_off != 0 {
                // an offset past the end underflowed the length (B-8)
                let from = info + uni_off;
                if let Some(rest) = b.slice(from, b.len().saturating_sub(from)) {
                    props.insert_text(PropertyId::LinkTarget, utf16le_string(rest));
                }
            }
        }
        if !props.contains(PropertyId::LinkTarget) && ansi_off != 0 {
            let from = info + ansi_off;
            if let Some(rest) = b.slice(from, b.len().saturating_sub(from)) {
                props.insert_text(PropertyId::LinkTarget, cstr(rest));
            }
        }
        at = info + info_size as usize;
    }

    // StringData, in the fixed order the flags are defined in. Each is
    // a character count followed by that many characters, and they are
    // not terminated — so a wrong count desynchronises the rest, which
    // is why every read is checked and a failure stops the walk.
    let unicode = flags & IS_UNICODE != 0;
    for (flag, id) in [
        (HAS_NAME, None),
        (HAS_RELATIVE_PATH, Some(PropertyId::LinkTarget)),
        (HAS_WORKING_DIR, None),
        (HAS_ARGUMENTS, Some(PropertyId::LinkArgs)),
    ] {
        if flags & flag == 0 {
            continue;
        }
        let Some(count) = b.le_u16(at).map(usize::from) else {
            return;
        };
        let bytes = if unicode { count * 2 } else { count };
        let Some(raw) = b.slice(at + 2, bytes) else {
            return;
        };
        let text = if unicode {
            // Not NUL-terminated: decode exactly `count` units.
            String::from_utf16_lossy(
                &raw.chunks_exact(2)
                    .map(|c| u16::from_le_bytes([c[0], c[1]]))
                    .collect::<Vec<_>>(),
            )
        } else {
            String::from_utf8_lossy(raw).to_string()
        };
        match id {
            // The relative path is a fallback: a link whose `LinkInfo`
            // named an absolute target keeps that answer.
            Some(PropertyId::LinkTarget) => {
                if !props.contains(PropertyId::LinkTarget) {
                    props.insert_text(PropertyId::LinkTarget, text);
                }
            }
            Some(other) => props.insert_text(other, text),
            None => {}
        }
        at += 2 + bytes;
    }
}

// ------------------------------------------------------------ desktop

fn desktop(body: &[u8], props: &mut PropertyMap) {
    let text = String::from_utf8_lossy(body);
    let mut in_entry = false;
    for line in text.lines() {
        let line = line.trim();
        if line.starts_with('[') {
            in_entry = line.eq_ignore_ascii_case("[Desktop Entry]");
            continue;
        }
        if !in_entry || line.starts_with('#') {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        // `Name[de]=` is a localised key; the unlocalised one is what
        // gets indexed.
        match key.trim() {
            "Exec" => {
                props.insert(PropertyId::LinkType, "desktop");
                let value = value.trim();
                // The program is the first token; the rest are its
                // arguments. Quoted programs with spaces are legal.
                let (program, args) = split_exec(value);
                props.insert_text(PropertyId::LinkTarget, program);
                props.insert_text(PropertyId::LinkArgs, args);
            }
            "Name" => props.insert_text(PropertyId::Title, value.trim()),
            "URL" => {
                props.insert(PropertyId::LinkType, "desktop");
                props.insert_text(PropertyId::LinkTarget, value.trim());
            }
            _ => {}
        }
    }
}

fn split_exec(value: &str) -> (String, String) {
    let value = value.trim();
    if let Some(rest) = value.strip_prefix('"') {
        if let Some(end) = rest.find('"') {
            return (rest[..end].to_string(), rest[end + 1..].trim().to_string());
        }
    }
    match value.split_once(char::is_whitespace) {
        Some((prog, args)) => (prog.to_string(), args.trim().to_string()),
        None => (value.to_string(), String::new()),
    }
}

/// Does this target name something on *this* machine?
///
/// A shortcut's target is bytes out of an untrusted file, and
/// `Path::exists` is `fs::metadata`, which on Windows hands a UNC path
/// straight to the SMB redirector: DNS lookup, TCP connect, and an
/// NTLM session setup that offers the logged-in user's credentials â
/// before anyone has clicked anything. Dropping a folder of `.lnk`
/// files pointing at `\attacker\s\x` into a watched directory would
/// otherwise make indexing itself the credential leak, one handshake
/// per file, which is the classic shell-link hash-leak primitive.
///
/// So `broken-link:` answers for local targets and declines for remote
/// ones. Declining leaves the property unset, which reads as "not
/// known" â the honest answer, since the only way to know would be to
/// make the call we are refusing to make.
fn is_local_target(target: &Path) -> bool {
    let s = target.as_os_str().to_string_lossy();
    // Windows reads a path whose first two characters are both
    // separators, `\` and `/` in any mix, as UNC (`\\host\s`,
    // `\/host\s`, `/\host\s`), a device (`\\.\`) or a verbatim path
    // (`\\?\UNC\`), never as a local one; this is its own rule
    // (RtlDetermineDosPathNameType_U), so no spelling slips past. `\\?\C:\`
    // is swept up with them; a verbatim path is not a thing a shortcut
    // carries, and refusing one costs a property nobody asked for. Any
    // other target is a drive path or resolves against the shortcut's
    // own folder, so it stays on the shortcut's own volume.
    let separator = |c: Option<char>| matches!(c, Some('\\' | '/'));
    let mut lead = s.chars();
    if separator(lead.next()) && separator(lead.next()) {
        return false;
    }
    // A `.desktop` `URL=` line, and anything else wearing a scheme.
    // `file://` included: resolving it is the same call by another name.
    !s.contains("://")
}

/// Decide whether a shortcut still points at something.
///
/// A `.desktop` `Exec=` names a program that is usually resolved
/// through `PATH`, so a bare name that is not a path is left alone
/// rather than reported broken — `broken-links:` must not fill up with
/// every launcher on the system.
fn mark_broken(path: &Path, props: &mut PropertyMap) {
    let Some(target) = props
        .get(PropertyId::LinkTarget)
        .and_then(|v| v.as_str())
        .map(PathBuf::from)
    else {
        return;
    };
    if target.as_os_str().is_empty() {
        return;
    }
    let looks_like_a_path = target.is_absolute() || target.components().count() > 1;
    if !looks_like_a_path {
        return;
    }
    if !is_local_target(&target) {
        return;
    }
    let resolved = if target.is_absolute() {
        target
    } else {
        path.parent().unwrap_or(Path::new("")).join(target)
    };
    props.insert(PropertyId::BrokenLink, !resolved.exists());
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::extract::extract as extract_path;
    use crate::value::PropertyValue;
    use tempfile::TempDir;

    /// B-8 (Gemini, 2026-12-01): a link-info offset past the end of the file
    /// underflowed `b.len() - (info + offset)` and panicked.
    #[test]
    fn a_link_info_offset_past_the_end_is_ignored() {
        let mut v = lnk_bytes("C:\\x", None);
        let info = 0x4C;
        v.truncate(info);
        v.extend_from_slice(&0x40u32.to_le_bytes()); // LinkInfoSize
        v.extend_from_slice(&0x24u32.to_le_bytes()); // LinkInfoHeaderSize (extended)
        v.resize(info + 0x24, 0);
        v[info + 16..info + 20].copy_from_slice(&0xFFFFu32.to_le_bytes()); // ANSI offset
        v[info + 28..info + 32].copy_from_slice(&0xFFFFu32.to_le_bytes()); // Unicode offset
        let mut props = PropertyMap::new();
        lnk(&Bytes::new(&v), &mut props);
        assert!(!props.contains(PropertyId::LinkTarget));
    }

    fn lnk_bytes(target: &str, args: Option<&str>) -> Vec<u8> {
        let mut v = Vec::new();
        v.extend_from_slice(&0x4Cu32.to_le_bytes());
        v.extend_from_slice(&[
            0x01, 0x14, 0x02, 0x00, 0x00, 0x00, 0x00, 0x00, 0xC0, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x46,
        ]);
        let flags = HAS_LINK_INFO | if args.is_some() { HAS_ARGUMENTS } else { 0 };
        v.extend_from_slice(&flags.to_le_bytes());
        v.resize(0x4C, 0);

        // LinkInfo: a basic (0x1C) header whose local base path follows
        // the fixed fields.
        let base_off = 0x1Cu32;
        let mut info = Vec::new();
        info.extend_from_slice(&0u32.to_le_bytes()); // size, patched below
        info.extend_from_slice(&0x1Cu32.to_le_bytes()); // header size
        info.extend_from_slice(&1u32.to_le_bytes()); // flags: volume id + base
        info.extend_from_slice(&0u32.to_le_bytes()); // volume id offset
        info.extend_from_slice(&base_off.to_le_bytes());
        info.extend_from_slice(&0u32.to_le_bytes()); // network offset
        info.extend_from_slice(&0u32.to_le_bytes()); // suffix offset
        info.extend_from_slice(target.as_bytes());
        info.push(0);
        let size = info.len() as u32;
        info[0..4].copy_from_slice(&size.to_le_bytes());
        v.extend_from_slice(&info);

        if let Some(args) = args {
            v.extend_from_slice(&(args.len() as u16).to_le_bytes());
            v.extend_from_slice(args.as_bytes());
        }
        v
    }

    #[test]
    fn lnk_reads_target_and_arguments() {
        let dir = TempDir::new().unwrap();
        let p = dir.path().join("App.lnk");
        std::fs::write(
            &p,
            lnk_bytes("C:\\Program Files\\App\\app.exe", Some("--fast")),
        )
        .unwrap();
        let props = extract_path(&p).unwrap();
        assert_eq!(
            props.get(PropertyId::LinkTarget),
            Some(&PropertyValue::Text(
                "C:\\Program Files\\App\\app.exe".into()
            ))
        );
        assert_eq!(
            props.get(PropertyId::LinkArgs),
            Some(&PropertyValue::Text("--fast".into()))
        );
        assert_eq!(
            props.get(PropertyId::LinkType),
            Some(&PropertyValue::Text("lnk".into()))
        );
        // The target does not exist, which is the whole point of the
        // property — but only Windows can say so about this one.
        //
        // `C:\Program Files\App\app.exe` is a single opaque component
        // to a Unix `Path`: not absolute, not multi-part, so
        // `mark_broken` declines it and the property is left unset.
        // That is the honest answer rather than a gap. A `.lnk` read
        // off a mounted share names a path on the machine it belongs
        // to, and "I cannot resolve this from here" is not "this link
        // is broken".
        #[cfg(windows)]
        assert_eq!(
            props.get(PropertyId::BrokenLink),
            Some(&PropertyValue::Bool(true))
        );
        #[cfg(not(windows))]
        assert_eq!(props.get(PropertyId::BrokenLink), None);
    }

    #[test]
    fn a_lnk_pointing_at_a_real_file_is_not_broken() {
        let dir = TempDir::new().unwrap();
        let real = dir.path().join("real.txt");
        std::fs::write(&real, b"here").unwrap();
        let p = dir.path().join("Real.lnk");
        std::fs::write(&p, lnk_bytes(&real.to_string_lossy(), None)).unwrap();
        assert_eq!(
            extract_path(&p).unwrap().get(PropertyId::BrokenLink),
            Some(&PropertyValue::Bool(false))
        );
    }

    #[test]
    fn a_file_named_lnk_that_is_not_a_shell_link_is_declined() {
        let dir = TempDir::new().unwrap();
        let p = dir.path().join("fake.lnk");
        std::fs::write(&p, b"just some text").unwrap();
        assert!(extract_path(&p).unwrap().is_empty());
    }

    #[test]
    fn desktop_splits_the_exec_line() {
        let dir = TempDir::new().unwrap();
        let p = dir.path().join("app.desktop");
        std::fs::write(
            &p,
            b"[Desktop Entry]\nType=Application\nName=Freally\nExec=/usr/bin/freally --search %U\n",
        )
        .unwrap();
        let props = extract_path(&p).unwrap();
        assert_eq!(
            props.get(PropertyId::LinkTarget),
            Some(&PropertyValue::Text("/usr/bin/freally".into()))
        );
        assert_eq!(
            props.get(PropertyId::LinkArgs),
            Some(&PropertyValue::Text("--search %U".into()))
        );
        assert_eq!(
            props.get(PropertyId::Title),
            Some(&PropertyValue::Text("Freally".into()))
        );
    }

    #[test]
    fn a_target_windows_reads_as_another_host_is_never_checked() {
        // Two leading separators, `\` and `/` in any mix, are UNC (or a
        // device or verbatim path) to Windows: checking one would offer
        // the user's credentials to that host (Build 4 closeout's
        // security review, 2026-11-17: `\/host\s\x` got past the guard).
        for remote in [
            r"\/host\s\x",
            r"/\host\s\x",
            r"\/.\UNC\host\s\x",
            r"/\?\UNC\host\s\x",
            r"\\host\s\x",
            "//host/s/x",
            r"\\?\UNC\host\s\x",
            "file://host/s/x",
            // Any scheme (Build 5, TASK-014): resolving a URL is a request.
            "http://host/s/x",
            "smb://host/s/x",
        ] {
            assert!(
                !is_local_target(Path::new(remote)),
                "{remote} was taken for local"
            );
        }
        for local in [
            r"C:\Program Files\App\app.exe",
            "C:/Program Files/App/app.exe",
            r"sub\x.txt",
            r"..\sibling\x.txt",
            "/usr/bin/freally",
            r"\Windows\notepad.exe",
        ] {
            assert!(is_local_target(Path::new(local)), "{local} was refused");
        }
    }

    #[test]
    fn a_shortcut_naming_another_host_with_mixed_slashes_is_not_checked() {
        // 127.0.0.1, so that the test, before the fix, reaches no other
        // machine either.
        let target = r"\/127.0.0.1\nothing\x";
        let dir = TempDir::new().unwrap();
        let desktop = dir.path().join("notes.desktop");
        std::fs::write(&desktop, format!("[Desktop Entry]\nExec={target}\n")).unwrap();
        let lnk = dir.path().join("notes.lnk");
        std::fs::write(&lnk, lnk_bytes(target, None)).unwrap();
        for p in [desktop, lnk] {
            let props = extract_path(&p).unwrap();
            assert_eq!(
                props.get(PropertyId::LinkTarget),
                Some(&PropertyValue::Text(target.into())),
                "{}",
                p.display()
            );
            assert!(
                !props.contains(PropertyId::BrokenLink),
                "{} was checked",
                p.display()
            );
        }
    }

    #[test]
    fn a_bare_program_name_is_not_reported_broken() {
        // `Exec=firefox` resolves through PATH. Calling it broken would
        // make `broken-links:` useless on a Linux desktop.
        let dir = TempDir::new().unwrap();
        let p = dir.path().join("browser.desktop");
        std::fs::write(&p, b"[Desktop Entry]\nExec=firefox %u\n").unwrap();
        let props = extract_path(&p).unwrap();
        assert_eq!(
            props.get(PropertyId::LinkTarget),
            Some(&PropertyValue::Text("firefox".into()))
        );
        assert!(!props.contains(PropertyId::BrokenLink));
    }

    #[test]
    fn keys_outside_the_desktop_entry_group_are_ignored() {
        let dir = TempDir::new().unwrap();
        let p = dir.path().join("multi.desktop");
        std::fs::write(
            &p,
            b"[Desktop Action new]\nExec=/bin/wrong\n[Desktop Entry]\nExec=/bin/right\n",
        )
        .unwrap();
        assert_eq!(
            extract_path(&p).unwrap().get(PropertyId::LinkTarget),
            Some(&PropertyValue::Text("/bin/right".into()))
        );
    }

    #[test]
    fn quoted_exec_programs_keep_their_spaces() {
        assert_eq!(
            split_exec("\"/opt/My App/run\" --now"),
            ("/opt/My App/run".to_string(), "--now".to_string())
        );
        assert_eq!(
            split_exec("/bin/ls"),
            ("/bin/ls".to_string(), String::new())
        );
    }

    #[cfg(unix)]
    #[test]
    fn a_dangling_symlink_answers_even_though_it_cannot_be_opened() {
        let dir = TempDir::new().unwrap();
        let link = dir.path().join("latest");
        std::os::unix::fs::symlink(dir.path().join("gone.txt"), &link).unwrap();
        let props = extract_path(&link).unwrap();
        assert_eq!(
            props.get(PropertyId::LinkType),
            Some(&PropertyValue::Text("symlink".into()))
        );
        assert_eq!(
            props.get(PropertyId::BrokenLink),
            Some(&PropertyValue::Bool(true))
        );
    }
}
