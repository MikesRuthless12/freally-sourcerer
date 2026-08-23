//! SRC-N14 — the property half of the email extractor.
//!
//! `From`, `To`, `Subject` and `Date` off an RFC-822 header block, plus
//! an attachment count and — for an mbox — how many messages the store
//! holds. The body and the attachment list are the content lens's half
//! and live in `freally-extractors`.
//!
//! **Encoded words are decoded.** A real subject line reads
//! `=?UTF-8?B?UXVhcnRlcmx5IFJlcG9ydA==?=` on the wire, and a lens that
//! indexed it that way would answer `subject:quarterly` with nothing.
//! Both encodings RFC-2047 defines are handled, and anything that fails
//! to decode falls back to the raw text rather than to nothing.

use std::path::Path;

use crate::error::PropertyError;
use crate::map::PropertyMap;
use crate::registry::PropertyId;

use super::util::{days_from_civil, read_head};
use super::{ExtractOpts, Format};

/// A header block is a few kilobytes. For an mbox this also bounds how
/// far the message count can see, which is why it is generous.
const HEAD_BYTES: usize = 1024 * 1024;

pub(crate) fn extract(
    path: &Path,
    format: Format,
    opts: &ExtractOpts,
) -> Result<PropertyMap, PropertyError> {
    let body = read_head(path, HEAD_BYTES)?;
    let text = String::from_utf8_lossy(&body);
    let mut props = PropertyMap::new();

    if format == Format::Mbox {
        // Messages are separated by a line beginning `From ` — the
        // "From_" line, which is not the `From:` header.
        let count = text
            .lines()
            .filter(|l| l.starts_with("From ") && !l.starts_with("From:"))
            .count();
        if count == 0 {
            return Err(PropertyError::malformed("mbox", path, "no From_ separator"));
        }
        props.insert(PropertyId::MessageCount, count as i64);
    }

    let headers = header_block(&text);
    if headers.is_empty() {
        return Err(PropertyError::malformed("email", path, "no header block"));
    }
    read_headers(&headers, &mut props);

    // Attachments: one `Content-Disposition: attachment` per part. Read
    // over the whole head rather than the header block, because that is
    // where the parts are.
    let attachments = text
        .to_ascii_lowercase()
        .matches("content-disposition: attachment")
        .count();
    props.insert(PropertyId::AttachmentCount, attachments as i64);
    let _ = opts;

    if props.len() <= 1 {
        return Err(PropertyError::malformed(
            "email",
            path,
            "no recognised headers",
        ));
    }
    Ok(props)
}

/// Everything up to the first blank line, with continuation lines
/// folded back onto the header they belong to.
fn header_block(text: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    for line in text.lines() {
        if line.trim().is_empty() {
            break;
        }
        // A leading space or tab continues the previous header.
        if line.starts_with(' ') || line.starts_with('\t') {
            if let Some(last) = out.last_mut() {
                last.1.push(' ');
                last.1.push_str(line.trim());
            }
            continue;
        }
        if let Some((name, value)) = line.split_once(':') {
            out.push((name.trim().to_ascii_lowercase(), value.trim().to_string()));
        }
        if out.len() > 256 {
            break;
        }
    }
    out
}

fn read_headers(headers: &[(String, String)], props: &mut PropertyMap) {
    for (name, value) in headers {
        match name.as_str() {
            "from" => props.insert_text(PropertyId::From, decode_words(value)),
            "to" => props.insert_text(PropertyId::MailTo, decode_words(value)),
            "subject" => props.insert_text(PropertyId::Subject, decode_words(value)),
            "date" => {
                if let Some(secs) = parse_rfc2822(value) {
                    props.insert(PropertyId::MailDate, secs);
                }
            }
            "x-mailer" | "user-agent" => props.insert_text(PropertyId::CreatedWith, value),
            _ => {}
        }
    }
}

/// RFC-2047 encoded words: `=?charset?B?base64?=` or `=?charset?Q?qp?=`.
///
/// `pub(crate)` and re-exported from the crate root: the content-lens
/// email extractor in `freally-extractors` decodes the same headers,
/// and this crate is already in its dependency graph. One decoder, so a
/// subject cannot arrive decoded in the property and raw in the index.
pub fn decode_words(raw: &str) -> String {
    if !raw.contains("=?") {
        return raw.to_string();
    }
    let mut out = String::with_capacity(raw.len());
    let mut rest = raw;
    while let Some(start) = rest.find("=?") {
        out.push_str(&rest[..start]);
        let after = &rest[start + 2..];
        // charset ? encoding ? text ?=
        let Some(end) = after.find("?=") else {
            out.push_str(&rest[start..]);
            return out;
        };
        let word = &after[..end];
        let decoded = decode_one_word(word);
        match decoded {
            Some(text) => out.push_str(&text),
            None => out.push_str(&rest[start..start + 2 + end + 2]),
        }
        rest = &after[end + 2..];
    }
    out.push_str(rest);
    out
}

fn decode_one_word(word: &str) -> Option<String> {
    let mut parts = word.splitn(3, '?');
    let _charset = parts.next()?;
    let encoding = parts.next()?;
    let payload = parts.next()?;
    let bytes = match encoding.to_ascii_uppercase().as_str() {
        "B" => base64_decode(payload)?,
        "Q" => quoted_printable_decode(payload),
        _ => return None,
    };
    // Every charset is decoded as UTF-8 with replacement. A Latin-1
    // subject decoded this way keeps its ASCII, which is what a search
    // matches on; getting the accented byte exactly right would mean
    // carrying an encoding table for a field this small.
    Some(String::from_utf8_lossy(&bytes).to_string())
}
/// Base64, tolerant of the line breaks a mail header carries.
pub fn base64_decode(s: &str) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(s.len() * 3 / 4);
    let mut acc = 0u32;
    let mut bits = 0u32;
    for c in s.bytes() {
        let v = match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            b'=' => break,
            b'\r' | b'\n' | b' ' => continue,
            _ => return None,
        };
        acc = (acc << 6) | u32::from(v);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((acc >> bits) as u8);
        }
    }
    Some(out)
}
/// Quoted-printable, in the encoded-word dialect where `_` is a space.
pub fn quoted_printable_decode(s: &str) -> Vec<u8> {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            // In an encoded word, `_` stands for a space.
            b'_' => {
                out.push(b' ');
                i += 1;
            }
            b'=' if i + 2 < bytes.len() => {
                let hex = std::str::from_utf8(&bytes[i + 1..i + 3]).ok();
                match hex.and_then(|h| u8::from_str_radix(h, 16).ok()) {
                    Some(v) => {
                        out.push(v);
                        i += 3;
                    }
                    None => {
                        out.push(bytes[i]);
                        i += 1;
                    }
                }
            }
            b => {
                out.push(b);
                i += 1;
            }
        }
    }
    out
}

/// `Tue, 4 Mar 2024 17:22:31 +0000` — RFC-2822, with the offset applied
/// so the stored value is UTC seconds.
fn parse_rfc2822(raw: &str) -> Option<i64> {
    let raw = raw.trim();
    // Drop the optional day-of-week.
    let rest = match raw.split_once(',') {
        Some((_, rest)) => rest.trim(),
        None => raw,
    };
    let mut parts = rest.split_whitespace();
    let day: i64 = parts.next()?.parse().ok()?;
    let month = month_number(parts.next()?)?;
    let year_raw: i64 = parts.next()?.parse().ok()?;
    // Two-digit years are pre-2000 mail; RFC-2822 says 00-49 are 20xx.
    let year = match year_raw {
        0..=49 => 2000 + year_raw,
        50..=99 => 1900 + year_raw,
        y => y,
    };
    let time = parts.next()?;
    let mut hms = time.split(':');
    let hour: i64 = hms.next()?.parse().ok()?;
    let minute: i64 = hms.next()?.parse().ok()?;
    let second: i64 = hms.next().unwrap_or("0").parse().ok()?;
    if !(1..=31).contains(&day) || hour > 23 || minute > 59 || second > 60 {
        return None;
    }

    let offset_secs = parts.next().and_then(parse_zone).unwrap_or(0);
    Some(
        days_from_civil(year, month, day as u32) * 86_400 + hour * 3600 + minute * 60 + second
            - offset_secs,
    )
}

fn month_number(name: &str) -> Option<u32> {
    const MONTHS: [&str; 12] = [
        "jan", "feb", "mar", "apr", "may", "jun", "jul", "aug", "sep", "oct", "nov", "dec",
    ];
    let lower = name.to_ascii_lowercase();
    MONTHS
        .iter()
        .position(|m| lower.starts_with(m))
        .map(|i| i as u32 + 1)
}

/// `+0100`, `-0500`, or one of the obsolete names. Returns the offset
/// in seconds *east* of UTC, which is what gets subtracted.
fn parse_zone(zone: &str) -> Option<i64> {
    let bytes = zone.as_bytes();
    if matches!(bytes.first(), Some(b'+') | Some(b'-')) && zone.len() >= 5 {
        let sign = if bytes[0] == b'-' { -1 } else { 1 };
        let hours: i64 = zone.get(1..3)?.parse().ok()?;
        let minutes: i64 = zone.get(3..5)?.parse().ok()?;
        return Some(sign * (hours * 3600 + minutes * 60));
    }
    match zone.to_ascii_uppercase().as_str() {
        "UT" | "UTC" | "GMT" | "Z" => Some(0),
        "EST" => Some(-5 * 3600),
        "EDT" => Some(-4 * 3600),
        "CST" => Some(-6 * 3600),
        "CDT" => Some(-5 * 3600),
        "MST" => Some(-7 * 3600),
        "MDT" => Some(-6 * 3600),
        "PST" => Some(-8 * 3600),
        "PDT" => Some(-7 * 3600),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::extract::extract as extract_path;
    use crate::value::PropertyValue;
    use tempfile::TempDir;

    const MESSAGE: &str = "From: Ada Lovelace <ada@example.com>\r\n\
         To: Charles <charles@example.com>\r\n\
         Subject: Quarterly Report\r\n\
         Date: Tue, 4 Mar 2024 17:22:31 +0000\r\n\
         Content-Type: multipart/mixed; boundary=b\r\n\
         \r\n\
         --b\r\n\
         Content-Disposition: attachment; filename=\"q3.pdf\"\r\n\
         \r\n\
         (bytes)\r\n";

    #[test]
    fn eml_reads_the_four_headers_and_counts_attachments() {
        let dir = TempDir::new().unwrap();
        let p = dir.path().join("note.eml");
        std::fs::write(&p, MESSAGE).unwrap();
        let props = extract_path(&p).unwrap();
        assert_eq!(
            props.get(PropertyId::From),
            Some(&PropertyValue::Text(
                "Ada Lovelace <ada@example.com>".into()
            ))
        );
        assert_eq!(
            props.get(PropertyId::Subject),
            Some(&PropertyValue::Text("Quarterly Report".into()))
        );
        assert_eq!(
            props.get(PropertyId::AttachmentCount),
            Some(&PropertyValue::Int(1))
        );
        // 2024-03-04 17:22:31 UTC.
        assert_eq!(
            props.get(PropertyId::MailDate),
            Some(&PropertyValue::Int(
                19_786 * 86_400 + 17 * 3600 + 22 * 60 + 31
            ))
        );
    }

    #[test]
    fn mbox_counts_its_messages() {
        let dir = TempDir::new().unwrap();
        let p = dir.path().join("store.mbox");
        let body = format!(
            "From ada@example.com Tue Mar 04 17:22:31 2024\r\n{MESSAGE}\r\nFrom charles@example.com Wed Mar 05 09:00:00 2024\r\n{MESSAGE}"
        );
        std::fs::write(&p, body).unwrap();
        let props = extract_path(&p).unwrap();
        assert_eq!(
            props.get(PropertyId::MessageCount),
            Some(&PropertyValue::Int(2))
        );
    }

    #[test]
    fn folded_headers_are_rejoined() {
        let headers = header_block("Subject: a very\r\n  long subject\r\nFrom: x\r\n\r\nbody\r\n");
        assert_eq!(headers[0], ("subject".into(), "a very long subject".into()));
        assert_eq!(headers.len(), 2);
    }

    #[test]
    fn encoded_words_decode_from_both_encodings() {
        assert_eq!(
            decode_words("=?UTF-8?B?UXVhcnRlcmx5IFJlcG9ydA==?="),
            "Quarterly Report"
        );
        assert_eq!(decode_words("=?UTF-8?Q?Caf=C3=A9_time?="), "Café time");
        // Text around the word survives.
        assert_eq!(decode_words("Re: =?UTF-8?B?aGk=?= now"), "Re: hi now");
        // Something that is not an encoded word is left exactly as it is.
        assert_eq!(decode_words("plain subject"), "plain subject");
        assert_eq!(decode_words("=?broken"), "=?broken");
    }

    #[test]
    fn an_unknown_encoding_keeps_the_raw_text() {
        assert_eq!(decode_words("=?UTF-8?X?zzz?="), "=?UTF-8?X?zzz?=");
    }

    #[test]
    fn dates_apply_their_zone_offset() {
        let utc = parse_rfc2822("Tue, 4 Mar 2024 17:22:31 +0000").unwrap();
        let plus_one = parse_rfc2822("Tue, 4 Mar 2024 18:22:31 +0100").unwrap();
        let minus_five = parse_rfc2822("Tue, 4 Mar 2024 12:22:31 -0500").unwrap();
        assert_eq!(utc, plus_one);
        assert_eq!(utc, minus_five);
        assert_eq!(parse_rfc2822("4 Mar 2024 17:22:31 GMT"), Some(utc));
    }

    #[test]
    fn two_digit_years_follow_the_rfc_rule() {
        let old = parse_rfc2822("1 Jan 99 00:00:00 +0000").unwrap();
        let new = parse_rfc2822("1 Jan 05 00:00:00 +0000").unwrap();
        assert!(old < new, "1999 should precede 2005");
    }

    #[test]
    fn a_malformed_date_is_dropped_rather_than_guessed() {
        assert_eq!(parse_rfc2822("not a date"), None);
        assert_eq!(parse_rfc2822("Tue, 40 Mar 2024 17:22:31 +0000"), None);
        assert_eq!(parse_rfc2822(""), None);
    }

    #[test]
    fn a_file_that_is_not_a_message_is_not_an_error() {
        let dir = TempDir::new().unwrap();
        let p = dir.path().join("fake.eml");
        std::fs::write(&p, b"\r\nno headers at all").unwrap();
        assert!(extract_path(&p).unwrap().is_empty());
    }
}
