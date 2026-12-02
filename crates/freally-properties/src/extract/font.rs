//! SRC-N13 — font metadata.
//!
//! "Which of my four thousand fonts have Cyrillic" is the query this
//! exists for, and the answer comes from the character map rather than
//! from a declared range: a font that *claims* a Unicode range in its
//! OS/2 bits and has no glyphs for it would still match, which is the
//! wrong answer to the question actually being asked. So
//! [`scripts_in`] asks the cmap for one representative codepoint per
//! script and reports what it can really draw.
//!
//! **WOFF** is reconstructed into an sfnt first — its table directory
//! is the same shape with per-table zlib. **WOFF2** is not: it needs
//! brotli plus reversal of the glyf/loca transforms, which is a second
//! font library rather than a header read. A `.woff2` yields no
//! properties, deliberately.

use std::io::Read;
use std::path::Path;

use crate::error::PropertyError;
use crate::map::PropertyMap;
use crate::registry::PropertyId;

use super::ExtractOpts;
use super::util::Bytes;

/// Fonts are read whole — `ttf-parser` works over a slice, and a face
/// past this is not a font anyone installed.
const MAX_FONT_BYTES: u64 = 64 * 1024 * 1024;

/// Name IDs from the `name` table.
const NAME_FAMILY: u16 = 1;
const NAME_SUBFAMILY: u16 = 2;
const NAME_TYPOGRAPHIC_FAMILY: u16 = 16;
const NAME_TYPOGRAPHIC_SUBFAMILY: u16 = 17;

/// One representative codepoint per script. Chosen as the first letter
/// a reader of that script would name: Cyrillic А, Greek Α, Hebrew א.
const SCRIPT_PROBES: &[(&str, char)] = &[
    ("Latin", 'A'),
    ("Cyrillic", '\u{0410}'),
    ("Greek", '\u{0391}'),
    ("Hebrew", '\u{05D0}'),
    ("Arabic", '\u{0627}'),
    ("Devanagari", '\u{0915}'),
    ("Thai", '\u{0E01}'),
    ("Georgian", '\u{10D0}'),
    ("Armenian", '\u{0531}'),
    ("Han", '\u{4E00}'),
    ("Hiragana", '\u{3042}'),
    ("Hangul", '\u{AC00}'),
];

pub(crate) fn extract(path: &Path, opts: &ExtractOpts) -> Result<PropertyMap, PropertyError> {
    let file = std::fs::File::open(path).map_err(|e| PropertyError::io(path, e))?;
    let mut raw = Vec::new();
    file.take(MAX_FONT_BYTES)
        .read_to_end(&mut raw)
        .map_err(|e| PropertyError::io(path, e))?;

    // A WOFF is an sfnt in a jacket; take the jacket off and the same
    // parser reads it.
    let data = if raw.starts_with(b"wOFF") {
        match woff_to_sfnt(&raw) {
            Some(sfnt) => sfnt,
            None => return Err(PropertyError::malformed("woff", path, "table directory")),
        }
    } else {
        raw
    };

    let face = ttf_parser::Face::parse(&data, 0)
        .map_err(|e| PropertyError::malformed("font", path, format!("{e:?}")))?;

    let mut props = PropertyMap::new();
    props.insert(PropertyId::GlyphCount, i64::from(face.number_of_glyphs()));
    props.insert(PropertyId::FontWeight, i64::from(face.weight().to_number()));

    let names = face.names();
    // The typographic names (16/17) are the ones that describe the
    // whole family; 1/2 are the four-style-family legacy pair that
    // splits "Helvetica Neue Light" into a family of its own.
    let family =
        name_for(&names, NAME_TYPOGRAPHIC_FAMILY).or_else(|| name_for(&names, NAME_FAMILY));
    let style =
        name_for(&names, NAME_TYPOGRAPHIC_SUBFAMILY).or_else(|| name_for(&names, NAME_SUBFAMILY));
    if let Some(family) = family {
        props.insert_text(PropertyId::FontFamily, family);
    }
    match style {
        Some(style) => props.insert_text(PropertyId::FontStyle, style),
        // Every font has a style even when it does not name one.
        None => props.insert_text(
            PropertyId::FontStyle,
            if face.is_italic() {
                "Italic"
            } else {
                "Regular"
            },
        ),
    }

    props.insert(
        PropertyId::FontEmbedding,
        match face.permissions() {
            Some(ttf_parser::Permissions::Installable) => "installable",
            Some(ttf_parser::Permissions::Editable) => "editable",
            Some(ttf_parser::Permissions::PreviewAndPrint) => "preview",
            Some(ttf_parser::Permissions::Restricted) => "restricted",
            // No OS/2 table at all. Unknown is not "installable", and
            // saying so would be a licensing claim about someone
            // else's font.
            None => "unknown",
        },
    );

    let scripts = scripts_in(&face, opts);
    if !scripts.is_empty() {
        props.insert_text(PropertyId::FontScripts, scripts.join(", "));
    }
    Ok(props)
}

fn name_for(names: &ttf_parser::name::Names<'_>, id: u16) -> Option<String> {
    (0..names.len())
        .filter_map(|i| names.get(i))
        .find(|n| n.name_id == id && n.is_unicode())
        .and_then(|n| n.to_string())
        .filter(|s| !s.trim().is_empty())
}

/// Which of the probe scripts this face can actually draw.
fn scripts_in(face: &ttf_parser::Face<'_>, opts: &ExtractOpts) -> Vec<&'static str> {
    SCRIPT_PROBES
        .iter()
        .take_while(|_| !opts.expired())
        .filter(|(_, probe)| face.glyph_index(*probe).is_some())
        .map(|(name, _)| *name)
        .collect()
}

/// Rebuild an sfnt from a WOFF container.
///
/// WOFF is the same table directory with three changes: a 44-byte
/// header of its own, 20-byte directory entries carrying both a
/// compressed and an original length, and per-table zlib when the two
/// differ. Everything downstream of that is an ordinary font.
fn woff_to_sfnt(raw: &[u8]) -> Option<Vec<u8>> {
    let b = Bytes::new(raw);
    let flavor = b.be_u32(4)?;
    let num_tables = b.be_u16(12)? as usize;
    if num_tables == 0 || num_tables > 512 {
        return None;
    }

    // sfnt header, then a 16-byte record per table, then the tables
    // themselves on 4-byte boundaries.
    let mut header = Vec::with_capacity(12 + num_tables * 16);
    header.extend_from_slice(&flavor.to_be_bytes());
    header.extend_from_slice(&(num_tables as u16).to_be_bytes());
    // searchRange / entrySelector / rangeShift. Every real parser
    // recomputes these; zeroes are what a rebuilt font can honestly say.
    header.extend_from_slice(&[0; 6]);

    let mut records = Vec::with_capacity(num_tables * 16);
    let mut body = Vec::new();
    let mut offset = 12 + num_tables * 16;
    // One budget for the whole rebuilt font, the same as a font file's own
    // cap: a table's claimed original length is the file's word, not a fact,
    // and a 4 GiB claim used to be allocated up front (Gemini's review, S-10).
    let mut budget = MAX_FONT_BYTES as usize;

    for i in 0..num_tables {
        let e = 44 + i * 20;
        let tag = b.slice(e, 4)?;
        let table_off = b.be_u32(e + 4)? as usize;
        let comp_len = b.be_u32(e + 8)? as usize;
        let orig_len = b.be_u32(e + 12)? as usize;
        let checksum = b.be_u32(e + 16)?;
        let compressed = b.slice(table_off, comp_len)?;
        if orig_len > budget {
            return None;
        }
        budget -= orig_len;

        let table = if comp_len < orig_len {
            let mut out = Vec::with_capacity(orig_len.min(64 * 1024));
            flate2::read::ZlibDecoder::new(compressed)
                .take(orig_len as u64)
                .read_to_end(&mut out)
                .ok()?;
            out
        } else {
            compressed.to_vec()
        };

        records.extend_from_slice(tag);
        records.extend_from_slice(&checksum.to_be_bytes());
        records.extend_from_slice(&(offset as u32).to_be_bytes());
        records.extend_from_slice(&(table.len() as u32).to_be_bytes());

        offset += table.len();
        body.extend_from_slice(&table);
        while offset % 4 != 0 {
            body.push(0);
            offset += 1;
        }
    }

    header.extend_from_slice(&records);
    header.extend_from_slice(&body);
    Some(header)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::extract::extract as extract_path;
    use crate::value::PropertyValue;
    use tempfile::TempDir;

    /// S-10 (Gemini, 2026-12-01): a ~100-byte WOFF whose table claims a
    /// 4 GiB original length is refused, not allocated (a 4 GiB
    /// `with_capacity` aborted the indexer); the whole font's inflation has
    /// one budget.
    #[test]
    fn a_woff_claiming_a_huge_table_is_refused() {
        let mut raw = vec![0u8; 44 + 20 + 8];
        raw[0..4].copy_from_slice(b"wOFF");
        raw[4..8].copy_from_slice(&0x0001_0000u32.to_be_bytes());
        raw[12..14].copy_from_slice(&1u16.to_be_bytes());
        let entry = 44;
        raw[entry..entry + 4].copy_from_slice(b"glyf");
        raw[entry + 4..entry + 8].copy_from_slice(&64u32.to_be_bytes()); // table at 64
        raw[entry + 8..entry + 12].copy_from_slice(&8u32.to_be_bytes()); // 8 bytes compressed
        raw[entry + 12..entry + 16].copy_from_slice(&u32::MAX.to_be_bytes()); // claims 4 GiB
        assert!(woff_to_sfnt(&raw).is_none());
    }

    /// A minimal but structurally valid TrueType face: `head`, `maxp`,
    /// `cmap` (format 4 covering `A`), `hhea`, `hmtx`, `loca`, `glyf`.
    /// Enough for `ttf-parser` to accept it and answer the three things
    /// this module asserts.
    fn minimal_ttf() -> Vec<u8> {
        fn pad4(v: &mut Vec<u8>) {
            while v.len() % 4 != 0 {
                v.push(0);
            }
        }

        // head: unitsPerEm at +18, indexToLocFormat at +50.
        let mut head = vec![0u8; 54];
        head[0..4].copy_from_slice(&0x0001_0000u32.to_be_bytes());
        head[12..16].copy_from_slice(&0x5F0F_3CF5u32.to_be_bytes()); // magic
        head[18..20].copy_from_slice(&1000u16.to_be_bytes());
        head[50..52].copy_from_slice(&0u16.to_be_bytes()); // short loca

        // maxp: version 1.0, numGlyphs = 2.
        let mut maxp = vec![0u8; 32];
        maxp[0..4].copy_from_slice(&0x0001_0000u32.to_be_bytes());
        maxp[4..6].copy_from_slice(&2u16.to_be_bytes());

        // hhea: numberOfHMetrics at +34.
        let mut hhea = vec![0u8; 36];
        hhea[0..4].copy_from_slice(&0x0001_0000u32.to_be_bytes());
        hhea[34..36].copy_from_slice(&1u16.to_be_bytes());
        let hmtx = vec![0u8; 4 + 2];
        // Two glyphs, both empty: three short loca entries.
        let loca = vec![0u8; 6];
        let glyf = vec![0u8; 4];

        // cmap: one format-4 subtable mapping 'A' to glyph 1.
        let mut sub = Vec::new();
        sub.extend_from_slice(&4u16.to_be_bytes()); // format
        sub.extend_from_slice(&32u16.to_be_bytes()); // length
        sub.extend_from_slice(&0u16.to_be_bytes()); // language
        sub.extend_from_slice(&4u16.to_be_bytes()); // segCountX2 = 2 segs
        sub.extend_from_slice(&4u16.to_be_bytes()); // searchRange
        sub.extend_from_slice(&1u16.to_be_bytes()); // entrySelector
        sub.extend_from_slice(&0u16.to_be_bytes()); // rangeShift
        sub.extend_from_slice(&0x0041u16.to_be_bytes()); // endCode[0]
        sub.extend_from_slice(&0xFFFFu16.to_be_bytes()); // endCode[1]
        sub.extend_from_slice(&0u16.to_be_bytes()); // reservedPad
        sub.extend_from_slice(&0x0041u16.to_be_bytes()); // startCode[0]
        sub.extend_from_slice(&0xFFFFu16.to_be_bytes()); // startCode[1]
        sub.extend_from_slice(&(-0x40i16).to_be_bytes()); // idDelta[0]
        sub.extend_from_slice(&1u16.to_be_bytes()); // idDelta[1]
        sub.extend_from_slice(&0u16.to_be_bytes()); // idRangeOffset[0]
        sub.extend_from_slice(&0u16.to_be_bytes()); // idRangeOffset[1]

        let mut cmap = Vec::new();
        cmap.extend_from_slice(&0u16.to_be_bytes()); // version
        cmap.extend_from_slice(&1u16.to_be_bytes()); // numTables
        cmap.extend_from_slice(&3u16.to_be_bytes()); // platform: Windows
        cmap.extend_from_slice(&1u16.to_be_bytes()); // encoding: BMP
        cmap.extend_from_slice(&12u32.to_be_bytes()); // offset
        cmap.extend_from_slice(&sub);

        // name: one Unicode record, family = "Probe Sans".
        let family = "Probe Sans"
            .encode_utf16()
            .flat_map(u16::to_be_bytes)
            .collect::<Vec<_>>();
        let mut name = Vec::new();
        name.extend_from_slice(&0u16.to_be_bytes()); // format
        name.extend_from_slice(&1u16.to_be_bytes()); // count
        name.extend_from_slice(&18u16.to_be_bytes()); // string offset
        name.extend_from_slice(&3u16.to_be_bytes()); // platform: Windows
        name.extend_from_slice(&1u16.to_be_bytes()); // encoding: UCS-2
        name.extend_from_slice(&0x0409u16.to_be_bytes()); // language
        name.extend_from_slice(&NAME_FAMILY.to_be_bytes());
        name.extend_from_slice(&(family.len() as u16).to_be_bytes());
        name.extend_from_slice(&0u16.to_be_bytes()); // offset
        name.extend_from_slice(&family);

        let tables: Vec<(&[u8; 4], Vec<u8>)> = vec![
            (b"cmap", cmap),
            (b"glyf", glyf),
            (b"head", head),
            (b"hhea", hhea),
            (b"hmtx", hmtx),
            (b"loca", loca),
            (b"maxp", maxp),
            (b"name", name),
        ];

        let mut out = Vec::new();
        out.extend_from_slice(&0x0001_0000u32.to_be_bytes());
        out.extend_from_slice(&(tables.len() as u16).to_be_bytes());
        out.extend_from_slice(&[0; 6]);
        let mut offset = 12 + tables.len() * 16;
        let mut body = Vec::new();
        for (tag, data) in &tables {
            out.extend_from_slice(*tag);
            out.extend_from_slice(&0u32.to_be_bytes()); // checksum
            out.extend_from_slice(&(offset as u32).to_be_bytes());
            out.extend_from_slice(&(data.len() as u32).to_be_bytes());
            offset += data.len();
            body.extend_from_slice(data);
            pad4(&mut body);
            while offset % 4 != 0 {
                offset += 1;
            }
        }
        out.extend_from_slice(&body);
        out
    }

    #[test]
    fn ttf_reports_family_glyph_count_and_scripts() {
        let dir = TempDir::new().unwrap();
        let p = dir.path().join("probe.ttf");
        std::fs::write(&p, minimal_ttf()).unwrap();
        let props = extract_path(&p).unwrap();
        assert_eq!(
            props.get(PropertyId::FontFamily),
            Some(&PropertyValue::Text("Probe Sans".into()))
        );
        assert_eq!(
            props.get(PropertyId::GlyphCount),
            Some(&PropertyValue::Int(2))
        );
        // The cmap covers `A` and nothing else, so Latin is the only
        // script it can honestly claim.
        assert_eq!(
            props.get(PropertyId::FontScripts),
            Some(&PropertyValue::Text("Latin".into()))
        );
        // No OS/2 table: `unknown`, never `installable`.
        assert_eq!(
            props.get(PropertyId::FontEmbedding),
            Some(&PropertyValue::Text("unknown".into()))
        );
    }

    #[test]
    fn a_woff_is_unwrapped_and_reads_the_same() {
        let sfnt = minimal_ttf();
        // Rebuild the sfnt as a WOFF, storing every table uncompressed
        // (comp_len == orig_len), which is legal and is the path that
        // exercises the directory rewrite without the zlib branch.
        let table_count = u16::from_be_bytes([sfnt[4], sfnt[5]]) as usize;
        let mut woff = Vec::new();
        woff.extend_from_slice(b"wOFF");
        woff.extend_from_slice(&sfnt[0..4]); // flavor
        woff.extend_from_slice(&0u32.to_be_bytes()); // length, unread
        woff.extend_from_slice(&(table_count as u16).to_be_bytes());
        woff.extend_from_slice(&0u16.to_be_bytes()); // reserved
        woff.extend_from_slice(&(sfnt.len() as u32).to_be_bytes());
        woff.extend_from_slice(&[0u8; 24]); // version + meta + priv

        let dir_at = woff.len();
        woff.resize(dir_at + table_count * 20, 0);
        let mut body = Vec::new();
        for i in 0..table_count {
            let rec = 12 + i * 16;
            let tag = &sfnt[rec..rec + 4];
            let off = u32::from_be_bytes(sfnt[rec + 8..rec + 12].try_into().unwrap()) as usize;
            let len = u32::from_be_bytes(sfnt[rec + 12..rec + 16].try_into().unwrap()) as usize;
            let table_at = dir_at + table_count * 20 + body.len();
            let e = dir_at + i * 20;
            woff[e..e + 4].copy_from_slice(tag);
            woff[e + 4..e + 8].copy_from_slice(&(table_at as u32).to_be_bytes());
            woff[e + 8..e + 12].copy_from_slice(&(len as u32).to_be_bytes());
            woff[e + 12..e + 16].copy_from_slice(&(len as u32).to_be_bytes());
            body.extend_from_slice(&sfnt[off..off + len]);
        }
        woff.extend_from_slice(&body);

        let dir = TempDir::new().unwrap();
        let p = dir.path().join("probe.woff");
        std::fs::write(&p, &woff).unwrap();
        let props = extract_path(&p).unwrap();
        assert_eq!(
            props.get(PropertyId::FontFamily),
            Some(&PropertyValue::Text("Probe Sans".into()))
        );
    }

    #[test]
    fn a_file_that_is_not_a_font_is_not_an_error() {
        let dir = TempDir::new().unwrap();
        let p = dir.path().join("fake.ttf");
        std::fs::write(&p, b"not a font").unwrap();
        assert!(extract_path(&p).unwrap().is_empty());
    }

    #[test]
    fn woff2_yields_nothing_rather_than_a_wrong_answer() {
        // Brotli plus the glyf/loca transforms is a font library, not a
        // header read. Documented deviation from SRC-N13.
        let dir = TempDir::new().unwrap();
        let p = dir.path().join("web.woff2");
        std::fs::write(&p, b"wOF2rest-of-a-real-font").unwrap();
        assert!(extract_path(&p).unwrap().is_empty());
    }
}
