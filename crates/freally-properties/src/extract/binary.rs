//! SRC-N09 — executable and binary properties.
//!
//! Three object formats, one question each: what machine is this for
//! (`binary-type:arm64`), who shipped it (`company:`, `product-name:`,
//! `file-version:`), and is it signed (`signature:`, `publisher:` — see
//! [`super::signature`] for what each platform can honestly say).
//!
//! The version strings are Windows-only, because VERSIONINFO is a
//! Windows resource. ELF and Mach-O carry no equivalent: a version on
//! Linux is a package's property, which is SRC-N10.

use std::path::Path;

use crate::error::PropertyError;
use crate::map::PropertyMap;
use crate::registry::PropertyId;

use super::signature;
use super::util::{Bytes, read_at, read_head, utf16le_string};
use super::{ExtractOpts, Format};

/// Enough for the PE headers plus a generous section table, and for
/// every ELF / Mach-O header field this reads.
const HEAD_BYTES: usize = 64 * 1024;

/// Cap on the `.rsrc` section slice pulled in for VERSIONINFO. A real
/// version block is a few kilobytes; the rest of the section is icons.
const MAX_RSRC_BYTES: usize = 4 * 1024 * 1024;

pub(crate) fn extract(
    path: &Path,
    format: Format,
    opts: &ExtractOpts,
) -> Result<PropertyMap, PropertyError> {
    let head = read_head(path, HEAD_BYTES)?;
    let b = Bytes::new(&head);
    let mut props = PropertyMap::new();

    match format {
        Format::Pe => pe(path, &b, &mut props, opts),
        Format::Elf => elf(&b, &mut props),
        Format::MachO => macho(&b, &mut props),
        _ => {
            return Err(PropertyError::malformed(
                "binary",
                path,
                "format does not route here",
            ));
        }
    }

    if props.is_empty() {
        return Err(PropertyError::malformed(
            "binary",
            path,
            "no object header recognised",
        ));
    }
    Ok(props)
}

// ----------------------------------------------------------------- PE

fn pe(path: &Path, b: &Bytes<'_>, props: &mut PropertyMap, opts: &ExtractOpts) {
    if !b.starts_with(b"MZ") {
        return;
    }
    let Some(pe_off) = b.le_u32(0x3C).map(|v| v as usize) else {
        return;
    };
    if b.slice(pe_off, 4) != Some(b"PE\0\0") {
        return;
    }
    let coff = pe_off + 4;
    let Some(machine) = b.le_u16(coff) else {
        return;
    };
    props.insert(PropertyId::BinaryType, format!("PE {}", pe_arch(machine)));

    let sections = b.le_u16(coff + 2).unwrap_or(0) as usize;
    let opt_size = b.le_u16(coff + 16).unwrap_or(0) as usize;
    let opt = coff + 20;
    let magic = b.le_u16(opt).unwrap_or(0);
    // PE32 keeps 16 data directories at +96; PE32+ at +112, because six
    // of its header fields are 64-bit.
    let dir_base = match magic {
        0x20B => opt + 112,
        _ => opt + 96,
    };
    // Directory 4 is the certificate table. Unlike every other entry it
    // holds a *file offset*, not an RVA — it lives outside any section.
    let cert_size = b.le_u32(dir_base + 4 * 8 + 4).unwrap_or(0);
    // Directory 2 is the resource table, where VERSIONINFO lives.
    let rsrc_rva = b.le_u32(dir_base + 2 * 8).unwrap_or(0);

    // The real verdict when we are on Windows; the header-only reading
    // otherwise. `embedded` is a claim about the file, `valid` a claim
    // about the machine's trust store, and they are not the same claim.
    //
    // No certificate table, no signature: the header answers, and the
    // trust provider is not asked (found 2026-11-17: asked about a file it
    // would not take for a program, its refusal read as `invalid`).
    if cert_size == 0 {
        props.insert(PropertyId::Signature, signature::STATUS_UNSIGNED);
    } else {
        match signature::verify_pe(path) {
            Some((status, publisher)) => {
                props.insert(PropertyId::Signature, status);
                if let Some(p) = publisher {
                    props.insert_text(PropertyId::Publisher, p);
                }
            }
            None => props.insert(PropertyId::Signature, signature::STATUS_EMBEDDED),
        }
    }

    if rsrc_rva == 0 || opts.expired() {
        return;
    }
    // Map the resource RVA back to a file offset through the section
    // table, then read that section and look for the version block.
    let sec_table = opt + opt_size;
    for i in 0..sections.min(96) {
        let s = sec_table + i * 40;
        let (Some(vsize), Some(vaddr), Some(rawsize), Some(rawptr)) = (
            b.le_u32(s + 8),
            b.le_u32(s + 12),
            b.le_u32(s + 16),
            b.le_u32(s + 20),
        ) else {
            return;
        };
        let span = vsize.max(rawsize);
        if rsrc_rva >= vaddr && rsrc_rva < vaddr.saturating_add(span) {
            let want = (rawsize as usize).min(MAX_RSRC_BYTES);
            if let Ok(rsrc) = read_at(path, u64::from(rawptr), want) {
                version_info(&rsrc, props);
            }
            return;
        }
    }
}

fn pe_arch(machine: u16) -> &'static str {
    match machine {
        0x014C => "x86",
        0x8664 => "x64",
        0xAA64 => "ARM64",
        0x01C0 | 0x01C2 | 0x01C4 => "ARM",
        0x0200 => "IA64",
        0x5064 => "RISC-V",
        _ => "unknown",
    }
}

/// Find the VS_VERSIONINFO block and read its string table.
///
/// The alternative is walking the resource directory tree — three
/// levels of `IMAGE_RESOURCE_DIRECTORY` to reach a leaf whose RVA needs
/// mapping back through the section table a second time. Searching the
/// section for the one UTF-16 key that names the structure gets to the
/// same bytes, and the parse that follows is fully checked, so a false
/// positive costs a `None` rather than a wrong answer.
fn version_info(rsrc: &[u8], props: &mut PropertyMap) {
    let b = Bytes::new(rsrc);
    let key: Vec<u8> = "VS_VERSION_INFO"
        .encode_utf16()
        .flat_map(u16::to_le_bytes)
        .collect();
    let Some(key_at) = b.find(&key, 0) else {
        return;
    };
    // The node header is the six bytes before its key.
    let node = key_at.saturating_sub(6);

    let mut fields = Vec::new();
    walk_version_nodes(&b, node, 0, &mut fields);

    for (k, v) in &fields {
        match k.as_str() {
            "CompanyName" => props.insert_text(PropertyId::Company, v),
            "ProductName" => props.insert_text(PropertyId::ProductName, v),
            "FileVersion" => props.insert_text(PropertyId::FileVersion, v),
            "ProductVersion" => props.insert_text(PropertyId::ProductVersion, v),
            _ => {}
        }
    }
}

/// One VS_VERSIONINFO node: `wLength`, `wValueLength`, `wType`, a
/// NUL-terminated UTF-16 key, padding to a 4-byte boundary, the value,
/// then children until `wLength` is used up.
fn walk_version_nodes(b: &Bytes<'_>, at: usize, depth: usize, out: &mut Vec<(String, String)>) {
    if depth > 4 || out.len() > 64 {
        return;
    }
    let Some(len) = b.le_u16(at).map(usize::from) else {
        return;
    };
    let Some(value_len) = b.le_u16(at + 2).map(usize::from) else {
        return;
    };
    let Some(is_text) = b.le_u16(at + 4).map(|t| t == 1) else {
        return;
    };
    if len < 6 {
        return;
    }
    let node_end = at + len;

    // Key: UTF-16 up to the terminator.
    let key_at = at + 6;
    let Some(rest) = b.slice(key_at, node_end.saturating_sub(key_at)) else {
        return;
    };
    let key = utf16le_string(rest);
    let key_bytes = (key.encode_utf16().count() + 1) * 2;
    let value_at = align4(key_at + key_bytes);
    // A text value counts UTF-16 code units, a binary one counts bytes.
    let value_bytes = if is_text { value_len * 2 } else { value_len };

    if is_text && value_len > 0 {
        if let Some(raw) = b.slice(value_at, value_bytes) {
            out.push((key.clone(), utf16le_string(raw)));
        }
    }

    // Children run from just past the value to the end of this node.
    let mut child = align4(value_at + value_bytes);
    while child + 6 <= node_end {
        let Some(child_len) = b.le_u16(child).map(usize::from) else {
            return;
        };
        if child_len < 6 {
            return;
        }
        walk_version_nodes(b, child, depth + 1, out);
        let Some(next) = child.checked_add(align4(child_len)) else {
            return;
        };
        if next <= child {
            return;
        }
        child = next;
    }
}

fn align4(n: usize) -> usize {
    (n + 3) & !3
}

// ---------------------------------------------------------------- ELF

fn elf(b: &Bytes<'_>, props: &mut PropertyMap) {
    if !b.starts_with(&[0x7F, b'E', b'L', b'F']) {
        return;
    }
    let class = b.u8(4).unwrap_or(0);
    let little = b.u8(5).unwrap_or(1) == 1;
    let machine = b.u16_at(18, little).unwrap_or(0);
    let arch = match machine {
        0x03 => "x86",
        0x3E => "x64",
        0x28 => "ARM",
        0xB7 => "ARM64",
        0xF3 => "RISC-V",
        0x08 => "MIPS",
        0x15 => "PowerPC64",
        0x16 => "S390",
        _ => {
            // Unknown machine, but the class still says the word size.
            if class == 2 { "64-bit" } else { "32-bit" }
        }
    };
    props.insert(PropertyId::BinaryType, format!("ELF {arch}"));
    // No `signature` property: see the module docs on
    // `super::signature`. Linux signs packages, not binaries.
}

// ------------------------------------------------------------- Mach-O

const MH_MAGIC_64: u32 = 0xFEED_FACF;
const MH_CIGAM_64: u32 = 0xCFFA_EDFE;
const MH_MAGIC_32: u32 = 0xFEED_FACE;
const MH_CIGAM_32: u32 = 0xCEFA_EDFE;
const FAT_MAGIC: u32 = 0xCAFE_BABE;
const FAT_CIGAM: u32 = 0xBEBA_FECA;
const LC_CODE_SIGNATURE: u32 = 0x1D;

fn macho(b: &Bytes<'_>, props: &mut PropertyMap) {
    let Some(magic) = b.be_u32(0) else { return };
    if magic == FAT_MAGIC || magic == FAT_CIGAM {
        // A universal binary. The arch list is the interesting part;
        // the slices themselves are ordinary Mach-O files.
        let count = b.be_u32(4).unwrap_or(0).min(16);
        let mut arches: Vec<&str> = Vec::new();
        for i in 0..count as usize {
            if let Some(cpu) = b.be_u32(8 + i * 20) {
                let a = macho_arch(cpu as i32);
                if !arches.contains(&a) {
                    arches.push(a);
                }
            }
        }
        props.insert(
            PropertyId::BinaryType,
            format!("Mach-O universal ({})", arches.join(", ")),
        );
        return;
    }

    let (little, is64) = match magic {
        MH_MAGIC_64 => (false, true),
        MH_CIGAM_64 => (true, true),
        MH_MAGIC_32 => (false, false),
        MH_CIGAM_32 => (true, false),
        _ => return,
    };
    let cpu = b.u32_at(4, little).unwrap_or(0) as i32;
    props.insert(
        PropertyId::BinaryType,
        format!("Mach-O {}", macho_arch(cpu)),
    );

    // Load commands follow the header: 28 bytes for 32-bit, 32 for
    // 64-bit (the extra word is reserved).
    let ncmds = b.u32_at(16, little).unwrap_or(0).min(4_096);
    let mut at = if is64 { 32 } else { 28 };
    let mut signed = false;
    for _ in 0..ncmds {
        let Some(cmd) = b.u32_at(at, little) else {
            break;
        };
        let Some(size) = b.u32_at(at + 4, little).map(|v| v as usize) else {
            break;
        };
        if size < 8 {
            break;
        }
        if cmd == LC_CODE_SIGNATURE {
            signed = true;
            break;
        }
        let Some(next) = at.checked_add(size) else {
            break;
        };
        at = next;
    }
    props.insert(
        PropertyId::Signature,
        if signed {
            signature::STATUS_EMBEDDED
        } else {
            signature::STATUS_UNSIGNED
        },
    );
}

fn macho_arch(cputype: i32) -> &'static str {
    match cputype {
        7 => "x86",
        0x0100_0007 => "x64",
        12 => "ARM",
        0x0100_000C => "ARM64",
        18 => "PowerPC",
        _ => "unknown",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::extract::extract as extract_path;
    use crate::value::PropertyValue;
    use tempfile::TempDir;

    /// A PE with the given machine type, no resources and no
    /// certificate table.
    fn pe_bytes(machine: u16, magic: u16, cert_size: u32) -> Vec<u8> {
        let mut v = vec![0u8; 0x100];
        v[0..2].copy_from_slice(b"MZ");
        let pe_off: u32 = 0x80;
        v[0x3C..0x40].copy_from_slice(&pe_off.to_le_bytes());
        let pe = pe_off as usize;
        v[pe..pe + 4].copy_from_slice(b"PE\0\0");
        v[pe + 4..pe + 6].copy_from_slice(&machine.to_le_bytes());
        v[pe + 6..pe + 8].copy_from_slice(&0u16.to_le_bytes()); // sections
        v[pe + 20..pe + 22].copy_from_slice(&224u16.to_le_bytes()); // opt size
        let opt = pe + 24;
        v.resize(opt + 240, 0);
        v[opt..opt + 2].copy_from_slice(&magic.to_le_bytes());
        let dir_base = if magic == 0x20B { opt + 112 } else { opt + 96 };
        v[dir_base + 4 * 8 + 4..dir_base + 4 * 8 + 8].copy_from_slice(&cert_size.to_le_bytes());
        v
    }

    #[test]
    fn pe_reports_its_machine_type() {
        let dir = TempDir::new().unwrap();
        for (machine, magic, want) in [
            (0x8664u16, 0x20Bu16, "PE x64"),
            (0x014C, 0x10B, "PE x86"),
            (0xAA64, 0x20B, "PE ARM64"),
        ] {
            let p = dir.path().join(format!("app-{machine:x}.exe"));
            std::fs::write(&p, pe_bytes(machine, magic, 0)).unwrap();
            let props = extract_path(&p).unwrap();
            assert_eq!(
                props.get(PropertyId::BinaryType),
                Some(&PropertyValue::Text(want.into())),
                "machine {machine:#x}"
            );
        }
    }

    #[test]
    fn a_pe_with_no_certificate_table_is_called_unsigned() {
        // Found 2026-11-17 by the app leg (Build 5, TASK-014): on Windows
        // the trust provider refused this file for being no real program,
        // and the refusal was read as a signature that failed, `invalid`.
        // With no certificate table there is no signature to fail: the
        // header answers, on every platform.
        let dir = TempDir::new().unwrap();
        let p = dir.path().join("bare.exe");
        std::fs::write(&p, pe_bytes(0x8664, 0x20B, 0)).unwrap();
        let props = extract_path(&p).unwrap();
        let sig = props
            .get(PropertyId::Signature)
            .and_then(PropertyValue::as_str)
            .unwrap();
        assert_eq!(sig, signature::STATUS_UNSIGNED);
    }

    #[test]
    fn elf_reads_class_and_machine() {
        let dir = TempDir::new().unwrap();
        let mut v = vec![0u8; 64];
        v[0..4].copy_from_slice(&[0x7F, b'E', b'L', b'F']);
        v[4] = 2; // 64-bit
        v[5] = 1; // little-endian
        v[18..20].copy_from_slice(&0xB7u16.to_le_bytes()); // aarch64
        let p = dir.path().join("libthing.so");
        std::fs::write(&p, &v).unwrap();
        let props = extract_path(&p).unwrap();
        assert_eq!(
            props.get(PropertyId::BinaryType),
            Some(&PropertyValue::Text("ELF ARM64".into()))
        );
        // Deliberate: no signature property for ELF at all.
        assert!(!props.contains(PropertyId::Signature));
    }

    #[test]
    fn an_extensionless_elf_is_found_by_its_magic() {
        let dir = TempDir::new().unwrap();
        let mut v = vec![0u8; 64];
        v[0..4].copy_from_slice(&[0x7F, b'E', b'L', b'F']);
        v[4] = 2;
        v[5] = 1;
        v[18..20].copy_from_slice(&0x3Eu16.to_le_bytes());
        let p = dir.path().join("ls");
        std::fs::write(&p, &v).unwrap();
        assert_eq!(
            extract_path(&p).unwrap().get(PropertyId::BinaryType),
            Some(&PropertyValue::Text("ELF x64".into()))
        );
    }

    #[test]
    fn macho_reports_arch_and_whether_a_signature_is_embedded() {
        let dir = TempDir::new().unwrap();
        let mut v = Vec::new();
        v.extend_from_slice(&MH_MAGIC_64.to_be_bytes());
        v.extend_from_slice(&0x0100_000Cu32.to_be_bytes()); // arm64
        v.extend_from_slice(&0u32.to_be_bytes()); // cpusubtype
        v.extend_from_slice(&2u32.to_be_bytes()); // filetype
        v.extend_from_slice(&1u32.to_be_bytes()); // ncmds
        v.extend_from_slice(&16u32.to_be_bytes()); // sizeofcmds
        v.extend_from_slice(&0u32.to_be_bytes()); // flags
        v.extend_from_slice(&0u32.to_be_bytes()); // reserved
        v.extend_from_slice(&LC_CODE_SIGNATURE.to_be_bytes());
        v.extend_from_slice(&16u32.to_be_bytes());
        v.extend_from_slice(&[0; 8]);
        let p = dir.path().join("tool.dylib");
        std::fs::write(&p, &v).unwrap();
        let props = extract_path(&p).unwrap();
        assert_eq!(
            props.get(PropertyId::BinaryType),
            Some(&PropertyValue::Text("Mach-O ARM64".into()))
        );
        assert_eq!(
            props.get(PropertyId::Signature),
            Some(&PropertyValue::Text(signature::STATUS_EMBEDDED.into()))
        );
    }

    #[test]
    fn a_universal_binary_lists_its_slices() {
        let dir = TempDir::new().unwrap();
        let mut v = Vec::new();
        v.extend_from_slice(&FAT_MAGIC.to_be_bytes());
        v.extend_from_slice(&2u32.to_be_bytes());
        for cpu in [0x0100_0007u32, 0x0100_000C] {
            v.extend_from_slice(&cpu.to_be_bytes());
            v.extend_from_slice(&[0; 16]);
        }
        let p = dir.path().join("fat.dylib");
        std::fs::write(&p, &v).unwrap();
        assert_eq!(
            extract_path(&p).unwrap().get(PropertyId::BinaryType),
            Some(&PropertyValue::Text("Mach-O universal (x64, ARM64)".into()))
        );
    }

    /// A VS_VERSIONINFO node, for the fixture below.
    ///
    /// Every padding run in this format aligns on a 4-byte boundary
    /// *within the block*, not within the node — which is why emitting
    /// one needs to know where it starts. Getting that wrong is exactly
    /// the bug this fixture is shaped to catch.
    struct VerNode {
        key: &'static str,
        value: Option<&'static str>,
        children: Vec<VerNode>,
    }

    fn emit(node: &VerNode, start: usize) -> Vec<u8> {
        fn wide(s: &str) -> Vec<u8> {
            s.encode_utf16()
                .chain(std::iter::once(0))
                .flat_map(u16::to_le_bytes)
                .collect()
        }
        let mut body = wide(node.key);
        while (start + 6 + body.len()) % 4 != 0 {
            body.push(0);
        }
        let value_units = node
            .value
            .map(|v| v.encode_utf16().count() + 1)
            .unwrap_or(0);
        if let Some(v) = node.value {
            body.extend_from_slice(&wide(v));
            while (start + 6 + body.len()) % 4 != 0 {
                body.push(0);
            }
        }
        for child in &node.children {
            let child_bytes = emit(child, start + 6 + body.len());
            body.extend_from_slice(&child_bytes);
            while (start + 6 + body.len()) % 4 != 0 {
                body.push(0);
            }
        }
        let len = 6 + body.len();
        let mut out = (len as u16).to_le_bytes().to_vec();
        out.extend_from_slice(&(value_units as u16).to_le_bytes());
        out.extend_from_slice(&1u16.to_le_bytes()); // wType: text
        out.extend_from_slice(&body);
        out
    }

    fn leaf(key: &'static str, value: &'static str) -> VerNode {
        VerNode {
            key,
            value: Some(value),
            children: Vec::new(),
        }
    }

    fn parent(key: &'static str, children: Vec<VerNode>) -> VerNode {
        VerNode {
            key,
            value: None,
            children,
        }
    }

    #[test]
    fn version_info_reads_a_string_table() {
        let root = parent(
            "VS_VERSION_INFO",
            vec![parent(
                "StringFileInfo",
                vec![parent(
                    "040904B0",
                    vec![
                        leaf("CompanyName", "Havoc Software"),
                        leaf("FileVersion", "1.2.3.4"),
                    ],
                )],
            )],
        );
        let block = emit(&root, 0);

        let mut props = PropertyMap::new();
        version_info(&block, &mut props);
        assert_eq!(
            props.get(PropertyId::Company),
            Some(&PropertyValue::Text("Havoc Software".into()))
        );
        assert_eq!(
            props.get(PropertyId::FileVersion),
            Some(&PropertyValue::Text("1.2.3.4".into()))
        );
    }

    #[test]
    fn a_version_block_that_is_not_there_is_not_an_error() {
        let mut props = PropertyMap::new();
        version_info(b"no version resource here", &mut props);
        assert!(props.is_empty());
    }

    #[test]
    fn a_node_claiming_zero_length_does_not_loop() {
        // Six zero bytes: a node whose declared length is 0.
        let mut props = PropertyMap::new();
        version_info(&[0u8; 64], &mut props);
        assert!(props.is_empty());
    }
}
