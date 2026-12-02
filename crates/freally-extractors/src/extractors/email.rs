//! SRC-N14 — the content half of the email extractor.
//!
//! The property half (`from:`, `subject:`, `mail-date:`) lives in
//! `freally-properties`, because those are metadata about the file. This
//! is the other half the roadmap asks for: **bodies feed the content
//! lens, attachments list as virtual entries like archive-peek does.**
//!
//! Output shape, one line per thing:
//!
//! ```text
//! Subject: Quarterly report
//! From: Ada Lovelace <ada@example.com>
//! ...body text...
//! mail.eml!q3-figures.pdf size=48213
//! ```
//!
//! The attachment lines use archive-peek's `container!inner` spelling
//! on purpose: a `content:q3-figures` query already matches that shape,
//! so attachments become findable without a second convention to learn.
//!
//! **No attachment is decoded.** The name and the encoded length are
//! read from the part header; the bytes stay in the file. Indexing the
//! contents of a stranger's attachments is a different feature with a
//! different consent question.

use std::fs::File;
use std::io::{BufReader, Read};
use std::path::Path;

use freally_properties::mime::{base64_decode, decode_words, quoted_printable_decode};

use crate::sink::TextSink;
use crate::{ExtractError, ExtractionStats, Extractor, ExtractorId};

/// Bytes read from one mail file. An mbox can be gigabytes; the tail of
/// a mail archive is worth less per byte than the head, and the cap is
/// what keeps one file from consuming the whole extraction budget.
pub const EMAIL_CAP_BYTES: usize = 16 * 1024 * 1024;

/// Cancel-check granularity, in lines.
const CANCEL_CHECK_EVERY: usize = 512;

/// Headers worth indexing. The rest of a mail header block is routing
/// metadata — `Received:` chains, DKIM signatures, `Message-ID` — which
/// is noise in a full-text index and, in the case of the signatures,
/// pages of base64.
const INDEXED_HEADERS: &[&str] = &["from", "to", "cc", "subject", "date", "reply-to"];

#[derive(Debug, Default, Clone)]
pub struct EmailExtractor {
    pub max_bytes: Option<usize>,
}

impl EmailExtractor {
    pub fn with_max_bytes(max_bytes: usize) -> Self {
        Self {
            max_bytes: Some(max_bytes),
        }
    }

    fn cap(&self) -> usize {
        self.max_bytes.unwrap_or(EMAIL_CAP_BYTES)
    }

    fn claims(path: &Path, magic: &[u8]) -> bool {
        // The extension list is the property lens's, not a second copy:
        // the two had already drifted by one (`.mht`) when they were
        // separate, and a message this extractor declines falls through
        // to the plain-text one, which indexes its routing headers and
        // its base64 attachments verbatim.
        let by_ext = path
            .extension()
            .and_then(|s| s.to_str())
            .and_then(freally_properties::format_for_ext)
            .is_some_and(|f| {
                matches!(
                    f,
                    freally_properties::Format::Eml | freally_properties::Format::Mbox
                )
            });
        if by_ext {
            return true;
        }
        // A file with no extension is still a message if it starts like
        // one. These three openings cover mbox stores and both common
        // ways a single message is saved.
        let head = String::from_utf8_lossy(&magic[..magic.len().min(64)]);
        head.starts_with("From ")
            || head.starts_with("Return-Path:")
            || head.starts_with("Received:")
    }
}

impl Extractor for EmailExtractor {
    fn id(&self) -> ExtractorId {
        ExtractorId::new("email")
    }

    fn matches(&self, path: &Path, magic: &[u8]) -> bool {
        Self::claims(path, magic)
    }

    fn extract(&self, path: &Path, sink: &mut TextSink) -> Result<ExtractionStats, ExtractError> {
        let file = File::open(path).map_err(|e| ExtractError::io(path, e))?;
        let mut reader = BufReader::new(file).take(self.cap() as u64);
        let mut raw = Vec::new();
        reader
            .read_to_end(&mut raw)
            .map_err(|e| ExtractError::io(path, e))?;
        let bytes_in = raw.len() as u64;
        let text = String::from_utf8_lossy(&raw);
        let container = path
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("message");

        let mut in_headers = true;
        let mut header_name = String::new();
        let mut wrote_anything = false;
        // Content-Transfer-Encoding of the part currently being read.
        let mut encoding = Encoding::None;
        let mut skipping_part = false;
        // The multipart boundaries declared so far (`boundary=`), in any
        // header or part header, folded lines included.
        let mut boundaries: Vec<String> = Vec::new();

        for (i, line) in text.lines().enumerate() {
            if i % CANCEL_CHECK_EVERY == 0 && sink.is_cancelled() {
                return Err(ExtractError::Cancelled);
            }

            if let Some(b) = boundary_of(line) {
                boundaries.push(b);
            }
            // A boundary line starts the next part, with none of the last
            // part's encoding or skipping: a text part declaring no
            // encoding after a base64 attachment was read as base64, failed
            // to decode, and was dropped (Gemini's review, B-26).
            if !in_headers
                && let Some(rest) = line.trim_end().strip_prefix("--")
                && boundaries
                    .iter()
                    .any(|b| rest == b || rest.strip_suffix("--") == Some(b.as_str()))
            {
                encoding = Encoding::None;
                skipping_part = false;
                continue;
            }

            // A `From ` line at column zero starts the next message in
            // an mbox, which puts us back in a header block.
            if line.starts_with("From ") && !line.starts_with("From:") {
                in_headers = true;
                encoding = Encoding::None;
                skipping_part = false;
                continue;
            }

            if in_headers {
                if line.trim().is_empty() {
                    in_headers = false;
                    header_name.clear();
                    continue;
                }
                // Folded continuation of the previous header.
                if line.starts_with(' ') || line.starts_with('\t') {
                    if INDEXED_HEADERS.contains(&header_name.as_str()) {
                        push_line(sink, &decode_words(line.trim()))?;
                        wrote_anything = true;
                    }
                    continue;
                }
                let Some((name, value)) = line.split_once(':') else {
                    continue;
                };
                header_name = name.trim().to_ascii_lowercase();
                // A single-part message declares its encoding in the
                // top header block, not in a part header — so the body
                // below has to learn it from here or a quoted-printable
                // message is indexed as `Caf=C3=A9`.
                match header_name.as_str() {
                    "content-transfer-encoding" => {
                        encoding = Encoding::of(&value.to_ascii_lowercase());
                    }
                    "content-type" => {
                        let lower = value.to_ascii_lowercase();
                        skipping_part = !lower.contains("text/") && !lower.contains("multipart/");
                    }
                    _ => {}
                }
                if INDEXED_HEADERS.contains(&header_name.as_str()) {
                    push_line(
                        sink,
                        &format!("{}: {}", name.trim(), decode_words(value.trim())),
                    )?;
                    wrote_anything = true;
                }
                continue;
            }

            // Inside the body. A MIME part header block starts with
            // `Content-` lines after a boundary; both are recognised
            // without tracking the boundary string itself, which a
            // malformed message frequently gets wrong anyway.
            let lower = line.to_ascii_lowercase();
            if lower.starts_with("content-disposition:") && lower.contains("attachment") {
                if let Some(name) = filename_of(line) {
                    push_line(
                        sink,
                        &format!("{container}!{}", super::util::sanitize_inline(&name)),
                    )?;
                    wrote_anything = true;
                }
                skipping_part = true;
                continue;
            }
            if lower.starts_with("content-transfer-encoding:") {
                encoding = Encoding::of(&lower);
                continue;
            }
            if lower.starts_with("content-type:") {
                // A non-text part contributes its name, not its bytes.
                skipping_part = !lower.contains("text/") && !lower.contains("multipart/");
                if let Some(name) = filename_of(line) {
                    push_line(
                        sink,
                        &format!("{container}!{}", super::util::sanitize_inline(&name)),
                    )?;
                    wrote_anything = true;
                }
                continue;
            }
            if lower.starts_with("content-") || lower.starts_with("mime-version:") {
                continue;
            }
            if skipping_part {
                continue;
            }
            let decoded = match encoding {
                Encoding::QuotedPrintable => {
                    String::from_utf8_lossy(&quoted_printable_decode(line)).to_string()
                }
                // Base64 bodies are decoded; a base64 *attachment* never
                // reaches here because its part is skipped above.
                Encoding::Base64 => match base64_decode(line) {
                    Some(bytes) => String::from_utf8_lossy(&bytes).to_string(),
                    None => continue,
                },
                Encoding::None => line.to_string(),
            };
            if decoded.trim().is_empty() {
                continue;
            }
            push_line(sink, &decoded)?;
            wrote_anything = true;
        }

        if !wrote_anything {
            return Err(ExtractError::Malformed(
                "no mail headers or body found".into(),
            ));
        }
        Ok(ExtractionStats {
            bytes_in,
            bytes_out: sink.len() as u64,
            ..Default::default()
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Encoding {
    None,
    QuotedPrintable,
    Base64,
}

impl Encoding {
    fn of(lower_line: &str) -> Self {
        if lower_line.contains("quoted-printable") {
            Encoding::QuotedPrintable
        } else if lower_line.contains("base64") {
            Encoding::Base64
        } else {
            Encoding::None
        }
    }
}

fn push_line(sink: &mut TextSink, s: &str) -> Result<(), ExtractError> {
    sink.push_str(s)
        .and_then(|_| sink.push_str("\n"))
        .map_err(|_| ExtractError::OutputTooLarge { cap: sink.cap() })
}

/// `filename="q3.pdf"` or `name=q3.pdf`, from a `Content-*` line.
/// The `boundary=` parameter on a `Content-Type` line or its folded
/// continuation, quoted or not.
fn boundary_of(line: &str) -> Option<String> {
    let lower = line.to_ascii_lowercase();
    let at = lower.find("boundary=")? + "boundary=".len();
    let rest = line.get(at..)?.trim();
    let value = match rest.strip_prefix('"') {
        Some(quoted) => quoted.split('"').next().unwrap_or(""),
        None => rest.split(';').next().unwrap_or("").trim(),
    };
    (!value.is_empty()).then(|| value.to_string())
}

fn filename_of(line: &str) -> Option<String> {
    let lower = line.to_ascii_lowercase();
    let at = lower
        .find("filename=")
        .map(|i| i + "filename=".len())
        .or_else(|| lower.find("name=").map(|i| i + "name=".len()))?;
    let rest = line.get(at..)?.trim();
    let value = match rest.strip_prefix('"') {
        Some(quoted) => quoted.split('"').next().unwrap_or(""),
        None => rest.split(';').next().unwrap_or("").trim(),
    };
    let value = value.trim();
    if value.is_empty() {
        None
    } else {
        Some(value.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    const MESSAGE: &str = "Return-Path: <ada@example.com>\r\n\
         From: Ada Lovelace <ada@example.com>\r\n\
         To: Charles <charles@example.com>\r\n\
         Message-ID: <abc@example.com>\r\n\
         Subject: =?UTF-8?B?UXVhcnRlcmx5IFJlcG9ydA==?=\r\n\
         Content-Type: multipart/mixed; boundary=b\r\n\
         \r\n\
         --b\r\n\
         Content-Type: text/plain; charset=utf-8\r\n\
         \r\n\
         The engine is finished and the numbers are attached.\r\n\
         --b\r\n\
         Content-Type: application/pdf; name=\"q3-figures.pdf\"\r\n\
         Content-Disposition: attachment; filename=\"q3-figures.pdf\"\r\n\
         Content-Transfer-Encoding: base64\r\n\
         \r\n\
         JVBERi0xLjQKJUVPRgo=\r\n\
         --b--\r\n";

    fn extract_to_string(name: &str, body: &str) -> String {
        let dir = tempdir().unwrap();
        let p = dir.path().join(name);
        std::fs::write(&p, body).unwrap();
        let mut sink = TextSink::new(64 * 1024);
        EmailExtractor::default().extract(&p, &mut sink).unwrap();
        String::from_utf8_lossy(sink.as_bytes()).to_string()
    }

    #[test]
    fn headers_body_and_attachments_all_reach_the_sink() {
        let out = extract_to_string("note.eml", MESSAGE);
        assert!(out.contains("From: Ada Lovelace"), "{out}");
        // The encoded subject is decoded, or `subject:quarterly` finds
        // nothing.
        assert!(out.contains("Subject: Quarterly Report"), "{out}");
        assert!(out.contains("The engine is finished"), "{out}");
        // The attachment is a virtual entry, spelled like archive-peek.
        assert!(out.contains("note.eml!q3-figures.pdf"), "{out}");
    }

    /// B-26 (Gemini, 2026-12-01): a part's encoding was never reset at the
    /// next part, so a text part that declares none (7bit) after a base64
    /// attachment was read as base64, failed to decode, and was dropped.
    #[test]
    fn a_plain_part_after_a_base64_attachment_is_read() {
        let message = concat!(
            "From: Ada Lovelace <ada@example.com>\r\n",
            "Subject: Minutes\r\n",
            "Content-Type: multipart/mixed;\r\n",
            "\tboundary=\"XyZ\"\r\n",
            "\r\n",
            "--XyZ\r\n",
            "Content-Type: application/pdf; name=\"a.pdf\"\r\n",
            "Content-Transfer-Encoding: base64\r\n",
            "Content-Disposition: attachment; filename=\"a.pdf\"\r\n",
            "\r\n",
            "JVBERi0xLjQK\r\n",
            "--XyZ\r\n",
            "Content-Type: text/plain\r\n",
            "\r\n",
            "Meeting notes are here.\r\n",
            "--XyZ--\r\n",
        );
        let out = extract_to_string("minutes.eml", message);
        assert!(out.contains("Meeting notes are here."), "{out}");
        assert!(!out.contains("JVBERi0"), "{out}");
    }

    #[test]
    fn attachment_bytes_are_not_indexed() {
        let out = extract_to_string("note.eml", MESSAGE);
        // `JVBERi0` is the base64 of `%PDF-1.4`; neither spelling of it
        // belongs in a full-text index.
        assert!(!out.contains("JVBERi0"), "{out}");
        assert!(!out.contains("%PDF"), "{out}");
    }

    #[test]
    fn routing_headers_are_left_out() {
        let out = extract_to_string("note.eml", MESSAGE);
        assert!(!out.contains("Message-ID"), "{out}");
        assert!(!out.contains("Return-Path"), "{out}");
    }

    #[test]
    fn an_mbox_yields_every_message() {
        let mbox = format!(
            "From ada@example.com Tue Mar 04 17:22:31 2024\r\n{MESSAGE}\
             From charles@example.com Wed Mar 05 09:00:00 2024\r\n\
             From: Charles <charles@example.com>\r\n\
             Subject: Re: engine\r\n\
             \r\n\
             Splendid work.\r\n"
        );
        let out = extract_to_string("store.mbox", &mbox);
        assert!(out.contains("Quarterly Report"), "{out}");
        assert!(out.contains("Re: engine"), "{out}");
        assert!(out.contains("Splendid work"), "{out}");
    }

    #[test]
    fn quoted_printable_bodies_are_decoded() {
        let msg = "From: a@b\r\nSubject: x\r\nContent-Transfer-Encoding: quoted-printable\r\n\r\n\
                   Caf=C3=A9 was closed\r\n";
        let out = extract_to_string("qp.eml", msg);
        assert!(out.contains("Café was closed"), "{out}");
    }

    #[test]
    fn an_attachment_name_cannot_forge_extra_lines() {
        let msg = "From: a@b\r\nSubject: x\r\n\r\n\
                   Content-Disposition: attachment; filename=\"evil\nname.pdf\"\r\n";
        let out = extract_to_string("hostile.eml", msg);
        assert!(!out.contains("evil\nname"), "{out}");
    }

    #[test]
    fn claims_by_extension_and_by_opening_line() {
        let e = EmailExtractor::default();
        assert!(e.matches(Path::new("a.eml"), b""));
        assert!(e.matches(Path::new("a.mbox"), b""));
        assert!(e.matches(Path::new("saved"), b"From ada@example.com Tue"));
        assert!(!e.matches(Path::new("notes.txt"), b"hello"));
    }

    #[test]
    fn a_file_with_no_headers_is_malformed_rather_than_empty() {
        let dir = tempdir().unwrap();
        let p = dir.path().join("empty.eml");
        std::fs::write(&p, b"\r\n\r\n").unwrap();
        let mut sink = TextSink::new(1024);
        assert!(matches!(
            EmailExtractor::default().extract(&p, &mut sink),
            Err(ExtractError::Malformed(_))
        ));
    }

    #[test]
    fn filenames_parse_from_both_spellings() {
        assert_eq!(
            filename_of(r#"Content-Disposition: attachment; filename="q3.pdf""#).as_deref(),
            Some("q3.pdf")
        );
        assert_eq!(
            filename_of("Content-Type: application/pdf; name=q3.pdf").as_deref(),
            Some("q3.pdf")
        );
        assert_eq!(filename_of("Content-Type: text/plain"), None);
    }
}
