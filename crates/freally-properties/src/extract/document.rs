//! SRC-N08 — document properties from PDF info dictionaries and OOXML
//! `core.xml` / `app.xml`.
//!
//! These are the same two files the content lens already opens; the
//! difference is what is kept. The content lens wants the body as text
//! to search; this wants the seven fields that answer "who wrote it,
//! what is it called, how long is it" without reading the body at all.
//!
//! **The PDF path parses the whole document.** `lopdf` resolves the
//! cross-reference table before it can hand back the `Info` dictionary,
//! and on a PDF with an object-stream xref that means parsing the object
//! streams. That is the same exposure the content lens's `pdf-extract`
//! path already accepts, and it is why the `Document` extraction budget
//! exists.

use std::io::Read;
use std::path::Path;

use crate::error::PropertyError;
use crate::map::PropertyMap;
use crate::registry::PropertyId;

use super::{ExtractOpts, Format};

pub(crate) fn extract(
    path: &Path,
    format: Format,
    opts: &ExtractOpts,
) -> Result<PropertyMap, PropertyError> {
    match format {
        Format::Pdf => pdf(path),
        Format::Ooxml => ooxml(path, opts),
        _ => Err(PropertyError::malformed(
            "document",
            path,
            "format does not route here",
        )),
    }
}

// ---------------------------------------------------------------- PDF

fn pdf(path: &Path) -> Result<PropertyMap, PropertyError> {
    let doc = lopdf::Document::load(path)
        .map_err(|e| PropertyError::malformed("pdf", path, e.to_string()))?;
    let mut props = PropertyMap::new();

    props.insert(PropertyId::PageCount, doc.get_pages().len() as i64);

    // `/Info` is a reference in every PDF that has one, but the spec
    // permits an inline dictionary, so both are accepted.
    let info = doc.trailer.get(b"Info").ok().and_then(|obj| match obj {
        lopdf::Object::Reference(id) => doc.get_object(*id).ok()?.as_dict().ok(),
        other => other.as_dict().ok(),
    });
    let Some(info) = info else { return Ok(props) };

    for (key, id) in [
        (&b"Title"[..], PropertyId::Title),
        (&b"Author"[..], PropertyId::Author),
        (&b"Subject"[..], PropertyId::Subject),
        (&b"Keywords"[..], PropertyId::Keywords),
    ] {
        if let Some(text) = info.get(key).ok().and_then(pdf_string) {
            props.insert_text(id, text);
        }
    }
    // `/Producer` is the library that wrote the bytes, `/Creator` the
    // application the human used. "Created with" means the latter, and
    // falls back to the former when only it is set.
    let created_with = info
        .get(b"Creator")
        .ok()
        .and_then(pdf_string)
        .filter(|s| !s.trim().is_empty())
        .or_else(|| info.get(b"Producer").ok().and_then(pdf_string));
    if let Some(c) = created_with {
        props.insert_text(PropertyId::CreatedWith, c);
    }
    Ok(props)
}

/// PDF text strings are either PDFDocEncoding (a Latin-1 superset) or
/// UTF-16 with a byte-order mark. Both appear in the wild in the same
/// field, so the mark is the discriminator.
fn pdf_string(obj: &lopdf::Object) -> Option<String> {
    let raw = obj.as_str().ok()?;
    if raw.starts_with(&[0xFE, 0xFF]) {
        let units: Vec<u16> = raw[2..]
            .chunks_exact(2)
            .map(|c| u16::from_be_bytes([c[0], c[1]]))
            .collect();
        return Some(String::from_utf16_lossy(&units));
    }
    if raw.starts_with(&[0xFF, 0xFE]) {
        let units: Vec<u16> = raw[2..]
            .chunks_exact(2)
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .collect();
        return Some(String::from_utf16_lossy(&units));
    }
    Some(raw.iter().map(|&b| b as char).collect())
}

// -------------------------------------------------------------- OOXML

/// The two metadata parts are small; a `core.xml` past this is not a
/// document property block.
const MAX_PART_BYTES: u64 = 1024 * 1024;

fn ooxml(path: &Path, opts: &ExtractOpts) -> Result<PropertyMap, PropertyError> {
    let file = std::fs::File::open(path).map_err(|e| PropertyError::io(path, e))?;
    let mut zip = zip::ZipArchive::new(std::io::BufReader::new(file))
        .map_err(|e| PropertyError::malformed("ooxml", path, e.to_string()))?;
    let mut props = PropertyMap::new();

    if let Some(xml) = read_part(&mut zip, "docProps/core.xml") {
        let fields = collect_elements(
            &xml,
            &[
                "title",
                "subject",
                "creator",
                "keywords",
                "description",
                "lastModifiedBy",
            ],
        );
        put(&mut props, &fields, "title", PropertyId::Title);
        put(&mut props, &fields, "creator", PropertyId::Author);
        put(&mut props, &fields, "keywords", PropertyId::Keywords);
        // `dc:subject` is the real subject; `dc:description` is Word's
        // "Comments" box. Subject wins when both are present.
        if let Some(v) = fields
            .iter()
            .find(|(k, _)| k == "subject")
            .or_else(|| fields.iter().find(|(k, _)| k == "description"))
        {
            props.insert_text(PropertyId::Subject, &v.1);
        }
    }
    if opts.expired() {
        return Ok(props);
    }
    if let Some(xml) = read_part(&mut zip, "docProps/app.xml") {
        let fields = collect_elements(
            &xml,
            &["Application", "Company", "Pages", "Words", "Slides"],
        );
        put(&mut props, &fields, "Application", PropertyId::CreatedWith);
        put(&mut props, &fields, "Company", PropertyId::Company);
        if let Some(n) = number(&fields, "Words") {
            props.insert(PropertyId::WordCount, n);
        }
        // A presentation counts slides where a document counts pages;
        // both answer "how long is this".
        if let Some(n) = number(&fields, "Pages").or_else(|| number(&fields, "Slides")) {
            props.insert(PropertyId::PageCount, n);
        }
    }
    Ok(props)
}

fn read_part<R: std::io::Read + std::io::Seek>(
    zip: &mut zip::ZipArchive<R>,
    name: &str,
) -> Option<Vec<u8>> {
    let mut entry = zip.by_name(name).ok()?;
    if entry.size() > MAX_PART_BYTES {
        return None;
    }
    let mut buf = Vec::with_capacity(entry.size() as usize);
    // `take` rather than trusting the declared size: a zip bomb declares
    // one thing in the header and inflates to another.
    entry
        .by_ref()
        .take(MAX_PART_BYTES)
        .read_to_end(&mut buf)
        .ok()?;
    Some(buf)
}

fn put(props: &mut PropertyMap, fields: &[(String, String)], key: &str, id: PropertyId) {
    if let Some((_, v)) = fields.iter().find(|(k, _)| k == key) {
        props.insert_text(id, v);
    }
}

fn number(fields: &[(String, String)], key: &str) -> Option<i64> {
    fields
        .iter()
        .find(|(k, _)| k == key)
        .and_then(|(_, v)| v.trim().parse::<i64>().ok())
        .filter(|n| *n >= 0)
}

/// Collect the text of every element whose *local* name is in `want`.
///
/// Local name, because these parts are namespaced and the prefix is not
/// fixed: `dc:title` in one writer's output is `ns0:title` in another's.
pub(super) fn collect_elements(xml: &[u8], want: &[&str]) -> Vec<(String, String)> {
    use quick_xml::events::Event;
    use quick_xml::reader::Reader;

    let mut reader = Reader::from_reader(xml);
    // No `trim_text`: it trims each *fragment*, and a value split at an
    // entity reference would lose the spaces around it — `A &amp; B`
    // would come back as `A&B`. The whole value is trimmed once below.
    let mut buf = Vec::new();
    let mut out: Vec<(String, String)> = Vec::new();
    // The element being collected, and what has been read of it so far.
    // A run of text is *not* one event: quick-xml breaks it at every
    // entity reference, so `A &amp; B` arrives as three. Accumulating
    // until the closing tag is what makes `title:` match a title with an
    // ampersand in it.
    let mut current: Option<(String, String)> = None;
    // Bounded so a deeply-nested or repetitive part cannot spin.
    let mut events = 0usize;

    loop {
        events += 1;
        if events > 100_000 {
            break;
        }
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(e)) => {
                let local = local_name(e.name().as_ref());
                current = want
                    .iter()
                    .find(|w| w.eq_ignore_ascii_case(&local))
                    .map(|w| ((*w).to_string(), String::new()));
            }
            Ok(Event::Text(t)) => {
                if let Some((_, text)) = current.as_mut() {
                    let raw = String::from_utf8_lossy(t.as_ref()).to_string();
                    let decoded = quick_xml::escape::unescape(&raw)
                        .map(|c| c.into_owned())
                        .unwrap_or(raw);
                    text.push_str(&decoded);
                }
            }
            Ok(Event::GeneralRef(r)) => {
                if let Some((_, text)) = current.as_mut() {
                    let name = String::from_utf8_lossy(r.as_ref()).to_string();
                    if let Ok(decoded) = quick_xml::escape::unescape(&format!("&{name};")) {
                        text.push_str(&decoded);
                    }
                }
            }
            Ok(Event::End(_)) => {
                if let Some((key, text)) = current.take() {
                    out.push((key, text.trim().to_string()));
                }
            }
            Ok(Event::Eof) | Err(_) => break,
            _ => {}
        }
        buf.clear();
    }
    out
}

fn local_name(qname: &[u8]) -> String {
    let name = match qname.iter().rposition(|&b| b == b':') {
        Some(i) => &qname[i + 1..],
        None => qname,
    };
    String::from_utf8_lossy(name).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::extract::extract as extract_path;
    use crate::value::PropertyValue;
    use std::io::Write;
    use tempfile::TempDir;

    fn ooxml_file(dir: &TempDir, name: &str, core: &str, app: &str) -> std::path::PathBuf {
        let p = dir.path().join(name);
        let f = std::fs::File::create(&p).unwrap();
        let mut zip = zip::ZipWriter::new(f);
        let opts: zip::write::SimpleFileOptions = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Stored);
        zip.start_file("docProps/core.xml", opts).unwrap();
        zip.write_all(core.as_bytes()).unwrap();
        zip.start_file("docProps/app.xml", opts).unwrap();
        zip.write_all(app.as_bytes()).unwrap();
        zip.finish().unwrap();
        p
    }

    #[test]
    fn ooxml_reads_core_and_app_parts() {
        let dir = TempDir::new().unwrap();
        let p = ooxml_file(
            &dir,
            "report.docx",
            r#"<?xml version="1.0"?><cp:coreProperties xmlns:cp="c" xmlns:dc="d">
               <dc:title>Q3 Report</dc:title>
               <dc:creator>Ada Lovelace</dc:creator>
               <dc:subject>Revenue</dc:subject>
               <cp:keywords>finance; q3</cp:keywords>
               </cp:coreProperties>"#,
            r#"<?xml version="1.0"?><Properties><Application>Microsoft Office Word</Application>
               <Company>Havoc Software</Company><Pages>14</Pages><Words>3200</Words></Properties>"#,
        );
        let props = extract_path(&p).unwrap();
        assert_eq!(
            props.get(PropertyId::Title),
            Some(&PropertyValue::Text("Q3 Report".into()))
        );
        assert_eq!(
            props.get(PropertyId::Author),
            Some(&PropertyValue::Text("Ada Lovelace".into()))
        );
        assert_eq!(
            props.get(PropertyId::Subject),
            Some(&PropertyValue::Text("Revenue".into()))
        );
        assert_eq!(
            props.get(PropertyId::PageCount),
            Some(&PropertyValue::Int(14))
        );
        assert_eq!(
            props.get(PropertyId::WordCount),
            Some(&PropertyValue::Int(3200))
        );
        assert_eq!(
            props.get(PropertyId::CreatedWith),
            Some(&PropertyValue::Text("Microsoft Office Word".into()))
        );
    }

    #[test]
    fn a_presentation_counts_slides_as_pages() {
        let dir = TempDir::new().unwrap();
        let p = ooxml_file(
            &dir,
            "deck.pptx",
            r#"<cp:coreProperties xmlns:cp="c"><dc:title xmlns:dc="d">Deck</dc:title></cp:coreProperties>"#,
            r#"<Properties><Slides>22</Slides></Properties>"#,
        );
        let props = extract_path(&p).unwrap();
        assert_eq!(
            props.get(PropertyId::PageCount),
            Some(&PropertyValue::Int(22))
        );
    }

    #[test]
    fn an_empty_creator_element_does_not_become_an_empty_author() {
        let dir = TempDir::new().unwrap();
        let p = ooxml_file(
            &dir,
            "anon.docx",
            r#"<cp:coreProperties xmlns:cp="c" xmlns:dc="d"><dc:creator/><dc:title>T</dc:title></cp:coreProperties>"#,
            "<Properties/>",
        );
        let props = extract_path(&p).unwrap();
        assert!(!props.contains(PropertyId::Author));
        assert!(props.contains(PropertyId::Title));
    }

    #[test]
    fn local_names_ignore_the_namespace_prefix() {
        let fields = collect_elements(
            br#"<r xmlns:ns0="x"><ns0:title>A</ns0:title><title>B</title></r>"#,
            &["title"],
        );
        assert_eq!(fields.len(), 2);
        assert_eq!(fields[0].1, "A");
    }

    #[test]
    fn xml_entities_are_unescaped_once() {
        let fields = collect_elements(b"<r><title>A &amp; B</title></r>", &["title"]);
        assert_eq!(fields[0].1, "A & B");
    }

    #[test]
    fn a_docx_with_no_metadata_parts_is_not_an_error() {
        let dir = TempDir::new().unwrap();
        let p = dir.path().join("bare.docx");
        let f = std::fs::File::create(&p).unwrap();
        let mut zip = zip::ZipWriter::new(f);
        let opts: zip::write::SimpleFileOptions = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Stored);
        zip.start_file("word/document.xml", opts).unwrap();
        zip.write_all(b"<w:document/>").unwrap();
        zip.finish().unwrap();
        assert!(extract_path(&p).unwrap().is_empty());
    }

    #[test]
    fn pdf_strings_decode_from_both_encodings() {
        let utf16 = lopdf::Object::String(
            vec![0xFE, 0xFF, 0x00, b'H', 0x00, b'i'],
            lopdf::StringFormat::Literal,
        );
        assert_eq!(pdf_string(&utf16).as_deref(), Some("Hi"));
        let latin = lopdf::Object::String(b"Caf\xE9".to_vec(), lopdf::StringFormat::Literal);
        assert_eq!(pdf_string(&latin).as_deref(), Some("Café"));
    }

    #[test]
    fn a_file_that_is_not_a_pdf_is_not_an_error() {
        let dir = TempDir::new().unwrap();
        let p = dir.path().join("fake.pdf");
        std::fs::write(&p, b"this is not a pdf").unwrap();
        assert!(extract_path(&p).unwrap().is_empty());
    }
}
