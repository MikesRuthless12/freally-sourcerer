//! SRC-N02 (dimensions) and SRC-N04 (format internals).
//!
//! Seven containers, one rule: **read the header, never the pixels**.
//! Every format below states its size within the first few hundred
//! bytes, so a 40 MB PNG and a 4 KB one cost the same to answer
//! `width:>1920` about. That is the whole reason this is a property
//! lens and not an image decoder.
//!
//! The derived properties — `dimensions`, `aspect-ratio`,
//! `orientation`, `megapixels` — are computed once in
//! [`derive_dimensions`] from whatever width and height the container
//! produced, so a new format gets all four by storing two numbers.

use std::path::Path;

use crate::error::PropertyError;
use crate::map::PropertyMap;
use crate::registry::PropertyId;
use crate::value::PropertyValue;

use super::util::{Bytes, read_at, read_head};
use super::{ExtractOpts, Format, exif};

/// How much of the file the header parsers may read. Generous enough
/// for a JPEG whose EXIF block carries a full-size thumbnail, and small
/// enough that it is one read of one page-aligned buffer.
const HEAD_BYTES: usize = 128 * 1024;

/// A TIFF directory past the head is read with this much around it: the
/// strings and arrays its tags point at sit beside it, before or after.
const TIFF_FAR_BEFORE: usize = 64 * 1024;
const TIFF_FAR_AFTER: usize = 192 * 1024;

/// The largest EXIF item read from a HEIF file. A camera's EXIF is tens
/// of kilobytes; a thumbnail inside it can make it a few hundred.
const HEIF_EXIF_CAP: usize = 1024 * 1024;

/// Chunk walks stop here. A corrupt length field can make every chunk
/// zero bytes long; a bounded walk is the difference between "gives up"
/// and "spins".
const MAX_CHUNKS: usize = 4_096;

pub(crate) fn extract(
    path: &Path,
    format: Format,
    opts: &ExtractOpts,
) -> Result<PropertyMap, PropertyError> {
    let head = read_head(path, HEAD_BYTES)?;
    let b = Bytes::new(&head);
    let mut props = PropertyMap::new();
    let mut rotated = false;

    match format {
        Format::Png => png(&b, &mut props, opts),
        Format::Jpeg => rotated = jpeg(&b, &mut props, opts),
        Format::Gif => gif(&b, &mut props, opts),
        Format::Webp => webp(&b, &mut props, opts),
        Format::Bmp => bmp(&b, &mut props),
        Format::Tiff => rotated = tiff(path, &head, &mut props),
        Format::Heif => rotated = heif(path, &b, &mut props),
        _ => {
            return Err(PropertyError::malformed(
                "image",
                path,
                "format does not route here",
            ));
        }
    }

    if props.is_empty() {
        return Err(PropertyError::malformed(
            "image",
            path,
            "no header fields recognised",
        ));
    }
    derive_dimensions(&mut props, rotated);
    Ok(props)
}

/// Turn a stored width and height into the four things people actually
/// search on. Called once per file, after the container parser.
///
/// `rotated` comes from EXIF: a phone writes the sensor's landscape
/// buffer plus a quarter-turn flag, and `orientation:portrait` has to
/// agree with what the photo looks like.
pub(crate) fn derive_dimensions(props: &mut PropertyMap, rotated: bool) {
    let (Some(w), Some(h)) = (
        props.get(PropertyId::Width).and_then(PropertyValue::as_i64),
        props
            .get(PropertyId::Height)
            .and_then(PropertyValue::as_i64),
    ) else {
        return;
    };
    if w <= 0 || h <= 0 {
        return;
    }
    let (w, h) = if rotated { (h, w) } else { (w, h) };
    props.insert(PropertyId::Width, w);
    props.insert(PropertyId::Height, h);
    props.insert(PropertyId::Dimensions, format!("{w}x{h}"));
    props.insert(PropertyId::AspectRatio, w as f64 / h as f64);
    props.insert(
        PropertyId::Orientation,
        match w.cmp(&h) {
            std::cmp::Ordering::Greater => "landscape",
            std::cmp::Ordering::Less => "portrait",
            std::cmp::Ordering::Equal => "square",
        },
    );
    // `w as f64 * h as f64`, not `(w * h) as f64`. Both sides come
    // straight out of 32-bit header fields, and 0xFFFFFFFF squared is
    // 1.8e19 â past `i64::MAX`. One corrupt IHDR would panic a debug
    // build and hand a release build a negative megapixel count, which
    // is the "no file makes a property query fail" invariant broken by
    // an integer literal.
    props.insert(PropertyId::Megapixels, w as f64 * h as f64 / 1_000_000.0);
}

// ---------------------------------------------------------------- PNG

fn png(b: &Bytes<'_>, props: &mut PropertyMap, opts: &ExtractOpts) {
    if !b.starts_with(b"\x89PNG\r\n\x1a\n") {
        return;
    }
    // IHDR is required to be the first chunk, at a fixed offset.
    if b.slice(12, 4) != Some(b"IHDR") {
        return;
    }
    // All thirteen bytes or nothing: a file cut inside IHDR would
    // otherwise read its missing colour type as zero, grayscale.
    let Some(ihdr) = b.slice(16, 13) else {
        return;
    };
    let ihdr = Bytes::new(ihdr);
    let (Some(w), Some(h)) = (ihdr.be_u32(0), ihdr.be_u32(4)) else {
        return;
    };
    props.insert(PropertyId::Width, w as i64);
    props.insert(PropertyId::Height, h as i64);

    let depth = ihdr.u8(8).unwrap_or(0);
    let color_type = ihdr.u8(9).unwrap_or(0);
    let interlace = ihdr.u8(12).unwrap_or(0);
    let (channels, space) = match color_type {
        0 => (1, "grayscale"),
        2 => (3, "rgb"),
        3 => (1, "palette"),
        4 => (2, "grayscale-alpha"),
        6 => (4, "rgba"),
        _ => (1, "unknown"),
    };
    if depth > 0 {
        props.insert(PropertyId::BitDepth, i64::from(depth) * channels);
    }
    props.insert(PropertyId::ColorSpace, space);
    if matches!(color_type, 4 | 6) {
        props.insert(PropertyId::HasAlpha, true);
    }
    props.insert(PropertyId::Progressive, interlace == 1);

    // Ancillary chunks. `acTL` is APNG (animation), `iCCP` an embedded
    // profile, `tRNS` palette transparency — the one way a colour-type-3
    // PNG carries alpha. All of them come before the first IDAT, so
    // "not animated" and "no alpha" are answers only once it is reached.
    let mut at = 8usize;
    let mut read_to_image = false;
    for _ in 0..MAX_CHUNKS {
        if opts.expired() {
            break;
        }
        let Some(len) = b.be_u32(at) else { break };
        let Some(kind) = b.slice(at + 4, 4) else {
            break;
        };
        match kind {
            b"IDAT" | b"IEND" => {
                read_to_image = true;
                break;
            }
            b"acTL" => {
                props.insert(PropertyId::Animated, true);
                if let Some(frames) = b.be_u32(at + 8) {
                    props.insert(PropertyId::FrameCount, frames as i64);
                }
            }
            b"iCCP" => props.insert(PropertyId::IccProfile, true),
            b"tRNS" => props.insert(PropertyId::HasAlpha, true),
            _ => {}
        }
        // 4 length + 4 type + payload + 4 CRC.
        let Some(next) = at
            .checked_add(12)
            .and_then(|base| base.checked_add(len as usize))
        else {
            break;
        };
        at = next;
    }
    if read_to_image {
        set_if_absent(props, PropertyId::Animated, false);
        set_if_absent(props, PropertyId::HasAlpha, false);
    }
}

// --------------------------------------------------------------- JPEG

/// Returns whether EXIF says the image is stored rotated.
fn jpeg(b: &Bytes<'_>, props: &mut PropertyMap, opts: &ExtractOpts) -> bool {
    if !b.starts_with(&[0xFF, 0xD8]) {
        return false;
    }
    let mut rotated = false;
    let mut at = 2usize;
    for _ in 0..MAX_CHUNKS {
        if opts.expired() {
            break;
        }
        // Segments are `FF <marker> <len:2>`; fill bytes of `FF` are
        // legal between them.
        let Some(mut marker) = b.u8(at) else { break };
        if marker != 0xFF {
            break;
        }
        at += 1;
        loop {
            match b.u8(at) {
                Some(0xFF) => at += 1,
                Some(m) => {
                    marker = m;
                    at += 1;
                    break;
                }
                None => return rotated,
            }
        }
        // Standalone markers carry no length.
        if matches!(marker, 0xD8 | 0xD9 | 0x01) || (0xD0..=0xD7).contains(&marker) {
            continue;
        }
        let Some(len) = b.be_u16(at) else { break };
        let len = len as usize;
        if len < 2 {
            break;
        }
        let payload = at + 2;
        let payload_len = len - 2;

        match marker {
            // SOF0..SOF15, minus the two that are not frame headers:
            // C4 is a Huffman table and CC an arithmetic-coding one.
            0xC0..=0xCF if marker != 0xC4 && marker != 0xC8 && marker != 0xCC => {
                // Precision, height, width, components: six bytes, read
                // whole or not at all, so a cut file never guesses at
                // the components it lost.
                let Some(sof) = b.slice(payload, 6) else {
                    break;
                };
                let sof = Bytes::new(sof);
                let precision = sof.u8(0).unwrap_or(8);
                if let (Some(h), Some(w)) = (sof.be_u16(1), sof.be_u16(3)) {
                    props.insert(PropertyId::Width, i64::from(w));
                    props.insert(PropertyId::Height, i64::from(h));
                }
                let components = sof.u8(5).unwrap_or(3);
                props.insert(
                    PropertyId::BitDepth,
                    i64::from(precision) * i64::from(components),
                );
                props.insert(
                    PropertyId::ColorSpace,
                    match components {
                        1 => "grayscale",
                        4 => "cmyk",
                        _ => "ycbcr",
                    },
                );
                // JPEG has no alpha channel, in any of its flavours.
                props.insert(PropertyId::HasAlpha, false);
                props.insert(PropertyId::Progressive, marker == 0xC2);
                props.insert(PropertyId::Animated, false);
                // Everything past the frame header is entropy-coded
                // data; the metadata segments all precede it.
                break;
            }
            // APP1: EXIF (or XMP, which we skip).
            0xE1 => {
                if b.slice(payload, 6) == Some(b"Exif\0\0") {
                    if let Some(tiff) = b.slice(payload + 6, payload_len.saturating_sub(6)) {
                        rotated = exif::parse_tiff(tiff, props, false)
                            .map(|i| i.rotated)
                            .unwrap_or(false);
                    }
                }
            }
            // APP2: ICC_PROFILE.
            0xE2 if b.slice(payload, 12) == Some(b"ICC_PROFILE\0") => {
                props.insert(PropertyId::IccProfile, true);
            }
            _ => {}
        }
        at = payload + payload_len;
    }
    rotated
}

// ---------------------------------------------------------------- GIF

fn gif(b: &Bytes<'_>, props: &mut PropertyMap, opts: &ExtractOpts) {
    if !(b.starts_with(b"GIF87a") || b.starts_with(b"GIF89a")) {
        return;
    }
    // The logical screen descriptor, whole: width, height, the packed
    // byte, background and aspect.
    let Some(screen) = b.slice(6, 7) else {
        return;
    };
    let screen = Bytes::new(screen);
    let (Some(w), Some(h), Some(packed)) = (screen.le_u16(0), screen.le_u16(2), screen.u8(4))
    else {
        return;
    };
    props.insert(PropertyId::Width, i64::from(w));
    props.insert(PropertyId::Height, i64::from(h));
    // Bits 0..2 hold (palette size exponent - 1).
    props.insert(PropertyId::BitDepth, i64::from(packed & 0b111) + 1);
    props.insert(PropertyId::ColorSpace, "palette");
    props.insert(PropertyId::Progressive, false);
    props.insert(PropertyId::IccProfile, false);

    // Walk the block stream to count image descriptors, and pick up the
    // Graphic Control Extension's transparency flag on the way. A GIF
    // states neither its frame count nor its transparency up front: both
    // are answers only when the walk reaches the trailer. A GIF longer
    // than the head never is, so its count is unknown rather than the
    // few frames the head held.
    let global_table = packed & 0x80 != 0;
    let table_bytes = if global_table {
        3 * (1usize << ((packed & 0b111) + 1))
    } else {
        0
    };
    let mut at = 13 + table_bytes;
    let mut frames = 0i64;
    let mut transparent = false;
    let mut looping = false;
    let mut read_to_end = false;

    for _ in 0..MAX_CHUNKS {
        if opts.expired() {
            break;
        }
        match b.u8(at) {
            // The trailer: every block has been seen.
            Some(0x3B) => {
                read_to_end = true;
                break;
            }
            // Image descriptor.
            Some(0x2C) => {
                frames += 1;
                let local = b.u8(at + 9).unwrap_or(0);
                let local_bytes = if local & 0x80 != 0 {
                    3 * (1usize << ((local & 0b111) + 1))
                } else {
                    0
                };
                // Descriptor is 10 bytes, then the optional local table,
                // then the LZW minimum-code-size byte, then sub-blocks.
                let Some(after) = skip_sub_blocks(b, at + 10 + local_bytes + 1) else {
                    break;
                };
                at = after;
            }
            // Extension block.
            Some(0x21) => {
                let label = b.u8(at + 1).unwrap_or(0);
                if label == 0xF9 {
                    // Graphic Control Extension: block size, packed,
                    // delay, transparent index. Bit 0 of packed is the
                    // transparency flag.
                    if let Some(packed) = b.u8(at + 3) {
                        transparent |= packed & 1 == 1;
                    }
                }
                // The looping extension, which every animated GIF meant
                // to play over again carries before its first frame.
                if label == 0xFF && b.slice(at + 3, 11) == Some(b"NETSCAPE2.0") {
                    looping = true;
                }
                let Some(after) = skip_sub_blocks(b, at + 2) else {
                    break;
                };
                at = after;
            }
            // A byte that is no block, or the end of what was read.
            _ => break,
        }
    }
    if transparent || read_to_end {
        props.insert(PropertyId::HasAlpha, transparent);
    }
    if frames > 1 || looping {
        props.insert(PropertyId::Animated, true);
    } else if read_to_end {
        props.insert(PropertyId::Animated, false);
    }
    if read_to_end && frames > 0 {
        props.insert(PropertyId::FrameCount, frames);
    }
}

/// GIF sub-block lists are `<len:1> <len bytes>`, terminated by a zero
/// length. Returns the offset just past the terminator.
fn skip_sub_blocks(b: &Bytes<'_>, mut at: usize) -> Option<usize> {
    for _ in 0..MAX_CHUNKS {
        match b.u8(at)? {
            0 => return Some(at + 1),
            len => at = at.checked_add(1 + len as usize)?,
        }
    }
    None
}

// --------------------------------------------------------------- WebP

fn webp(b: &Bytes<'_>, props: &mut PropertyMap, opts: &ExtractOpts) {
    if !(b.starts_with(b"RIFF") && b.slice(8, 4) == Some(b"WEBP")) {
        return;
    }
    // Where the RIFF says the file ends: a walk that gets there has seen
    // every chunk, and only then is a count of frames an answer.
    let end = b.le_u32(4).map(|size| 8 + size as usize);
    let mut frames = 0i64;
    let mut read_image = false;
    let mut at = 12usize;

    for _ in 0..MAX_CHUNKS {
        if opts.expired() {
            break;
        }
        let Some(kind) = b.slice(at, 4) else { break };
        let Some(size) = b.le_u32(at + 4) else { break };
        let body = at + 8;
        match kind {
            b"VP8X" => {
                // Flags, three reserved bytes, then the canvas size minus
                // one in 24-bit LE: ten bytes, read whole or not at all.
                if let (Some(flags), Some(w), Some(h)) =
                    (b.u8(body), u24_le(b, body + 4), u24_le(b, body + 7))
                {
                    props.insert(PropertyId::IccProfile, flags & 0x20 != 0);
                    props.insert(PropertyId::HasAlpha, flags & 0x10 != 0);
                    props.insert(PropertyId::Animated, flags & 0x02 != 0);
                    props.insert(PropertyId::Width, i64::from(w) + 1);
                    props.insert(PropertyId::Height, i64::from(h) + 1);
                    read_image = true;
                }
            }
            b"VP8 " => {
                // Lossy: 3-byte frame tag, 3-byte start code, then
                // 14-bit width and height.
                if b.slice(body + 3, 3) == Some(&[0x9D, 0x01, 0x2A]) {
                    if let (Some(w), Some(h)) = (b.le_u16(body + 6), b.le_u16(body + 8)) {
                        set_if_absent(props, PropertyId::Width, i64::from(w & 0x3FFF));
                        set_if_absent(props, PropertyId::Height, i64::from(h & 0x3FFF));
                        set_if_absent(props, PropertyId::HasAlpha, false);
                        read_image = true;
                    }
                }
            }
            b"VP8L" => {
                // Lossless: signature byte, then 14 bits of width-1,
                // 14 of height-1, then the alpha-used bit.
                if b.u8(body) == Some(0x2F) {
                    if let Some(bits) = b.le_u32(body + 1) {
                        let w = (bits & 0x3FFF) + 1;
                        let h = ((bits >> 14) & 0x3FFF) + 1;
                        set_if_absent(props, PropertyId::Width, i64::from(w));
                        set_if_absent(props, PropertyId::Height, i64::from(h));
                        set_if_absent(props, PropertyId::HasAlpha, (bits >> 28) & 1 == 1);
                        read_image = true;
                    }
                }
            }
            b"ANMF" => frames += 1,
            b"ICCP" => props.insert(PropertyId::IccProfile, true),
            b"ALPH" => props.insert(PropertyId::HasAlpha, true),
            _ => {}
        }
        // RIFF chunks are padded to an even length.
        let Some(next) = body.checked_add(size as usize + (size as usize & 1)) else {
            break;
        };
        at = next;
    }
    if !read_image {
        return;
    }
    props.insert(PropertyId::ColorSpace, "rgb");
    props.insert(PropertyId::Progressive, false);
    if frames > 0 && end.is_some_and(|end| at >= end) {
        props.insert(PropertyId::FrameCount, frames);
        props.insert(PropertyId::Animated, frames > 1);
    }
    // A file with no VP8X header cannot animate; a VP8X one has said.
    set_if_absent(props, PropertyId::Animated, false);
}

fn u24_le(b: &Bytes<'_>, at: usize) -> Option<u32> {
    let s = b.slice(at, 3)?;
    Some(u32::from(s[0]) | (u32::from(s[1]) << 8) | (u32::from(s[2]) << 16))
}

fn set_if_absent(props: &mut PropertyMap, id: PropertyId, v: impl Into<PropertyValue>) {
    if !props.contains(id) {
        props.insert(id, v);
    }
}

// ---------------------------------------------------------------- BMP

fn bmp(b: &Bytes<'_>, props: &mut PropertyMap) {
    if !b.starts_with(b"BM") {
        return;
    }
    let Some(dib_size) = b.le_u32(14) else { return };
    let (w, h, bpp) = match dib_size {
        // BITMAPCOREHEADER — 16-bit dimensions.
        12 => (
            b.le_u16(18).map(i64::from),
            b.le_u16(20).map(i64::from),
            b.le_u16(24),
        ),
        // Every later header starts with the same 32-bit fields.
        _ => (
            b.le_u32(18).map(|v| v as i32 as i64),
            b.le_u32(22).map(|v| v as i32 as i64),
            b.le_u16(28),
        ),
    };
    let (Some(w), Some(h)) = (w, h) else { return };
    props.insert(PropertyId::Width, w);
    // A negative height means the rows are stored top-down. The picture
    // is the same size either way.
    props.insert(PropertyId::Height, h.abs());
    if let Some(bpp) = bpp {
        props.insert(PropertyId::BitDepth, i64::from(bpp));
        if let Some(alpha) = bmp_alpha(b, dib_size, bpp) {
            props.insert(PropertyId::HasAlpha, alpha);
        }
        props.insert(
            PropertyId::ColorSpace,
            if bpp <= 8 { "palette" } else { "rgb" },
        );
    }
    props.insert(PropertyId::Progressive, false);
    props.insert(PropertyId::Animated, false);
}

/// Whether a bitmap's pixels carry alpha, when its header says.
///
/// Only a 32-bit bitmap can, and only when the header gives the fourth
/// channel a mask: compression `BI_BITFIELDS` (3) with a V3 header or
/// later, or `BI_ALPHABITFIELDS` (6). With `BI_RGB` the fourth byte of
/// each pixel is unused, so a screenshot saved as a 32-bit BMP is
/// opaque. `None` when the header was cut before it could say.
fn bmp_alpha(b: &Bytes<'_>, dib_size: u32, bpp: u16) -> Option<bool> {
    if bpp != 32 {
        return Some(false);
    }
    if dib_size == 12 {
        return Some(false);
    }
    let compression = b.le_u32(30)?;
    let masked = match compression {
        3 => dib_size >= 56,
        6 => true,
        _ => false,
    };
    if !masked {
        return Some(false);
    }
    // The alpha mask follows the red, green and blue ones: inside a V3+
    // header, or straight after a 40-byte one.
    Some(b.le_u32(14 + 52)? != 0)
}

// --------------------------------------------------------------- TIFF

/// A TIFF's tags, from IFD0 wherever the header says it is. libtiff
/// writes it after the image data by default, past the head: then it is
/// read where it sits, with the bytes around it its tags point into.
/// Returns whether its orientation turns the picture a quarter.
fn tiff(path: &Path, head: &[u8], props: &mut PropertyMap) -> bool {
    if let Some(info) = exif::parse_tiff(head, props, true) {
        return info.rotated;
    }
    let b = Bytes::new(head);
    let little = match b.slice(0, 2) {
        Some(b"II") => true,
        Some(b"MM") => false,
        _ => return false,
    };
    let Some(ifd0) = b.u32_at(4, little).map(|v| v as usize) else {
        return false;
    };
    let from = ifd0.saturating_sub(TIFF_FAR_BEFORE);
    let Ok(far) = read_at(path, from as u64, TIFF_FAR_BEFORE + TIFF_FAR_AFTER) else {
        return false;
    };
    exif::parse_tiff_bytes(Bytes::windowed(head, from, &far), props, true)
        .is_some_and(|info| info.rotated)
}

// -------------------------------------------------------- AVIF / HEIC

/// One ISOBMFF box: its type, where its body starts and ends, and
/// whether every byte of it was read.
#[derive(Debug, Clone, Copy)]
struct IsoBox<'a> {
    kind: &'a [u8],
    body: usize,
    end: usize,
    whole: bool,
}

/// The boxes laid end to end in `[from, to)`, as far as the bytes go.
fn iso_boxes<'a>(b: &Bytes<'a>, from: usize, to: usize) -> Vec<IsoBox<'a>> {
    let mut out = Vec::new();
    let mut at = from;
    while out.len() < MAX_CHUNKS && at.saturating_add(8) <= to {
        let (Some(size32), Some(kind)) = (b.be_u32(at), b.slice(at + 4, 4)) else {
            break;
        };
        let (body, size) = match size32 {
            // 0 means "to the end of its parent".
            0 => (at + 8, to - at),
            // 1 means the real size is a 64-bit field after the type.
            1 => match b.be_u64(at + 8) {
                Some(n) => (at + 16, usize::try_from(n).unwrap_or(usize::MAX)),
                None => break,
            },
            n => (at + 8, n as usize),
        };
        if size < body - at {
            break;
        }
        let end = at.saturating_add(size);
        out.push(IsoBox {
            kind,
            body,
            end: end.min(to),
            whole: end <= to,
        });
        at = end;
    }
    out
}

/// An item id where a full box keeps one: 16 bits in version 0, 32 after.
fn item_id(b: &Bytes<'_>, at: usize, wide: bool) -> Option<(u32, usize)> {
    if wide {
        Some((b.be_u32(at)?, at + 4))
    } else {
        Some((u32::from(b.be_u16(at)?), at + 2))
    }
}

/// HEIF (HEIC and AVIF): an image is an item, and its size, its turn and
/// its colour are properties the `ipma` box ties to it. A phone's photo is
/// a grid of 512 × 512 tiles, each with a size of its own, so the size is
/// the primary item's (`pitm`), never the first in the file. Its EXIF is
/// an item too, found through `iinf` and read where `iloc` says.
///
/// Returns whether the primary image is shown turned a quarter (`irot`).
fn heif(path: &Path, b: &Bytes<'_>, props: &mut PropertyMap) -> bool {
    if b.slice(4, 4) != Some(b"ftyp") {
        return false;
    }
    let Some(brand) = b.slice(8, 4) else {
        return false;
    };
    props.insert(PropertyId::ColorSpace, "yuv");
    props.insert(PropertyId::Progressive, false);
    // `avis` is the image-sequence brand — the animated one.
    props.insert(PropertyId::Animated, brand == b"avis");

    let top = iso_boxes(b, 0, b.len());
    let Some(meta) = top.iter().find(|x| x.kind == b"meta").copied() else {
        return false;
    };
    // `meta` is a full box: four bytes of version and flags, then boxes.
    let children = iso_boxes(b, meta.body + 4, meta.end);
    let child = |kind: &[u8]| children.iter().find(|x| x.kind == kind).copied();
    let iprp = child(b"iprp")
        .map(|x| iso_boxes(b, x.body, x.end))
        .unwrap_or_default();
    let ipco_box = iprp.iter().find(|x| x.kind == b"ipco").copied();
    let ipco = ipco_box
        .map(|x| iso_boxes(b, x.body, x.end))
        .unwrap_or_default();
    let ipma = iprp.iter().find(|x| x.kind == b"ipma").copied();
    let primary = child(b"pitm").and_then(|x| Some(item_id(b, x.body + 4, b.u8(x.body)? != 0)?.0));

    // The primary image's properties, when they can be known: the ones
    // `ipma` ties to it; or, in a file with no `ipma` at all (read whole
    // to know it), every property there is.
    let pool: Option<Vec<IsoBox<'_>>> = match (primary, ipma) {
        (Some(id), Some(ipma)) if ipco_box.is_some_and(|x| x.whole) => associations(b, ipma, id)
            .map(|indices| {
                indices
                    .iter()
                    .filter_map(|&i| ipco.get(i.checked_sub(1)?).copied())
                    .collect()
            }),
        (_, None) if meta.whole => Some(ipco.clone()),
        _ => None,
    };
    let one = |kind: &[u8]| -> Option<IsoBox<'_>> {
        let mut of_kind = pool.as_ref()?.iter().filter(|x| x.kind == kind);
        let first = *of_kind.next()?;
        of_kind.next().is_none().then_some(first)
    };

    // `ispe` (image spatial extents) is a full box: width, then height.
    if let Some(ispe) = one(b"ispe") {
        if let (Some(w), Some(h)) = (b.be_u32(ispe.body + 4), b.be_u32(ispe.body + 8)) {
            props.insert(PropertyId::Width, w as i64);
            props.insert(PropertyId::Height, h as i64);
        }
    }
    // `irot`: anticlockwise quarter-turns, in its low two bits.
    let rotated = one(b"irot")
        .and_then(|irot| b.u8(irot.body))
        .is_some_and(|angle| angle & 1 == 1);
    // `pixi` carries one byte per channel, each a bit depth.
    if let Some(pixi) = one(b"pixi") {
        let channels = b.u8(pixi.body + 4).unwrap_or(0) as usize;
        let total: Option<i64> = (0..channels.min(4))
            .map(|i| b.u8(pixi.body + 5 + i).map(i64::from))
            .sum();
        if let Some(total @ 1..) = total {
            props.insert(PropertyId::BitDepth, total);
        }
    }
    // A `colr` box holds an ICC profile only when its kind says so:
    // `prof` or `rICC`. The `nclx` kind every encoder writes is four
    // colour numbers, not a profile.
    if let Some(pool) = &pool {
        let icc = pool
            .iter()
            .filter(|x| x.kind == b"colr")
            .any(|x| matches!(b.slice(x.body, 4), Some(b"prof" | b"rICC")));
        props.insert(PropertyId::IccProfile, icc);
    }
    // An alpha plane is an auxiliary image tagged with this URN. Found,
    // it is an answer; not found, only once all of `meta` was read.
    let alpha = b
        .find(b"urn:mpeg:mpegB:cicp:systems:auxiliary:alpha", 0)
        .is_some();
    if alpha || meta.whole {
        props.insert(PropertyId::HasAlpha, alpha);
    }

    // EXIF, for the camera, the date and the GPS flag. Its orientation is
    // not read: in HEIF the turn is `irot`'s. It fills only what the
    // container left unsaid: its pixel size and colour space are often the
    // picture the HEIC was made from, and `ispe` and the `yuv` the image
    // is coded in are this one's (as a JPEG's frame header outranks its
    // EXIF).
    if let Some(tiff) = heif_exif(path, b, &children) {
        let mut from_exif = PropertyMap::new();
        let _ = exif::parse_tiff(&tiff, &mut from_exif, false);
        for (id, value) in from_exif {
            if !props.contains(id) {
                props.insert(id, value);
            }
        }
    }
    rotated
}

/// The property indices `ipma` ties to item `id`, one-based.
fn associations(b: &Bytes<'_>, ipma: IsoBox<'_>, id: u32) -> Option<Vec<usize>> {
    let version = b.u8(ipma.body)?;
    let wide_index = b.u8(ipma.body + 3)? & 1 == 1;
    let count = b.be_u32(ipma.body + 4)?;
    let mut at = ipma.body + 8;
    for _ in 0..count.min(MAX_CHUNKS as u32) {
        let (item, next) = item_id(b, at, version >= 1)?;
        let n = b.u8(next)?;
        at = next + 1;
        let mut indices = Vec::with_capacity(usize::from(n));
        for _ in 0..n {
            // The top bit says "essential"; the rest is the index.
            if wide_index {
                indices.push(usize::from(b.be_u16(at)? & 0x7FFF));
                at += 2;
            } else {
                indices.push(usize::from(b.u8(at)? & 0x7F));
                at += 1;
            }
        }
        if item == id {
            return Some(indices);
        }
    }
    None
}

/// The TIFF inside a HEIF file's EXIF item, read whole or not at all.
fn heif_exif(path: &Path, b: &Bytes<'_>, children: &[IsoBox<'_>]) -> Option<Vec<u8>> {
    let iinf = children.iter().find(|x| x.kind == b"iinf")?;
    let wide = b.u8(iinf.body)? != 0;
    let first = iinf.body + 4 + if wide { 4 } else { 2 };
    let id = iso_boxes(b, first, iinf.end)
        .iter()
        .filter(|x| x.kind == b"infe")
        .find_map(|infe| {
            // infe version 2 or 3: the item id, its protection index, its type.
            let version = b.u8(infe.body)?;
            if !(2..=3).contains(&version) {
                return None;
            }
            let (id, at) = item_id(b, infe.body + 4, version == 3)?;
            (b.slice(at + 2, 4)? == b"Exif").then_some(id)
        })?;
    let iloc = children.iter().find(|x| x.kind == b"iloc")?;
    let (method, offset, length) = iloc_extent(b, iloc, id)?;
    let length = usize::try_from(length).ok()?;
    if length > HEIF_EXIF_CAP {
        return None;
    }
    let payload = match method {
        // In the file, where `iloc` says.
        0 => match b.slice(usize::try_from(offset).ok()?, length) {
            Some(near) => near.to_vec(),
            None => {
                let far = read_at(path, offset, length).ok()?;
                (far.len() == length).then_some(far)?
            }
        },
        // In `meta`'s own `idat`.
        1 => {
            let idat = children.iter().find(|x| x.kind == b"idat")?;
            let at = idat.body.checked_add(usize::try_from(offset).ok()?)?;
            if at.checked_add(length)? > idat.end {
                return None;
            }
            b.slice(at, length)?.to_vec()
        }
        _ => return None,
    };
    // The item starts with the offset of the TIFF header in what follows
    // (past `Exif\0\0`, as a camera writes it).
    let skip = Bytes::new(&payload).be_u32(0)? as usize;
    payload.get(4usize.checked_add(skip)?..).map(<[u8]>::to_vec)
}

/// Where item `id`'s bytes are: its construction method, its offset and
/// its length (the first extent: an EXIF item has one).
fn iloc_extent(b: &Bytes<'_>, iloc: &IsoBox<'_>, id: u32) -> Option<(u8, u64, u64)> {
    let version = b.u8(iloc.body)?;
    let sizes = b.u8(iloc.body + 4)?;
    let more = b.u8(iloc.body + 5)?;
    let (offset_size, length_size, base_size) = (sizes >> 4, sizes & 0xF, more >> 4);
    let index_size = if version == 1 || version == 2 {
        more & 0xF
    } else {
        0
    };
    let read = |at: &mut usize, size: u8| -> Option<u64> {
        let v = match size {
            0 => 0,
            4 => u64::from(b.be_u32(*at)?),
            8 => b.be_u64(*at)?,
            _ => return None,
        };
        *at += usize::from(size);
        Some(v)
    };
    let mut at = iloc.body + 6;
    let count = if version < 2 {
        read_u16(b, &mut at)?
    } else {
        let n = b.be_u32(at)?;
        at += 4;
        n
    };
    for _ in 0..count.min(MAX_CHUNKS as u32) {
        let (item, next) = item_id(b, at, version >= 2)?;
        at = next;
        let method = if version == 1 || version == 2 {
            (read_u16(b, &mut at)? & 0xF) as u8
        } else {
            0
        };
        at += 2; // data reference index: this file
        let base = read(&mut at, base_size)?;
        let extents = read_u16(b, &mut at)? as usize;
        if extents == 0 {
            if item == id {
                return None;
            }
            continue;
        }
        // Only the first extent is read; the rest are skipped by arithmetic.
        // With every size 0 they read nothing, and walking 65,535 of them for
        // each of 4,096 items took ~268 million empty steps (Gemini's review,
        // S-23).
        read(&mut at, index_size)?;
        let offset = read(&mut at, offset_size)?;
        let length = read(&mut at, length_size)?;
        let each = usize::from(index_size) + usize::from(offset_size) + usize::from(length_size);
        at = at.checked_add((extents - 1).checked_mul(each)?)?;
        if item == id {
            return Some((method, base.checked_add(offset)?, length));
        }
    }
    None
}

fn read_u16(b: &Bytes<'_>, at: &mut usize) -> Option<u32> {
    let v = b.be_u16(*at)?;
    *at += 2;
    Some(u32::from(v))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// S-23 (Gemini, 2026-12-01): with every field size 0, each of 4,096 items
    /// could claim 65,535 extents that read nothing, about 268 million empty
    /// steps from a 1 KB file. Only the first extent is read now; the rest are
    /// skipped by arithmetic.
    #[test]
    fn an_iloc_claiming_endless_empty_extents_is_read_at_once() {
        // version 1, every size 0, 4,096 items of 65,535 extents each
        let mut body = vec![1, 0, 0, 0, 0x00, 0x00];
        body.extend_from_slice(&4096u16.to_be_bytes());
        for id in 0..4096u16 {
            body.extend_from_slice(&id.wrapping_add(1).to_be_bytes()); // item id
            body.extend_from_slice(&[0, 0]); // construction method
            body.extend_from_slice(&[0, 0]); // data reference index
            body.extend_from_slice(&u16::MAX.to_be_bytes()); // extents
        }
        let b = Bytes::new(&body);
        let iloc = IsoBox {
            kind: b"iloc",
            body: 0,
            end: body.len(),
            whole: true,
        };
        let started = std::time::Instant::now();
        assert_eq!(iloc_extent(&b, &iloc, 0), None);
        assert!(
            started.elapsed() < std::time::Duration::from_millis(250),
            "{:?}",
            started.elapsed()
        );
        assert_eq!(
            iloc_extent(&b, &iloc, 4096),
            Some((0, 0, 0)),
            "a real item is still found"
        );
    }
    use crate::extract::extract as extract_path;
    use tempfile::TempDir;

    fn write(dir: &TempDir, name: &str, bytes: &[u8]) -> std::path::PathBuf {
        let p = dir.path().join(name);
        std::fs::write(&p, bytes).unwrap();
        p
    }

    fn png_bytes(w: u32, h: u32, depth: u8, color_type: u8, interlace: u8) -> Vec<u8> {
        let mut v = Vec::new();
        v.extend_from_slice(b"\x89PNG\r\n\x1a\n");
        v.extend_from_slice(&13u32.to_be_bytes());
        v.extend_from_slice(b"IHDR");
        v.extend_from_slice(&w.to_be_bytes());
        v.extend_from_slice(&h.to_be_bytes());
        v.push(depth);
        v.push(color_type);
        v.extend_from_slice(&[0, 0, interlace]);
        v.extend_from_slice(&[0, 0, 0, 0]); // CRC
        v
    }

    fn chunk(v: &mut Vec<u8>, kind: &[u8; 4], payload: &[u8]) {
        v.extend_from_slice(&(payload.len() as u32).to_be_bytes());
        v.extend_from_slice(kind);
        v.extend_from_slice(payload);
        v.extend_from_slice(&[0, 0, 0, 0]);
    }

    #[test]
    fn png_reports_dimensions_depth_and_alpha() {
        let dir = TempDir::new().unwrap();
        let mut bytes = png_bytes(1920, 1080, 8, 6, 0);
        chunk(&mut bytes, b"IDAT", &[0; 4]);
        let p = write(&dir, "shot.png", &bytes);
        let props = extract_path(&p).unwrap();
        assert_eq!(
            props.get(PropertyId::Width),
            Some(&PropertyValue::Int(1920))
        );
        assert_eq!(
            props.get(PropertyId::Height),
            Some(&PropertyValue::Int(1080))
        );
        // 8 bits over four channels.
        assert_eq!(
            props.get(PropertyId::BitDepth),
            Some(&PropertyValue::Int(32))
        );
        assert_eq!(
            props.get(PropertyId::HasAlpha),
            Some(&PropertyValue::Bool(true))
        );
        assert_eq!(
            props.get(PropertyId::Orientation),
            Some(&PropertyValue::Text("landscape".into()))
        );
        assert_eq!(
            props.get(PropertyId::Dimensions),
            Some(&PropertyValue::Text("1920x1080".into()))
        );
        assert_eq!(
            props.get(PropertyId::Megapixels),
            Some(&PropertyValue::Float(2.0736))
        );
    }

    #[test]
    fn apng_is_animated_and_counts_frames() {
        let dir = TempDir::new().unwrap();
        let mut bytes = png_bytes(64, 64, 8, 6, 1);
        let mut actl = Vec::new();
        actl.extend_from_slice(&12u32.to_be_bytes()); // num_frames
        actl.extend_from_slice(&0u32.to_be_bytes()); // num_plays
        chunk(&mut bytes, b"acTL", &actl);
        chunk(&mut bytes, b"iCCP", b"p\0\0");
        chunk(&mut bytes, b"IDAT", &[0; 4]);
        let p = write(&dir, "spin.png", &bytes);
        let props = extract_path(&p).unwrap();
        assert_eq!(
            props.get(PropertyId::Animated),
            Some(&PropertyValue::Bool(true))
        );
        assert_eq!(
            props.get(PropertyId::FrameCount),
            Some(&PropertyValue::Int(12))
        );
        assert_eq!(
            props.get(PropertyId::IccProfile),
            Some(&PropertyValue::Bool(true))
        );
        assert_eq!(
            props.get(PropertyId::Progressive),
            Some(&PropertyValue::Bool(true))
        );
        assert_eq!(
            props.get(PropertyId::Orientation),
            Some(&PropertyValue::Text("square".into()))
        );
    }

    #[test]
    fn a_palette_png_gets_alpha_from_trns_only() {
        let dir = TempDir::new().unwrap();
        let mut plain = png_bytes(10, 20, 8, 3, 0);
        chunk(&mut plain, b"IDAT", &[0; 4]);
        let p = write(&dir, "flat.png", &plain);
        assert_eq!(
            extract_path(&p).unwrap().get(PropertyId::HasAlpha),
            Some(&PropertyValue::Bool(false))
        );

        let mut transparent = png_bytes(10, 20, 8, 3, 0);
        chunk(&mut transparent, b"tRNS", &[0xFF]);
        chunk(&mut transparent, b"IDAT", &[0; 4]);
        let p = write(&dir, "cut.png", &transparent);
        let props = extract_path(&p).unwrap();
        assert_eq!(
            props.get(PropertyId::HasAlpha),
            Some(&PropertyValue::Bool(true))
        );
        assert_eq!(
            props.get(PropertyId::Orientation),
            Some(&PropertyValue::Text("portrait".into()))
        );
    }

    fn jpeg_bytes(w: u16, h: u16, sof: u8, components: u8, exif: Option<&[u8]>) -> Vec<u8> {
        let mut v = vec![0xFF, 0xD8];
        if let Some(tiff) = exif {
            let len = 2 + 6 + tiff.len();
            v.extend_from_slice(&[0xFF, 0xE1]);
            v.extend_from_slice(&(len as u16).to_be_bytes());
            v.extend_from_slice(b"Exif\0\0");
            v.extend_from_slice(tiff);
        }
        v.extend_from_slice(&[0xFF, sof]);
        v.extend_from_slice(&(8u16 + 3 * u16::from(components)).to_be_bytes());
        v.push(8); // precision
        v.extend_from_slice(&h.to_be_bytes());
        v.extend_from_slice(&w.to_be_bytes());
        v.push(components);
        v.extend(std::iter::repeat_n(0u8, 3 * components as usize));
        v
    }

    #[test]
    fn jpeg_reads_the_frame_header() {
        let dir = TempDir::new().unwrap();
        let p = write(&dir, "photo.jpg", &jpeg_bytes(4032, 3024, 0xC2, 3, None));
        let props = extract_path(&p).unwrap();
        assert_eq!(
            props.get(PropertyId::Width),
            Some(&PropertyValue::Int(4032))
        );
        assert_eq!(
            props.get(PropertyId::Height),
            Some(&PropertyValue::Int(3024))
        );
        assert_eq!(
            props.get(PropertyId::Progressive),
            Some(&PropertyValue::Bool(true))
        );
        assert_eq!(
            props.get(PropertyId::ColorSpace),
            Some(&PropertyValue::Text("ycbcr".into()))
        );
        assert_eq!(
            props.get(PropertyId::HasAlpha),
            Some(&PropertyValue::Bool(false))
        );
        assert_eq!(
            props.get(PropertyId::BitDepth),
            Some(&PropertyValue::Int(24))
        );
    }

    #[test]
    fn jpeg_exif_rotation_swaps_the_reported_dimensions() {
        // A phone photographs in portrait, stores the sensor's landscape
        // buffer, and sets orientation 6. `orientation:portrait` has to
        // find it.
        let mut tiff = Vec::new();
        tiff.extend_from_slice(b"II");
        tiff.extend_from_slice(&42u16.to_le_bytes());
        tiff.extend_from_slice(&8u32.to_le_bytes());
        tiff.extend_from_slice(&1u16.to_le_bytes());
        tiff.extend_from_slice(&0x0112u16.to_le_bytes()); // Orientation
        tiff.extend_from_slice(&3u16.to_le_bytes()); // SHORT
        tiff.extend_from_slice(&1u32.to_le_bytes());
        tiff.extend_from_slice(&[6, 0, 0, 0]);
        tiff.extend_from_slice(&0u32.to_le_bytes());

        let dir = TempDir::new().unwrap();
        let p = write(
            &dir,
            "turned.jpg",
            &jpeg_bytes(4032, 3024, 0xC0, 3, Some(&tiff)),
        );
        let props = extract_path(&p).unwrap();
        assert_eq!(
            props.get(PropertyId::Width),
            Some(&PropertyValue::Int(3024))
        );
        assert_eq!(
            props.get(PropertyId::Height),
            Some(&PropertyValue::Int(4032))
        );
        assert_eq!(
            props.get(PropertyId::Orientation),
            Some(&PropertyValue::Text("portrait".into()))
        );
    }

    #[test]
    fn gif_counts_frames_and_finds_transparency() {
        let dir = TempDir::new().unwrap();
        let mut v = Vec::new();
        v.extend_from_slice(b"GIF89a");
        v.extend_from_slice(&320u16.to_le_bytes());
        v.extend_from_slice(&240u16.to_le_bytes());
        v.push(0b1000_0001); // global table, 4-colour palette
        v.extend_from_slice(&[0, 0]);
        v.extend(std::iter::repeat_n(0u8, 3 * 4)); // global colour table
        for _ in 0..3 {
            // Graphic control extension with the transparency flag.
            v.extend_from_slice(&[0x21, 0xF9, 4, 0x01, 0, 0, 0, 0]);
            // Image descriptor, no local table, then one empty sub-block
            // list after the LZW code-size byte.
            v.extend_from_slice(&[0x2C, 0, 0, 0, 0, 1, 0, 1, 0, 0]);
            v.extend_from_slice(&[2, 0]);
        }
        v.push(0x3B);
        let p = write(&dir, "loop.gif", &v);
        let props = extract_path(&p).unwrap();
        assert_eq!(props.get(PropertyId::Width), Some(&PropertyValue::Int(320)));
        assert_eq!(
            props.get(PropertyId::FrameCount),
            Some(&PropertyValue::Int(3))
        );
        assert_eq!(
            props.get(PropertyId::Animated),
            Some(&PropertyValue::Bool(true))
        );
        assert_eq!(
            props.get(PropertyId::HasAlpha),
            Some(&PropertyValue::Bool(true))
        );
        assert_eq!(
            props.get(PropertyId::BitDepth),
            Some(&PropertyValue::Int(2))
        );
    }

    #[test]
    fn webp_extended_header_reports_canvas_and_flags() {
        let dir = TempDir::new().unwrap();
        let mut body = Vec::new();
        body.extend_from_slice(b"WEBP");
        body.extend_from_slice(b"VP8X");
        body.extend_from_slice(&10u32.to_le_bytes());
        body.push(0x20 | 0x10 | 0x02); // ICC + alpha + animation
        body.extend_from_slice(&[0, 0, 0]);
        body.extend_from_slice(&[0x3F, 0x00, 0x00]); // width-1  = 63
        body.extend_from_slice(&[0x1F, 0x00, 0x00]); // height-1 = 31
        let mut v = Vec::new();
        v.extend_from_slice(b"RIFF");
        v.extend_from_slice(&(body.len() as u32).to_le_bytes());
        v.extend_from_slice(&body);
        let p = write(&dir, "sprite.webp", &v);
        let props = extract_path(&p).unwrap();
        assert_eq!(props.get(PropertyId::Width), Some(&PropertyValue::Int(64)));
        assert_eq!(props.get(PropertyId::Height), Some(&PropertyValue::Int(32)));
        assert_eq!(
            props.get(PropertyId::HasAlpha),
            Some(&PropertyValue::Bool(true))
        );
        assert_eq!(
            props.get(PropertyId::IccProfile),
            Some(&PropertyValue::Bool(true))
        );
        assert_eq!(
            props.get(PropertyId::Animated),
            Some(&PropertyValue::Bool(true))
        );
    }

    #[test]
    fn bmp_handles_both_header_shapes_and_top_down_rows() {
        let dir = TempDir::new().unwrap();
        let mut v = vec![b'B', b'M'];
        v.extend_from_slice(&[0; 12]);
        v.extend_from_slice(&40u32.to_le_bytes());
        v.extend_from_slice(&(800i32).to_le_bytes());
        v.extend_from_slice(&(-600i32).to_le_bytes()); // top-down
        v.extend_from_slice(&1u16.to_le_bytes());
        v.extend_from_slice(&32u16.to_le_bytes());
        let p = write(&dir, "capture.bmp", &v);
        let props = extract_path(&p).unwrap();
        assert_eq!(props.get(PropertyId::Width), Some(&PropertyValue::Int(800)));
        assert_eq!(
            props.get(PropertyId::Height),
            Some(&PropertyValue::Int(600))
        );
        // The header stops before its compression field, the one that
        // says whether the fourth byte is alpha: unknown, not "yes".
        assert_eq!(props.get(PropertyId::HasAlpha), None);
    }

    #[test]
    fn avif_finds_the_spatial_extents_box() {
        let dir = TempDir::new().unwrap();
        let mut v = Vec::new();
        v.extend_from_slice(&24u32.to_be_bytes());
        v.extend_from_slice(b"ftyp");
        v.extend_from_slice(b"avif");
        v.extend_from_slice(&[0; 12]);
        // A HEIF file keeps an image's size among its item properties:
        // `meta` (a full box) › `iprp` › `ipco` › `ispe`.
        let mut ispe = 0u32.to_be_bytes().to_vec(); // version + flags
        ispe.extend_from_slice(&2000u32.to_be_bytes());
        ispe.extend_from_slice(&3000u32.to_be_bytes());
        let ipco = bx(b"ipco", &bx(b"ispe", &ispe));
        v.extend(bx(b"meta", &[&[0u8; 4][..], &bx(b"iprp", &ipco)].concat()));
        let p = write(&dir, "still.avif", &v);
        let props = extract_path(&p).unwrap();
        assert_eq!(
            props.get(PropertyId::Width),
            Some(&PropertyValue::Int(2000))
        );
        assert_eq!(
            props.get(PropertyId::Height),
            Some(&PropertyValue::Int(3000))
        );
        assert_eq!(
            props.get(PropertyId::Orientation),
            Some(&PropertyValue::Text("portrait".into()))
        );
    }

    #[test]
    fn a_zero_dimension_does_not_divide_by_zero() {
        let dir = TempDir::new().unwrap();
        let mut bytes = png_bytes(0, 0, 8, 2, 0);
        chunk(&mut bytes, b"IDAT", &[0; 4]);
        let p = write(&dir, "empty.png", &bytes);
        let props = extract_path(&p).unwrap();
        assert!(!props.contains(PropertyId::AspectRatio));
        assert!(!props.contains(PropertyId::Orientation));
    }

    #[test]
    fn a_png_chunk_claiming_a_giant_length_stops_the_walk() {
        let dir = TempDir::new().unwrap();
        let mut bytes = png_bytes(4, 4, 8, 2, 0);
        bytes.extend_from_slice(&u32::MAX.to_be_bytes());
        bytes.extend_from_slice(b"junk");
        let p = write(&dir, "hostile.png", &bytes);
        let props = extract_path(&p).unwrap();
        assert_eq!(props.get(PropertyId::Width), Some(&PropertyValue::Int(4)));
    }

    // ------------------------------------------- Build 4, TASK-008

    fn read(dir: &TempDir, name: &str, bytes: &[u8]) -> PropertyMap {
        extract_path(&write(dir, name, bytes)).unwrap()
    }

    fn text(s: &str) -> Option<PropertyValue> {
        Some(PropertyValue::Text(s.into()))
    }

    /// An APNG with a palette: `acTL` and `tRNS` before the first `IDAT`,
    /// as the format requires.
    fn apng_bytes() -> Vec<u8> {
        let mut v = png_bytes(640, 480, 8, 3, 0);
        let mut actl = 12u32.to_be_bytes().to_vec();
        actl.extend_from_slice(&0u32.to_be_bytes()); // plays forever
        chunk(&mut v, b"acTL", &actl);
        chunk(&mut v, b"tRNS", &[0]);
        chunk(&mut v, b"IDAT", &[0; 4]);
        v
    }

    /// A JPEG whose EXIF names the camera and turns the picture.
    fn camera_jpeg_bytes() -> Vec<u8> {
        let mut tiff = b"II".to_vec();
        tiff.extend_from_slice(&42u16.to_le_bytes());
        tiff.extend_from_slice(&8u32.to_le_bytes());
        tiff.extend_from_slice(&2u16.to_le_bytes());
        tiff_entry(&mut tiff, 0x010F, 2, 3, *b"Cn\0\0"); // Make
        tiff_entry(&mut tiff, 0x0112, 3, 1, [6, 0, 0, 0]); // Orientation
        tiff.extend_from_slice(&0u32.to_le_bytes());
        jpeg_bytes(4032, 3024, 0xC0, 3, Some(&tiff))
    }

    /// Three frames, each marked transparent, behind a 4-colour palette.
    fn gif_bytes() -> Vec<u8> {
        let mut v = b"GIF89a".to_vec();
        v.extend_from_slice(&320u16.to_le_bytes());
        v.extend_from_slice(&240u16.to_le_bytes());
        v.push(0b1000_0001);
        v.extend_from_slice(&[0, 0]);
        v.extend(std::iter::repeat_n(0u8, 3 * 4));
        for _ in 0..3 {
            v.extend_from_slice(&[0x21, 0xF9, 4, 0x01, 0, 0, 0, 0]);
            v.extend_from_slice(&[0x2C, 0, 0, 0, 0, 1, 0, 1, 0, 0]);
            v.extend_from_slice(&[2, 0]);
        }
        v.push(0x3B);
        v
    }

    /// A RIFF/WEBP file of `chunks`, each padded to an even length.
    fn webp_bytes(chunks: &[(&[u8; 4], &[u8])]) -> Vec<u8> {
        let mut body = b"WEBP".to_vec();
        for (kind, payload) in chunks {
            body.extend_from_slice(*kind);
            body.extend_from_slice(&(payload.len() as u32).to_le_bytes());
            body.extend_from_slice(payload);
            if payload.len() % 2 == 1 {
                body.push(0);
            }
        }
        let mut v = b"RIFF".to_vec();
        v.extend_from_slice(&(body.len() as u32).to_le_bytes());
        v.extend(body);
        v
    }

    /// An animated WebP: the extended header (ICC, alpha, animation;
    /// 64 × 32), then two frames.
    fn animated_webp_bytes() -> Vec<u8> {
        let vp8x = [0x20 | 0x10 | 0x02, 0, 0, 0, 0x3F, 0, 0, 0x1F, 0, 0];
        let anmf = [0u8; 16];
        webp_bytes(&[(b"VP8X", &vp8x), (b"ANMF", &anmf), (b"ANMF", &anmf)])
    }

    /// A Windows bitmap: `dib` header bytes, 800 × 600 top-down, `bpp`
    /// bits, `compression`, and, when given, the four channel masks.
    fn bmp_bytes(dib: u32, bpp: u16, compression: u32, masks: Option<[u32; 4]>) -> Vec<u8> {
        let mut v = vec![b'B', b'M'];
        v.extend_from_slice(&[0; 12]);
        v.extend_from_slice(&dib.to_le_bytes());
        v.extend_from_slice(&800i32.to_le_bytes());
        v.extend_from_slice(&(-600i32).to_le_bytes());
        v.extend_from_slice(&1u16.to_le_bytes());
        v.extend_from_slice(&bpp.to_le_bytes());
        v.extend_from_slice(&compression.to_le_bytes());
        v.extend_from_slice(&[0; 20]); // image size, resolution, palette counts
        if let Some(masks) = masks {
            for m in masks {
                v.extend_from_slice(&m.to_le_bytes());
            }
        }
        // The rest of a V4/V5 header: colour space, endpoints, gamma.
        v.resize(v.len().max(14 + dib as usize), 0);
        v
    }

    /// One TIFF entry.
    fn tiff_entry(v: &mut Vec<u8>, tag: u16, typ: u16, count: u32, value: [u8; 4]) {
        v.extend_from_slice(&tag.to_le_bytes());
        v.extend_from_slice(&typ.to_le_bytes());
        v.extend_from_slice(&count.to_le_bytes());
        v.extend_from_slice(&value);
    }

    /// A `.tif` as a scanner writes it: IFD0 straight after the header,
    /// 4000 × 3000 RGB with alpha, eight bits a sample, turned a
    /// quarter. The four sample depths do not fit their entry, so they
    /// sit after the IFD.
    fn tif_bytes() -> Vec<u8> {
        let entries = 6u16;
        let data_at = 8 + 2 + 12 * u32::from(entries) + 4;
        let mut v = b"II".to_vec();
        v.extend_from_slice(&42u16.to_le_bytes());
        v.extend_from_slice(&8u32.to_le_bytes());
        v.extend_from_slice(&entries.to_le_bytes());
        tiff_entry(&mut v, 0x0100, 4, 1, 4000u32.to_le_bytes()); // ImageWidth
        tiff_entry(&mut v, 0x0101, 4, 1, 3000u32.to_le_bytes()); // ImageLength
        tiff_entry(&mut v, 0x0102, 3, 4, data_at.to_le_bytes()); // BitsPerSample
        tiff_entry(&mut v, 0x0106, 3, 1, [2, 0, 0, 0]); // Photometric: RGB
        tiff_entry(&mut v, 0x0112, 3, 1, [6, 0, 0, 0]); // Orientation
        tiff_entry(&mut v, 0x0152, 3, 1, [2, 0, 0, 0]); // ExtraSamples: alpha
        v.extend_from_slice(&0u32.to_le_bytes()); // no next IFD
        for _ in 0..4 {
            v.extend_from_slice(&8u16.to_le_bytes());
        }
        v
    }

    /// An ISOBMFF box.
    fn bx(kind: &[u8; 4], payload: &[u8]) -> Vec<u8> {
        let mut v = ((payload.len() + 8) as u32).to_be_bytes().to_vec();
        v.extend_from_slice(kind);
        v.extend_from_slice(payload);
        v
    }

    /// A still HEIF image: `ftyp`, then a `meta` holding its item
    /// properties. The `colr` box is the kind every AVIF and HEIC
    /// encoder writes, `nclx` (colour primaries and matrix numbers),
    /// which is not an ICC profile.
    fn heif_bytes(brand: &[u8; 4], w: u32, h: u32) -> Vec<u8> {
        let mut ftyp = brand.to_vec();
        ftyp.extend_from_slice(&0u32.to_be_bytes());
        ftyp.extend_from_slice(b"mif1");
        ftyp.extend_from_slice(brand);
        let nclx = [&b"nclx"[..], &[0, 1, 0, 13, 0, 6, 0x80]].concat();
        let mut ispe = 0u32.to_be_bytes().to_vec(); // version + flags
        ispe.extend_from_slice(&w.to_be_bytes());
        ispe.extend_from_slice(&h.to_be_bytes());
        let ipco = [bx(b"colr", &nclx), bx(b"ispe", &ispe)].concat();
        let mut meta = 0u32.to_be_bytes().to_vec(); // version + flags
        meta.extend(bx(b"iprp", &bx(b"ipco", &ipco)));
        [bx(b"ftyp", &ftyp), bx(b"meta", &meta)].concat()
    }

    #[test]
    fn a_tif_file_reads_its_own_tags_and_turns_with_its_orientation() {
        let dir = TempDir::new().unwrap();
        let props = read(&dir, "scan.tif", &tif_bytes());
        // Stored 4000 × 3000, shown a quarter-turn round.
        assert_eq!(
            props.get(PropertyId::Width),
            Some(&PropertyValue::Int(3000))
        );
        assert_eq!(
            props.get(PropertyId::Height),
            Some(&PropertyValue::Int(4000))
        );
        assert_eq!(
            props.get(PropertyId::Orientation).cloned(),
            text("portrait")
        );
        assert_eq!(
            props.get(PropertyId::Dimensions).cloned(),
            text("3000x4000")
        );
        assert_eq!(
            props.get(PropertyId::BitDepth),
            Some(&PropertyValue::Int(32))
        );
        assert_eq!(props.get(PropertyId::ColorSpace).cloned(), text("rgb"));
        assert_eq!(
            props.get(PropertyId::HasAlpha),
            Some(&PropertyValue::Bool(true))
        );
    }

    #[test]
    fn a_heic_photo_reads_like_an_avif_one() {
        let dir = TempDir::new().unwrap();
        let props = read(&dir, "IMG_0001.heic", &heif_bytes(b"heic", 4032, 3024));
        assert_eq!(
            props.get(PropertyId::Width),
            Some(&PropertyValue::Int(4032))
        );
        assert_eq!(
            props.get(PropertyId::Height),
            Some(&PropertyValue::Int(3024))
        );
        assert_eq!(
            props.get(PropertyId::Orientation).cloned(),
            text("landscape")
        );
        assert_eq!(
            props.get(PropertyId::Animated),
            Some(&PropertyValue::Bool(false))
        );
    }

    /// A `colr` box is an ICC profile only when its kind says so: `prof`
    /// or `rICC`. Found 2026-11-16: every AVIF and HEIC answered
    /// `icc-profile:yes`, because every one carries an `nclx` box.
    #[test]
    fn an_nclx_colour_box_is_not_an_icc_profile() {
        let dir = TempDir::new().unwrap();
        let plain = heif_bytes(b"avif", 64, 64);
        let props = read(&dir, "plain.avif", &plain);
        assert_eq!(
            props.get(PropertyId::IccProfile),
            Some(&PropertyValue::Bool(false))
        );

        let mut profiled = plain.clone();
        let at = profiled.windows(4).position(|w| w == b"nclx").unwrap();
        profiled[at..at + 4].copy_from_slice(b"prof");
        let props = read(&dir, "profiled.avif", &profiled);
        assert_eq!(
            props.get(PropertyId::IccProfile),
            Some(&PropertyValue::Bool(true))
        );
    }

    #[test]
    fn webp_lossy_and_lossless_read_their_own_sizes() {
        let dir = TempDir::new().unwrap();
        // Lossy: the frame tag, the start code, then 14-bit sizes.
        let mut vp8 = vec![0x30, 0x01, 0x00, 0x9D, 0x01, 0x2A];
        vp8.extend_from_slice(&640u16.to_le_bytes());
        vp8.extend_from_slice(&480u16.to_le_bytes());
        let lossy = read(&dir, "photo.webp", &webp_bytes(&[(b"VP8 ", &vp8)]));
        assert_eq!(lossy.get(PropertyId::Width), Some(&PropertyValue::Int(640)));
        assert_eq!(
            lossy.get(PropertyId::Height),
            Some(&PropertyValue::Int(480))
        );
        assert_eq!(
            lossy.get(PropertyId::HasAlpha),
            Some(&PropertyValue::Bool(false))
        );
        assert_eq!(
            lossy.get(PropertyId::Animated),
            Some(&PropertyValue::Bool(false))
        );

        // Lossless: the signature, width-1 and height-1 in 14 bits each,
        // then the alpha bit.
        let bits: u32 = (300 - 1) | ((200 - 1) << 14) | (1 << 28);
        let vp8l = [&[0x2F][..], &bits.to_le_bytes()].concat();
        let lossless = read(&dir, "icon.webp", &webp_bytes(&[(b"VP8L", &vp8l)]));
        assert_eq!(
            lossless.get(PropertyId::Width),
            Some(&PropertyValue::Int(300))
        );
        assert_eq!(
            lossless.get(PropertyId::Height),
            Some(&PropertyValue::Int(200))
        );
        assert_eq!(
            lossless.get(PropertyId::HasAlpha),
            Some(&PropertyValue::Bool(true))
        );
        assert_eq!(
            lossless.get(PropertyId::Animated),
            Some(&PropertyValue::Bool(false))
        );
    }

    /// A 32-bit bitmap carries alpha only when its header gives the
    /// fourth channel a mask. With `BI_RGB` the fourth byte of every
    /// pixel is unused (Microsoft's own words), and a screenshot saved
    /// as a 32-bit BMP is opaque. Found 2026-11-16: every 32-bit BMP
    /// answered `has-alpha:yes`.
    #[test]
    fn a_32_bit_bmp_has_alpha_only_when_its_header_masks_it() {
        let dir = TempDir::new().unwrap();
        let alpha = |bytes: Vec<u8>| {
            read(&dir, "x.bmp", &bytes)
                .get(PropertyId::HasAlpha)
                .cloned()
        };
        let yes = Some(PropertyValue::Bool(true));
        let no = Some(PropertyValue::Bool(false));
        let argb = [0x00FF_0000, 0x0000_FF00, 0x0000_00FF, 0xFF00_0000];
        let rgb = [0x00FF_0000, 0x0000_FF00, 0x0000_00FF, 0];

        assert_eq!(
            alpha(bmp_bytes(40, 32, 0, None)),
            no,
            "BITMAPINFOHEADER, BI_RGB"
        );
        assert_eq!(
            alpha(bmp_bytes(124, 32, 0, Some(argb))),
            no,
            "V5, BI_RGB: masks unused"
        );
        assert_eq!(
            alpha(bmp_bytes(124, 32, 3, Some(argb))),
            yes,
            "V5, BI_BITFIELDS, alpha mask"
        );
        assert_eq!(
            alpha(bmp_bytes(124, 32, 3, Some(rgb))),
            no,
            "V5, BI_BITFIELDS, no alpha mask"
        );
        assert_eq!(
            alpha(bmp_bytes(40, 32, 6, Some(argb))),
            yes,
            "BI_ALPHABITFIELDS"
        );
        assert_eq!(alpha(bmp_bytes(40, 24, 0, None)), no, "24-bit");
    }

    /// A GIF bigger than the head: the frames past it are not read, so
    /// how many there are is unknown, never the few the head held.
    /// Found 2026-11-16: a twelve-frame GIF of 600 KB answered
    /// `frame-count:2`.
    #[test]
    fn a_gif_longer_than_the_head_never_undercounts_its_frames() {
        fn frames(v: &mut Vec<u8>, n: usize, blocks: usize) {
            for _ in 0..n {
                v.extend_from_slice(&[0x2C, 0, 0, 0, 0, 0x40, 1, 0xF0, 0, 0, 2]);
                // Image data, in 255-byte sub-blocks.
                for _ in 0..blocks {
                    v.push(255);
                    v.extend(std::iter::repeat_n(0u8, 255));
                }
                v.push(0);
            }
            v.push(0x3B);
        }
        let screen = |v: &mut Vec<u8>| {
            v.extend_from_slice(b"GIF89a");
            v.extend_from_slice(&320u16.to_le_bytes());
            v.extend_from_slice(&240u16.to_le_bytes());
            v.extend_from_slice(&[0, 0, 0]);
        };
        let dir = TempDir::new().unwrap();

        // Animated, looping, as nearly every animated GIF is.
        let mut looping = Vec::new();
        screen(&mut looping);
        looping.extend_from_slice(&[0x21, 0xFF, 11]);
        looping.extend_from_slice(b"NETSCAPE2.0");
        looping.extend_from_slice(&[3, 1, 0, 0, 0]);
        frames(&mut looping, 12, 200); // 50 KB each
        assert!(looping.len() > HEAD_BYTES);
        let props = read(&dir, "long.gif", &looping);
        assert_eq!(props.get(PropertyId::Width), Some(&PropertyValue::Int(320)));
        assert_eq!(
            props.get(PropertyId::Animated),
            Some(&PropertyValue::Bool(true))
        );
        assert_eq!(
            props.get(PropertyId::FrameCount),
            None,
            "the count is unknown"
        );

        // One big frame: the head cannot see whether another follows.
        let mut still = Vec::new();
        screen(&mut still);
        frames(&mut still, 1, 600); // 150 KB
        assert!(still.len() > HEAD_BYTES);
        let props = read(&dir, "big.gif", &still);
        assert_eq!(props.get(PropertyId::Width), Some(&PropertyValue::Int(320)));
        assert_eq!(props.get(PropertyId::FrameCount), None);
        assert_eq!(props.get(PropertyId::Animated), None);
        assert_eq!(props.get(PropertyId::HasAlpha), None);
    }

    /// A file cut short (a copy still arriving, a disk that filled) says
    /// only what its bytes say. Every property a cut reports is the
    /// whole file's, at every length, and no cut panics. Found
    /// 2026-11-16: a cut PNG answered `color-space:grayscale`, a cut GIF
    /// `animated:no` and `bit-depth:1`, a cut WebP `animated:no`, a cut
    /// TIFF a bit depth summed from the samples it had.
    #[test]
    fn a_file_cut_short_never_reports_what_the_whole_file_does_not() {
        let dir = TempDir::new().unwrap();
        let fixtures = [
            ("cut.png", apng_bytes()),
            ("cut.jpg", camera_jpeg_bytes()),
            ("cut.gif", gif_bytes()),
            ("cut.webp", animated_webp_bytes()),
            (
                "cut.bmp",
                bmp_bytes(124, 32, 3, Some([0xFF0000, 0xFF00, 0xFF, 0xFF00_0000])),
            ),
            ("cut.avif", heif_bytes(b"avis", 640, 360)),
            ("cut.tif", tif_bytes()),
            ("cut.heic", phone_heic_bytes(0)),
        ];
        for (name, whole) in fixtures {
            let full = read(&dir, name, &whole);
            for len in 0..whole.len() {
                let Ok(part) = extract_path(&write(&dir, name, &whole[..len])) else {
                    continue;
                };
                for (id, value) in part.iter() {
                    assert_eq!(
                        full.get(*id),
                        Some(value),
                        "{name} cut to {len} of {} bytes says {} = {value:?}",
                        whole.len(),
                        id.key()
                    );
                }
            }
        }
    }

    // ------------------------------------------- Build 4, TASK-008A

    /// A full box's payload: version, three bytes of flags, then `rest`.
    fn full(version: u8, flags: u32, rest: &[u8]) -> Vec<u8> {
        let mut v = vec![version];
        v.extend_from_slice(&flags.to_be_bytes()[1..]);
        v.extend_from_slice(rest);
        v
    }

    /// One big-endian TIFF entry, as Apple writes EXIF.
    fn tiff_entry_be(v: &mut Vec<u8>, tag: u16, typ: u16, count: u32, value: [u8; 4]) {
        v.extend_from_slice(&tag.to_be_bytes());
        v.extend_from_slice(&typ.to_be_bytes());
        v.extend_from_slice(&count.to_be_bytes());
        v.extend_from_slice(&value);
    }

    /// A phone's HEIC: a 4032 × 3024 grid of 512 × 512 tiles, shown a
    /// quarter-turn round (`irot`), its EXIF an item in the media after
    /// `meta` (the camera's model, a GPS fix), `pad` bytes of tiles before
    /// it. The tiles' size box comes before the grid's, as a phone writes
    /// them.
    fn phone_heic_bytes(pad: usize) -> Vec<u8> {
        let gps_at: u32 = 8 + 2 + 2 * 12 + 4;
        let model_at: u32 = gps_at + 2 + 2 * 12 + 4;
        let mut tiff = b"MM\0\x2A\0\0\0\x08".to_vec();
        tiff.extend_from_slice(&2u16.to_be_bytes());
        tiff_entry_be(&mut tiff, 0x0110, 2, 7, model_at.to_be_bytes()); // Model
        tiff_entry_be(&mut tiff, 0x8825, 4, 1, gps_at.to_be_bytes()); // the GPS directory
        tiff.extend_from_slice(&0u32.to_be_bytes());
        tiff.extend_from_slice(&2u16.to_be_bytes());
        tiff_entry_be(&mut tiff, 0x0000, 1, 4, [2, 3, 0, 0]); // GPSVersionID
        tiff_entry_be(&mut tiff, 0x0001, 2, 2, *b"N\0\0\0"); // GPSLatitudeRef
        tiff.extend_from_slice(&0u32.to_be_bytes());
        tiff.extend_from_slice(b"iPhone\0");
        heic_with_exif(pad, &tiff)
    }

    /// [phone_heic_bytes]'s HEIC, its EXIF item holding `tiff`.
    fn heic_with_exif(pad: usize, tiff: &[u8]) -> Vec<u8> {
        // The item: the offset of its TIFF header, `Exif\0\0`, the TIFF.
        let exif = [&6u32.to_be_bytes()[..], b"Exif\0\0", tiff].concat();
        let exif_len = exif.len() as u32;

        let infe = |id: u16, kind: &[u8; 4]| {
            bx(
                b"infe",
                &full(
                    2,
                    0,
                    &[&id.to_be_bytes()[..], &[0, 0], kind, b"\0"].concat(),
                ),
            )
        };
        let items = [infe(1, b"grid"), infe(2, b"hvc1"), infe(3, b"Exif")].concat();
        let iinf = bx(
            b"iinf",
            &full(0, 0, &[&3u16.to_be_bytes()[..], &items].concat()),
        );
        let ispe = |w: u32, h: u32| {
            bx(
                b"ispe",
                &full(0, 0, &[w.to_be_bytes(), h.to_be_bytes()].concat()),
            )
        };
        let ipco = bx(
            b"ipco",
            &[
                ispe(512, 512),
                ispe(4032, 3024),
                bx(b"irot", &[1]),
                bx(b"colr", b"nclx\0\x01\0\x0d\0\x06\x80"),
            ]
            .concat(),
        );
        // Item 1, the grid, has properties 2, 3 and 4; item 2, a tile, 1
        // and 4. Each index carries the "essential" bit.
        let ipma = bx(
            b"ipma",
            &full(
                0,
                0,
                &[
                    &2u32.to_be_bytes()[..],
                    &[0, 1, 3, 0x82, 0x03, 0x84],
                    &[0, 2, 2, 0x81, 0x84],
                ]
                .concat(),
            ),
        );
        let iloc = |at: u32| {
            let rest = [
                &[0x44u8, 0x00][..], // 4-byte offsets and lengths, no base offset
                &1u16.to_be_bytes(),
                &3u16.to_be_bytes(), // the Exif item
                &0u16.to_be_bytes(), // in this file
                &1u16.to_be_bytes(), // one extent
                &at.to_be_bytes(),
                &exif_len.to_be_bytes(),
            ]
            .concat();
            bx(b"iloc", &full(0, 0, &rest))
        };
        let meta = |at: u32| {
            let hdlr = bx(
                b"hdlr",
                &full(0, 0, &[&[0u8; 4][..], b"pict", &[0; 13]].concat()),
            );
            let pitm = bx(b"pitm", &full(0, 0, &1u16.to_be_bytes()));
            let iprp = bx(b"iprp", &[ipco.clone(), ipma.clone()].concat());
            bx(
                b"meta",
                &full(0, 0, &[hdlr, pitm, iinf.clone(), iloc(at), iprp].concat()),
            )
        };
        let ftyp = bx(b"ftyp", &[&b"heic"[..], &[0u8; 4], b"mif1heic"].concat());
        let exif_at = (ftyp.len() + meta(0).len() + 8 + pad) as u32;
        let media = [vec![0u8; pad], exif].concat();
        [ftyp, meta(exif_at), bx(b"mdat", &media)].concat()
    }

    /// A phone's HEIC (Build 4, TASK-008A; the owner: fix it now). Found
    /// 2026-11-16: its EXIF was never read (no camera, no date, no GPS
    /// flag), its size could be a tile's (the first size box in the file),
    /// and its turn was ignored. Each item's properties are now its own,
    /// by the file's associations.
    #[test]
    fn a_phone_heic_gives_its_camera_its_whole_size_and_its_turn() {
        let dir = TempDir::new().unwrap();
        for pad in [0, 200 * 1024] {
            let props = read(&dir, "IMG_0002.HEIC", &phone_heic_bytes(pad));
            // The grid is 4032 × 3024, shown a quarter-turn round.
            assert_eq!(
                props.get(PropertyId::Width),
                Some(&PropertyValue::Int(3024)),
                "pad {pad}"
            );
            assert_eq!(
                props.get(PropertyId::Height),
                Some(&PropertyValue::Int(4032))
            );
            assert_eq!(
                props.get(PropertyId::Orientation).cloned(),
                text("portrait")
            );
            // The EXIF item, in the head or past it.
            assert_eq!(
                props.get(PropertyId::CameraModel).cloned(),
                text("iPhone"),
                "pad {pad}"
            );
            assert_eq!(
                props.get(PropertyId::HasGps),
                Some(&PropertyValue::Bool(true))
            );
            assert_eq!(
                props.get(PropertyId::IccProfile),
                Some(&PropertyValue::Bool(false))
            );
        }
    }

    /// The container's own size and coding outrank an EXIF copy, which an
    /// encoder carries over from the picture it was made from (Build 4
    /// closeout's code review: a 4000 × 3000 photo made into this HEIC
    /// answered `width:4000`, and an sRGB colour space for its yuv).
    #[test]
    fn a_heic_keeps_its_own_size_over_its_exif_copy() {
        let exif_at: u32 = 8 + 2 + 12 + 4;
        let mut tiff = b"MM\0\x2A\0\0\0\x08".to_vec();
        tiff.extend_from_slice(&1u16.to_be_bytes());
        tiff_entry_be(&mut tiff, 0x8769, 4, 1, exif_at.to_be_bytes()); // the Exif directory
        tiff.extend_from_slice(&0u32.to_be_bytes());
        tiff.extend_from_slice(&3u16.to_be_bytes());
        tiff_entry_be(&mut tiff, 0xA001, 3, 1, [0, 1, 0, 0]); // ColorSpace: sRGB
        tiff_entry_be(&mut tiff, 0xA002, 4, 1, 4000u32.to_be_bytes()); // PixelXDimension
        tiff_entry_be(&mut tiff, 0xA003, 4, 1, 3000u32.to_be_bytes()); // PixelYDimension
        tiff.extend_from_slice(&0u32.to_be_bytes());

        let dir = TempDir::new().unwrap();
        let props = read(&dir, "made.heic", &heic_with_exif(0, &tiff));
        // The grid's 4032 × 3024, shown a quarter-turn round.
        assert_eq!(
            props.get(PropertyId::Width),
            Some(&PropertyValue::Int(3024))
        );
        assert_eq!(
            props.get(PropertyId::Height),
            Some(&PropertyValue::Int(4032))
        );
        assert_eq!(props.get(PropertyId::ColorSpace).cloned(), text("yuv"));
    }

    /// A TIFF as libtiff writes it: the header, the image data, then the
    /// camera's name and IFD0, all past the 128 KB head. Found 2026-11-16
    /// (Build 4, TASK-008A): such a TIFF answered nothing at all.
    #[test]
    fn a_tif_whose_directory_follows_its_image_data_is_read_where_it_is() {
        let data = 300 * 1024;
        let make_at = (8 + data) as u32;
        let ifd_at = make_at + 8;
        let mut v = b"II".to_vec();
        v.extend_from_slice(&42u16.to_le_bytes());
        v.extend_from_slice(&ifd_at.to_le_bytes());
        v.resize(8 + data, 0);
        v.extend_from_slice(b"Scanner\0");
        v.extend_from_slice(&3u16.to_le_bytes());
        tiff_entry(&mut v, 0x0100, 4, 1, 2000u32.to_le_bytes()); // ImageWidth
        tiff_entry(&mut v, 0x0101, 4, 1, 1000u32.to_le_bytes()); // ImageLength
        tiff_entry(&mut v, 0x010F, 2, 8, make_at.to_le_bytes()); // Make
        v.extend_from_slice(&0u32.to_le_bytes());
        assert!(v.len() > HEAD_BYTES);

        let dir = TempDir::new().unwrap();
        let props = read(&dir, "scan.tif", &v);
        assert_eq!(
            props.get(PropertyId::Width),
            Some(&PropertyValue::Int(2000))
        );
        assert_eq!(
            props.get(PropertyId::Height),
            Some(&PropertyValue::Int(1000))
        );
        assert_eq!(props.get(PropertyId::CameraMake).cloned(), text("Scanner"));
        assert_eq!(
            props.get(PropertyId::Orientation).cloned(),
            text("landscape")
        );
    }
}
