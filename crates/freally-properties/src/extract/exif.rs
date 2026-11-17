//! SRC-N03 — EXIF, and the TIFF IFD machinery it shares with `.tif`.
//!
//! One parser, two callers: a JPEG hands us the payload of its APP1
//! segment, a TIFF hands us the whole file. Both are the same structure
//! — a byte-order mark, an IFD chain, and typed entries whose values sit
//! inline when they fit in four bytes and at an offset when they do not.
//!
//! Written here rather than taken from a crate for one reason that
//! matters and one that does not. The one that matters: this parser
//! reads eight tags and must never panic on a file someone else wrote,
//! so it is small enough to hold in the head and every read is checked.
//! The one that does not: it is about two hundred lines.
//!
//! **Deliberately not read: GPS coordinates.** SRC-N03 asks for a
//! has-GPS flag, and that is all this stores. The latitude of a photo is
//! the single most sensitive thing in its metadata, and a search index
//! is a bad place to keep a copy of it.

use crate::map::PropertyMap;
use crate::registry::PropertyId;

use super::util::{Bytes, cstr, days_from_civil};

// IFD0 / TIFF tags.
const TAG_IMAGE_WIDTH: u16 = 0x0100;
const TAG_IMAGE_LENGTH: u16 = 0x0101;
const TAG_BITS_PER_SAMPLE: u16 = 0x0102;
const TAG_PHOTOMETRIC: u16 = 0x0106;
const TAG_MAKE: u16 = 0x010F;
const TAG_MODEL: u16 = 0x0110;
const TAG_ORIENTATION: u16 = 0x0112;
const TAG_SAMPLES_PER_PIXEL: u16 = 0x0115;
const TAG_SOFTWARE: u16 = 0x0131;
const TAG_EXTRA_SAMPLES: u16 = 0x0152;
const TAG_ICC_PROFILE: u16 = 0x8773;
const TAG_EXIF_IFD: u16 = 0x8769;
const TAG_GPS_IFD: u16 = 0x8825;

// Exif sub-IFD tags.
const TAG_FNUMBER: u16 = 0x829D;
const TAG_ISO: u16 = 0x8827;
const TAG_ISO_SENSITIVITY: u16 = 0x8833;
const TAG_DATE_TIME_ORIGINAL: u16 = 0x9003;
const TAG_APERTURE_VALUE: u16 = 0x9202;
const TAG_FLASH: u16 = 0x9209;
const TAG_FOCAL_LENGTH: u16 = 0x920A;
const TAG_COLOR_SPACE: u16 = 0xA001;
const TAG_PIXEL_X: u16 = 0xA002;
const TAG_PIXEL_Y: u16 = 0xA003;

/// Entries in one IFD, and IFDs in one chain. A corrupt count field can
/// claim sixty-five thousand entries; a corrupt next-IFD pointer can
/// point at itself. Both are bounded here rather than trusted.
const MAX_ENTRIES: usize = 512;
const MAX_IFDS: usize = 8;

/// What the caller learns that is not a property in its own right.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct TiffInfo {
    /// EXIF orientation 5..8 — the stored width and height are the
    /// display height and width. The image extractor swaps them before
    /// deciding landscape or portrait, which is why this is returned
    /// rather than stored: `orientation:` answers about the picture as
    /// you see it, not about the buffer as the sensor wrote it.
    pub rotated: bool,
}

#[derive(Debug, Clone, Copy)]
struct Entry {
    tag: u16,
    typ: u16,
    count: u32,
    /// The raw 4-byte value field, still in file order.
    value_off: usize,
}

/// Parse a TIFF-structured block. `buf` starts at the byte-order mark.
///
/// `image_tags` selects whether IFD0's dimension tags are stored: a
/// `.tif` wants them, a JPEG does not (its SOF marker is authoritative
/// and its EXIF copy is frequently a thumbnail's).
pub(crate) fn parse_tiff(
    buf: &[u8],
    props: &mut PropertyMap,
    image_tags: bool,
) -> Option<TiffInfo> {
    parse_tiff_bytes(Bytes::new(buf), props, image_tags)
}

/// [`parse_tiff`] over bytes that may be two windows of a file: a TIFF
/// whose directory lies past the head.
pub(crate) fn parse_tiff_bytes(
    b: Bytes<'_>,
    props: &mut PropertyMap,
    image_tags: bool,
) -> Option<TiffInfo> {
    let mut info = TiffInfo::default();
    let little = match b.slice(0, 2)? {
        b"II" => true,
        b"MM" => false,
        _ => return None,
    };
    if b.u16_at(2, little)? != 42 {
        return None;
    }
    let mut next = b.u32_at(4, little)? as usize;

    let mut exif_ifd = None;
    // `Some(None)`: IFD0 has a GPS pointer that cannot be read.
    let mut gps_ifd: Option<Option<usize>> = None;
    let mut ifds_read = 0;
    let mut seen: Vec<usize> = Vec::new();

    while next != 0 && ifds_read < MAX_IFDS {
        // A next-pointer that revisits an IFD is a loop; stop rather
        // than walk it MAX_IFDS times.
        if seen.contains(&next) {
            break;
        }
        seen.push(next);
        ifds_read += 1;

        let Some(entries) = read_ifd(&b, next, little) else {
            // IFD0 out of reach is no TIFF at all. A later directory (a
            // thumbnail, a second page) past the bytes read takes
            // nothing from what IFD0 said.
            if ifds_read == 1 {
                return None;
            }
            break;
        };
        // IFD0 is the picture. A later directory, a thumbnail or a second
        // page, never answers for its size, depth, coding or turn.
        let picture = image_tags && ifds_read == 1;
        for e in &entries {
            match e.tag {
                TAG_MAKE => props.insert_text(PropertyId::CameraMake, string_value(&b, e, little)),
                TAG_MODEL => {
                    props.insert_text(PropertyId::CameraModel, string_value(&b, e, little))
                }
                TAG_SOFTWARE => {
                    props.insert_text(PropertyId::CreatedWith, string_value(&b, e, little))
                }
                TAG_ORIENTATION if ifds_read == 1 => {
                    // 1..8; 5..8 are the rotated-by-90 cases, where the
                    // stored width is the displayed height.
                    if let Some(v) = uint_value(&b, e, little) {
                        info.rotated = (5..=8).contains(&v);
                    }
                }
                TAG_EXIF_IFD if exif_ifd.is_none() => {
                    exif_ifd = uint_value(&b, e, little).map(|v| v as usize)
                }
                TAG_GPS_IFD if gps_ifd.is_none() => {
                    gps_ifd = Some(uint_value(&b, e, little).map(|v| v as usize))
                }
                TAG_ICC_PROFILE => props.insert(PropertyId::IccProfile, true),
                TAG_IMAGE_WIDTH if picture => {
                    if let Some(v) = uint_value(&b, e, little) {
                        props.insert(PropertyId::Width, v as i64);
                    }
                }
                TAG_IMAGE_LENGTH if picture => {
                    if let Some(v) = uint_value(&b, e, little) {
                        props.insert(PropertyId::Height, v as i64);
                    }
                }
                TAG_BITS_PER_SAMPLE if picture => {
                    // One entry per sample; the sum is the pixel depth,
                    // of every sample or none (a cut file would sum
                    // the ones it kept).
                    let total: u32 = (0..e.count.min(8))
                        .map(|i| nth_uint(&b, e, little, i as usize))
                        .sum::<Option<u32>>()
                        .unwrap_or(0);
                    if total > 0 {
                        props.insert(PropertyId::BitDepth, total as i64);
                    }
                }
                TAG_PHOTOMETRIC if picture => {
                    if let Some(v) = uint_value(&b, e, little) {
                        props.insert(PropertyId::ColorSpace, photometric_word(v));
                    }
                }
                TAG_EXTRA_SAMPLES if picture => {
                    // Any extra sample at all means a channel beyond the
                    // colour ones, which for every real TIFF is alpha.
                    props.insert(PropertyId::HasAlpha, e.count > 0);
                }
                TAG_SAMPLES_PER_PIXEL => {}
                _ => {}
            }
        }

        next = b.u32_at(next + 2 + entries.len() * 12, little).unwrap_or(0) as usize;
    }

    if let Some(off) = exif_ifd {
        read_exif_subifd(&b, off, little, props);
    }
    match gps_ifd {
        // Presence of the sub-IFD is not enough — cameras write an empty
        // one with location services off. One entry beyond the version
        // tag is what "this photo knows where it was" means. A directory
        // cut short says neither.
        Some(Some(off)) => {
            if let Some(entries) = read_ifd(&b, off, little) {
                props.insert(PropertyId::HasGps, entries.len() > 1);
            }
        }
        // A pointer that cannot be read says nothing either way.
        Some(None) => {}
        // IFD0, read whole, points at no GPS directory: the picture does
        // not know where it was taken, and `has-gps:no` has to find it.
        None => props.insert(PropertyId::HasGps, false),
    }
    Some(info)
}

fn read_exif_subifd(b: &Bytes<'_>, off: usize, little: bool, props: &mut PropertyMap) {
    let Some(entries) = read_ifd(b, off, little) else {
        return;
    };
    let mut iso: Option<u32> = None;
    for e in &entries {
        match e.tag {
            TAG_DATE_TIME_ORIGINAL => {
                if let Some(secs) = parse_exif_datetime(&string_value(b, e, little)) {
                    props.insert(PropertyId::DateTaken, secs);
                }
            }
            TAG_ISO | TAG_ISO_SENSITIVITY => {
                iso = iso.or_else(|| uint_value(b, e, little));
            }
            TAG_FNUMBER => {
                if let Some(v) = rational_value(b, e, little) {
                    props.insert(PropertyId::Aperture, v);
                }
            }
            TAG_APERTURE_VALUE => {
                // APEX: f-number = sqrt(2)^Av. Only used when the plain
                // FNumber tag is absent, so it never overwrites the
                // direct reading.
                if !props.contains(PropertyId::Aperture) {
                    if let Some(av) = rational_value(b, e, little) {
                        props.insert(PropertyId::Aperture, 2f64.powf(av / 2.0));
                    }
                }
            }
            TAG_FOCAL_LENGTH => {
                if let Some(v) = rational_value(b, e, little) {
                    props.insert(PropertyId::FocalLength, v);
                }
            }
            TAG_FLASH => {
                // Bit 0 is "fired". The rest describe return detection
                // and mode, and none of them answer the question asked.
                if let Some(v) = uint_value(b, e, little) {
                    props.insert(PropertyId::Flash, v & 1 == 1);
                }
            }
            TAG_COLOR_SPACE => {
                if let Some(v) = uint_value(b, e, little) {
                    let word = match v {
                        1 => "sRGB",
                        2 => "Adobe RGB",
                        0xFFFF => "uncalibrated",
                        _ => "",
                    };
                    props.insert_text(PropertyId::ColorSpace, word);
                }
            }
            TAG_PIXEL_X => {
                if let Some(v) = uint_value(b, e, little) {
                    props.insert(PropertyId::Width, v as i64);
                }
            }
            TAG_PIXEL_Y => {
                if let Some(v) = uint_value(b, e, little) {
                    props.insert(PropertyId::Height, v as i64);
                }
            }
            _ => {}
        }
    }
    if let Some(iso) = iso {
        props.insert(PropertyId::Iso, iso as i64);
    }
}

fn read_ifd(b: &Bytes<'_>, off: usize, little: bool) -> Option<Vec<Entry>> {
    let count = b.u16_at(off, little)? as usize;
    if count > MAX_ENTRIES {
        return None;
    }
    let mut out = Vec::with_capacity(count);
    for i in 0..count {
        let at = off + 2 + i * 12;
        out.push(Entry {
            tag: b.u16_at(at, little)?,
            typ: b.u16_at(at + 2, little)?,
            count: b.u32_at(at + 4, little)?,
            value_off: at + 8,
        });
    }
    Some(out)
}

fn type_size(typ: u16) -> usize {
    match typ {
        1 | 2 | 6 | 7 => 1,
        3 | 8 => 2,
        // 13 is IFD: an offset to a directory, written as a LONG is.
        4 | 9 | 11 | 13 => 4,
        5 | 10 | 12 => 8,
        _ => 0,
    }
}

/// Where an entry's payload actually lives: inline in the 4-byte value
/// field when it fits, at the offset that field holds when it does not.
fn payload_at(b: &Bytes<'_>, e: &Entry, little: bool) -> Option<usize> {
    let size = type_size(e.typ).checked_mul(e.count as usize)?;
    if size <= 4 {
        Some(e.value_off)
    } else {
        Some(b.u32_at(e.value_off, little)? as usize)
    }
}

fn string_value(b: &Bytes<'_>, e: &Entry, little: bool) -> String {
    if e.typ != 2 {
        return String::new();
    }
    let Some(at) = payload_at(b, e, little) else {
        return String::new();
    };
    match b.slice(at, e.count as usize) {
        Some(raw) => cstr(raw),
        None => String::new(),
    }
}

fn nth_uint(b: &Bytes<'_>, e: &Entry, little: bool, n: usize) -> Option<u32> {
    let at = payload_at(b, e, little)? + n * type_size(e.typ);
    match e.typ {
        1 | 6 | 7 => b.u8(at).map(u32::from),
        3 | 8 => b.u16_at(at, little).map(u32::from),
        4 | 9 | 13 => b.u32_at(at, little),
        _ => None,
    }
}

fn uint_value(b: &Bytes<'_>, e: &Entry, little: bool) -> Option<u32> {
    nth_uint(b, e, little, 0)
}

fn rational_value(b: &Bytes<'_>, e: &Entry, little: bool) -> Option<f64> {
    if !matches!(e.typ, 5 | 10) {
        return None;
    }
    let at = payload_at(b, e, little)?;
    let num = b.u32_at(at, little)?;
    let den = b.u32_at(at + 4, little)?;
    if den == 0 {
        return None;
    }
    if e.typ == 10 {
        Some(num as i32 as f64 / den as i32 as f64)
    } else {
        Some(num as f64 / den as f64)
    }
}

fn photometric_word(v: u32) -> &'static str {
    match v {
        0 | 1 => "grayscale",
        2 => "rgb",
        3 => "palette",
        5 => "cmyk",
        6 => "ycbcr",
        8..=10 => "lab",
        _ => "unknown",
    }
}

/// `"2024:03:04 17:22:31"` — EXIF's own format, and the only one it
/// promises. No timezone is recorded (the optional OffsetTime tags are
/// rare enough that assuming them would be worse than not), so the value
/// is treated as UTC and documented as such: `date-taken:2024-03-04`
/// answers about the day the camera thought it was.
fn parse_exif_datetime(s: &str) -> Option<i64> {
    let s = s.trim();
    if s.len() < 19 {
        return None;
    }
    let bytes = s.as_bytes();
    let num = |from: usize, len: usize| -> Option<i64> {
        std::str::from_utf8(bytes.get(from..from + len)?)
            .ok()?
            .trim()
            .parse::<i64>()
            .ok()
    };
    let (y, mo, d) = (num(0, 4)?, num(5, 2)?, num(8, 2)?);
    let (h, mi, sec) = (num(11, 2)?, num(14, 2)?, num(17, 2)?);
    if !(1..=12).contains(&mo) || !(1..=31).contains(&d) {
        return None;
    }
    if h > 23 || mi > 59 || sec > 60 {
        return None;
    }
    // A camera whose clock was never set writes 1970 or 0000; the epoch
    // itself is a plausible real timestamp, but year zero is not.
    if y < 1900 {
        return None;
    }
    Some(days_from_civil(y, mo as u32, d as u32) * 86_400 + h * 3600 + mi * 60 + sec)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::value::PropertyValue;

    /// Build a little-endian TIFF header with one IFD of `entries`,
    /// where each entry is `(tag, type, count, value_bytes)` and the
    /// value is inline.
    fn tiff(entries: &[(u16, u16, u32, [u8; 4])]) -> Vec<u8> {
        let mut buf = Vec::new();
        buf.extend_from_slice(b"II");
        buf.extend_from_slice(&42u16.to_le_bytes());
        buf.extend_from_slice(&8u32.to_le_bytes());
        buf.extend_from_slice(&(entries.len() as u16).to_le_bytes());
        for (tag, typ, count, val) in entries {
            buf.extend_from_slice(&tag.to_le_bytes());
            buf.extend_from_slice(&typ.to_le_bytes());
            buf.extend_from_slice(&count.to_le_bytes());
            buf.extend_from_slice(val);
        }
        buf.extend_from_slice(&0u32.to_le_bytes()); // next IFD = none
        buf
    }

    /// An entry's value: inline in the entry, or bytes laid out after the IFDs.
    enum Val {
        Inline([u8; 4]),
        Data(Vec<u8>),
    }

    type Ent = (u16, u16, u32, Val);

    /// A little-endian TIFF: IFD0's `ifd0`, then each `(pointer tag,
    /// entries)` as a sub-IFD that IFD0 points at (the Exif IFD, the GPS
    /// IFD), with every value too big for its entry laid out after the IFDs.
    fn tiff_with(ifd0: Vec<Ent>, subs: Vec<(u16, Vec<Ent>)>) -> Vec<u8> {
        let ifd_len = |n: usize| 2 + 12 * n + 4;
        let pointers: Vec<u16> = subs.iter().map(|(tag, _)| *tag).collect();
        let mut offsets = vec![8usize];
        let mut at = 8 + ifd_len(ifd0.len() + pointers.len());
        let mut ifds = vec![ifd0];
        for (_, entries) in subs {
            offsets.push(at);
            at += ifd_len(entries.len());
            ifds.push(entries);
        }
        let mut data_at = at;
        let mut data = Vec::new();
        let mut buf = b"II".to_vec();
        buf.extend_from_slice(&42u16.to_le_bytes());
        buf.extend_from_slice(&8u32.to_le_bytes());
        for (i, entries) in ifds.iter().enumerate() {
            let extra = if i == 0 { pointers.len() } else { 0 };
            buf.extend_from_slice(&((entries.len() + extra) as u16).to_le_bytes());
            for (tag, typ, count, val) in entries {
                buf.extend_from_slice(&tag.to_le_bytes());
                buf.extend_from_slice(&typ.to_le_bytes());
                buf.extend_from_slice(&count.to_le_bytes());
                match val {
                    Val::Inline(v) => buf.extend_from_slice(v),
                    Val::Data(bytes) => {
                        buf.extend_from_slice(&(data_at as u32).to_le_bytes());
                        data_at += bytes.len();
                        data.extend_from_slice(bytes);
                    }
                }
            }
            if i == 0 {
                for (k, tag) in pointers.iter().enumerate() {
                    buf.extend_from_slice(&tag.to_le_bytes());
                    buf.extend_from_slice(&4u16.to_le_bytes());
                    buf.extend_from_slice(&1u32.to_le_bytes());
                    buf.extend_from_slice(&(offsets[k + 1] as u32).to_le_bytes());
                }
            }
            buf.extend_from_slice(&0u32.to_le_bytes()); // next IFD = none
        }
        buf.extend_from_slice(&data);
        buf
    }

    /// RATIONAL values, as a TIFF writes them: numerator, denominator.
    fn rationals(values: &[(u32, u32)]) -> Val {
        let mut bytes = Vec::new();
        for (num, den) in values {
            bytes.extend_from_slice(&num.to_le_bytes());
            bytes.extend_from_slice(&den.to_le_bytes());
        }
        Val::Data(bytes)
    }

    /// IFD0 is the picture; a later directory (a thumbnail, a second page)
    /// takes nothing from what it said (Build 4 closeout's code review: a
    /// TIFF with a 160 × 120 thumbnail answered `width:160`, and its turn
    /// was the thumbnail's).
    #[test]
    fn a_later_directory_never_overrides_the_first() {
        let ifd1_at: u32 = 8 + 2 + 3 * 12 + 4;
        let ifd = |buf: &mut Vec<u8>, w: u32, h: u32, turn: u16, next: u32| {
            buf.extend_from_slice(&3u16.to_le_bytes());
            let turn = turn.to_le_bytes();
            for (tag, typ, val) in [
                (TAG_IMAGE_WIDTH, 4u16, w.to_le_bytes()),
                (TAG_IMAGE_LENGTH, 4, h.to_le_bytes()),
                (TAG_ORIENTATION, 3, [turn[0], turn[1], 0, 0]),
            ] {
                buf.extend_from_slice(&tag.to_le_bytes());
                buf.extend_from_slice(&typ.to_le_bytes());
                buf.extend_from_slice(&1u32.to_le_bytes());
                buf.extend_from_slice(&val);
            }
            buf.extend_from_slice(&next.to_le_bytes());
        };
        let mut buf = b"II".to_vec();
        buf.extend_from_slice(&42u16.to_le_bytes());
        buf.extend_from_slice(&8u32.to_le_bytes());
        ifd(&mut buf, 4000, 3000, 6, ifd1_at);
        ifd(&mut buf, 160, 120, 1, 0);

        let mut props = PropertyMap::new();
        let info = parse_tiff(&buf, &mut props, true).unwrap();
        assert_eq!(
            props.get(PropertyId::Width),
            Some(&PropertyValue::Int(4000))
        );
        assert_eq!(
            props.get(PropertyId::Height),
            Some(&PropertyValue::Int(3000))
        );
        assert!(info.rotated, "the picture's own turn");
    }

    /// A GPS pointer written as type IFD (13) is still the GPS directory;
    /// one that cannot be read says nothing either way (Build 4 closeout's
    /// code review: both answered `has-gps:no`).
    #[test]
    fn a_gps_pointer_of_type_ifd_is_followed_and_an_unreadable_one_is_unknown() {
        let with_type = |typ: u16| {
            let gps = vec![
                (0x0000, 1, 4, Val::Inline([2, 3, 0, 0])), // GPSVersionID
                (0x0001, 2, 2, Val::Inline(*b"N\0\0\0")),  // GPSLatitudeRef
            ];
            let mut buf = tiff_with(vec![], vec![(TAG_GPS_IFD, gps)]);
            // The pointer is IFD0's only entry; its type is bytes 12..14.
            buf[12..14].copy_from_slice(&typ.to_le_bytes());
            let mut props = PropertyMap::new();
            parse_tiff(&buf, &mut props, true).unwrap();
            props.get(PropertyId::HasGps).cloned()
        };
        assert_eq!(with_type(4), Some(PropertyValue::Bool(true)), "LONG");
        assert_eq!(with_type(13), Some(PropertyValue::Bool(true)), "IFD");
        assert_eq!(with_type(2), None, "ASCII, which no pointer is");
    }

    /// ⛔ A privacy promise (the changelog's SRC-N03, and this module's
    /// head): a photo that knows where it was taken answers `has-gps`, and
    /// the latitude and longitude it carries are kept nowhere. Found
    /// 2026-11-16 with no test of its own.
    #[test]
    fn a_gps_fix_is_a_flag_and_its_coordinates_are_never_kept() {
        // 51° 30' 26.50" N, 0° 7' 39.00" W.
        let gps = vec![
            (0x0000, 1, 4, Val::Inline([2, 3, 0, 0])), // GPSVersionID
            (0x0001, 2, 2, Val::Inline(*b"N\0\0\0")),  // GPSLatitudeRef
            (0x0002, 5, 3, rationals(&[(51, 1), (30, 1), (2650, 100)])),
            (0x0003, 2, 2, Val::Inline(*b"W\0\0\0")), // GPSLongitudeRef
            (0x0004, 5, 3, rationals(&[(0, 1), (7, 1), (3900, 100)])),
        ];
        let buf = tiff_with(vec![], vec![(TAG_GPS_IFD, gps)]);
        let mut props = PropertyMap::new();
        parse_tiff(&buf, &mut props, true).unwrap();

        assert_eq!(
            props.get(PropertyId::HasGps),
            Some(&PropertyValue::Bool(true))
        );
        // Nothing else is kept from the GPS directory: the flag alone.
        assert_eq!(props.len(), 1, "{:?}", props.iter().collect::<Vec<_>>());
        // And no property could hold a coordinate: the registry has none.
        const PLACE: &[&str] = &[
            "gps",
            "geo",
            "lat",
            "latitude",
            "lon",
            "lng",
            "longitude",
            "altitude",
            "location",
            "coordinates",
        ];
        for spec in crate::registry::PROPERTIES {
            assert!(
                spec.key == "has-gps" || !spec.key.split('-').any(|word| PLACE.contains(&word)),
                "a property named {} could carry a location",
                spec.key
            );
        }
    }

    /// A camera with its location off still writes a GPS directory: the
    /// version tag alone. That is no fix.
    #[test]
    fn a_gps_directory_with_only_its_version_is_no_fix() {
        let gps = vec![(0x0000, 1, 4, Val::Inline([2, 3, 0, 0]))];
        let buf = tiff_with(vec![], vec![(TAG_GPS_IFD, gps)]);
        let mut props = PropertyMap::new();
        parse_tiff(&buf, &mut props, true).unwrap();
        assert_eq!(
            props.get(PropertyId::HasGps),
            Some(&PropertyValue::Bool(false))
        );
    }

    /// A second directory (a thumbnail, a second page) beyond the bytes
    /// read takes nothing from the first. Found 2026-11-16: it made the
    /// parse fail, so a turned TIFF kept its first directory's
    /// dimensions and lost the turn, and its Exif and GPS directories
    /// went unread.
    #[test]
    fn a_second_directory_out_of_reach_keeps_what_the_first_said() {
        let mut buf = tiff(&[(TAG_ORIENTATION, 3, 1, [6, 0, 0, 0])]);
        let next = buf.len() - 4;
        buf[next..].copy_from_slice(&1_000_000u32.to_le_bytes());
        let mut props = PropertyMap::new();
        let info = parse_tiff(&buf, &mut props, true).expect("IFD0 was whole");
        assert!(info.rotated);
        assert_eq!(
            props.get(PropertyId::HasGps),
            Some(&PropertyValue::Bool(false))
        );
    }

    /// A GPS directory cut short (a copy still arriving) says nothing
    /// either way. Found 2026-11-16: it answered `has-gps:no`.
    #[test]
    fn a_gps_directory_cut_short_says_nothing() {
        let gps = vec![
            (0x0000, 1, 4, Val::Inline([2, 3, 0, 0])),
            (0x0001, 2, 2, Val::Inline(*b"N\0\0\0")),
        ];
        let buf = tiff_with(vec![], vec![(TAG_GPS_IFD, gps)]);
        // IFD0 whole, the GPS directory's second entry cut in half.
        let cut = &buf[..buf.len() - 4 - 6];
        let mut props = PropertyMap::new();
        parse_tiff(cut, &mut props, true).unwrap();
        assert_eq!(props.get(PropertyId::HasGps), None);
    }

    /// SRC-N03's capture data, from the Exif directory: aperture, ISO, focal
    /// length, whether the flash fired, and when it was taken.
    #[test]
    fn the_exif_directory_gives_aperture_iso_focal_length_flash_and_the_date() {
        let exif = vec![
            (TAG_FNUMBER, 5, 1, rationals(&[(28, 10)])),
            (TAG_ISO, 3, 1, Val::Inline([0x90, 0x01, 0, 0])), // 400
            (
                TAG_DATE_TIME_ORIGINAL,
                2,
                20,
                Val::Data(b"2024:03:04 17:22:31\0".to_vec()),
            ),
            (TAG_FLASH, 3, 1, Val::Inline([0x19, 0, 0, 0])), // fired, auto mode
            (TAG_FOCAL_LENGTH, 5, 1, rationals(&[(50, 1)])),
        ];
        let buf = tiff_with(
            vec![(TAG_MODEL, 2, 3, Val::Inline(*b"R5\0\0"))],
            vec![(TAG_EXIF_IFD, exif)],
        );
        let mut props = PropertyMap::new();
        parse_tiff(&buf, &mut props, false).unwrap();
        assert_eq!(
            props.get(PropertyId::CameraModel),
            Some(&PropertyValue::Text("R5".into()))
        );
        assert_eq!(
            props.get(PropertyId::Aperture),
            Some(&PropertyValue::Float(2.8))
        );
        assert_eq!(props.get(PropertyId::Iso), Some(&PropertyValue::Int(400)));
        assert_eq!(
            props.get(PropertyId::FocalLength),
            Some(&PropertyValue::Float(50.0))
        );
        assert_eq!(
            props.get(PropertyId::Flash),
            Some(&PropertyValue::Bool(true))
        );
        assert_eq!(
            props.get(PropertyId::DateTaken),
            Some(&PropertyValue::from(
                parse_exif_datetime("2024:03:04 17:22:31").unwrap()
            ))
        );
    }

    /// The APEX aperture is the fallback only: it never overwrites FNumber.
    #[test]
    fn the_apex_aperture_answers_only_when_fnumber_is_absent() {
        // Av = 3 → f/2.83.
        let alone = vec![(TAG_APERTURE_VALUE, 5, 1, rationals(&[(3, 1)]))];
        let mut props = PropertyMap::new();
        parse_tiff(
            &tiff_with(vec![], vec![(TAG_EXIF_IFD, alone)]),
            &mut props,
            false,
        )
        .unwrap();
        match props.get(PropertyId::Aperture) {
            Some(PropertyValue::Float(f)) => assert!((f - 2f64.sqrt().powi(3)).abs() < 1e-9, "{f}"),
            other => panic!("{other:?}"),
        }
        let both = vec![
            (TAG_FNUMBER, 5, 1, rationals(&[(4, 1)])),
            (TAG_APERTURE_VALUE, 5, 1, rationals(&[(3, 1)])),
        ];
        let mut props = PropertyMap::new();
        parse_tiff(
            &tiff_with(vec![], vec![(TAG_EXIF_IFD, both)]),
            &mut props,
            false,
        )
        .unwrap();
        assert_eq!(
            props.get(PropertyId::Aperture),
            Some(&PropertyValue::Float(4.0))
        );
    }

    #[test]
    fn reads_make_and_orientation_from_ifd0() {
        // ASCII "Cn\0" fits inline in the 4-byte value field.
        let buf = tiff(&[
            (TAG_MAKE, 2, 3, *b"Cn\0\0"),
            (TAG_ORIENTATION, 3, 1, [6, 0, 0, 0]),
        ]);
        let mut props = PropertyMap::new();
        let info = parse_tiff(&buf, &mut props, false).unwrap();
        assert_eq!(
            props.get(PropertyId::CameraMake),
            Some(&PropertyValue::Text("Cn".into()))
        );
        // Orientation 6 is a quarter-turn: reported to the caller, not
        // stored, because `orientation:` means landscape/portrait.
        assert!(info.rotated);
        assert!(!props.contains(PropertyId::Orientation));
    }

    #[test]
    fn image_tags_are_gated() {
        let buf = tiff(&[(TAG_IMAGE_WIDTH, 4, 1, 1920u32.to_le_bytes())]);
        let mut off = PropertyMap::new();
        parse_tiff(&buf, &mut off, false).unwrap();
        assert!(!off.contains(PropertyId::Width));
        let mut on = PropertyMap::new();
        parse_tiff(&buf, &mut on, true).unwrap();
        assert_eq!(on.get(PropertyId::Width), Some(&PropertyValue::Int(1920)));
    }

    #[test]
    fn a_wrong_byte_order_mark_is_declined() {
        assert!(
            parse_tiff(
                b"XX\x2a\x00\x08\x00\x00\x00",
                &mut PropertyMap::new(),
                false
            )
            .is_none()
        );
    }

    #[test]
    fn a_truncated_ifd_does_not_panic() {
        let mut buf = tiff(&[(TAG_MAKE, 2, 3, *b"Cn\0\0")]);
        buf.truncate(12);
        let mut props = PropertyMap::new();
        // `None` or `Some` are both acceptable; not panicking is the test.
        let _ = parse_tiff(&buf, &mut props, false);
    }

    #[test]
    fn an_entry_count_beyond_the_cap_is_refused() {
        let mut buf = Vec::new();
        buf.extend_from_slice(b"II");
        buf.extend_from_slice(&42u16.to_le_bytes());
        buf.extend_from_slice(&8u32.to_le_bytes());
        buf.extend_from_slice(&60_000u16.to_le_bytes());
        let mut props = PropertyMap::new();
        assert!(parse_tiff(&buf, &mut props, false).is_none());
    }

    #[test]
    fn exif_datetime_parses_to_utc_seconds() {
        // 2024-03-04 00:00:00Z = 19786 days since the epoch.
        assert_eq!(
            parse_exif_datetime("2024:03:04 00:00:00"),
            Some(19_786 * 86_400)
        );
        assert_eq!(
            parse_exif_datetime("2024:03:04 17:22:31"),
            Some(19_786 * 86_400 + 17 * 3600 + 22 * 60 + 31)
        );
    }

    #[test]
    fn exif_datetime_rejects_the_unset_clock_and_the_malformed() {
        assert_eq!(parse_exif_datetime("0000:00:00 00:00:00"), None);
        assert_eq!(parse_exif_datetime("2024:13:04 00:00:00"), None);
        assert_eq!(parse_exif_datetime("2024:03:04 25:00:00"), None);
        assert_eq!(parse_exif_datetime("nope"), None);
        assert_eq!(parse_exif_datetime(""), None);
    }

    #[test]
    fn a_self_referential_ifd_chain_terminates() {
        // next-IFD points back at IFD0. Without the `seen` guard this
        // walks MAX_IFDS times; with it, twice.
        let mut buf = Vec::new();
        buf.extend_from_slice(b"II");
        buf.extend_from_slice(&42u16.to_le_bytes());
        buf.extend_from_slice(&8u32.to_le_bytes());
        buf.extend_from_slice(&1u16.to_le_bytes());
        buf.extend_from_slice(&TAG_MAKE.to_le_bytes());
        buf.extend_from_slice(&2u16.to_le_bytes());
        buf.extend_from_slice(&3u32.to_le_bytes());
        buf.extend_from_slice(b"Cn\0\0");
        buf.extend_from_slice(&8u32.to_le_bytes()); // next = IFD0
        let mut props = PropertyMap::new();
        parse_tiff(&buf, &mut props, false).unwrap();
        assert!(props.contains(PropertyId::CameraMake));
    }
}
