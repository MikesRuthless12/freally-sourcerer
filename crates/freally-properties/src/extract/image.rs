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

use super::util::{Bytes, read_head};
use super::{ExtractOpts, Format, exif};

/// How much of the file the header parsers may read. Generous enough
/// for a JPEG whose EXIF block carries a full-size thumbnail, and small
/// enough that it is one read of one page-aligned buffer.
const HEAD_BYTES: usize = 128 * 1024;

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
        Format::Tiff => {
            rotated = exif::parse_tiff(&head, &mut props, true)
                .map(|i| i.rotated)
                .unwrap_or(false)
        }
        Format::Heif => heif(&b, &mut props, opts),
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

// -------------------------------------------------------- AVIF / HEIC

fn heif(b: &Bytes<'_>, props: &mut PropertyMap, opts: &ExtractOpts) {
    if b.slice(4, 4) != Some(b"ftyp") {
        return;
    }
    let Some(brand) = b.slice(8, 4) else {
        return;
    };
    props.insert(PropertyId::ColorSpace, "yuv");
    props.insert(PropertyId::Progressive, false);
    // `avis` is the image-sequence brand — the animated one.
    props.insert(PropertyId::Animated, brand == b"avis");

    // `ispe` (image spatial extents) lives several boxes deep, inside
    // meta > iprp > ipco. Walking that chain properly costs four levels
    // of box parsing to reach a box that occurs once; searching the
    // header for its four-byte name costs one pass and is exact enough,
    // because `ispe` is a full box whose next eight bytes are the size.
    if let Some(at) = b.find(b"ispe", 0) {
        if let (Some(w), Some(h)) = (b.be_u32(at + 8), b.be_u32(at + 12)) {
            props.insert(PropertyId::Width, w as i64);
            props.insert(PropertyId::Height, h as i64);
        }
    }
    // `pixi` carries one byte per channel, each a bit depth.
    if let Some(at) = b.find(b"pixi", 0) {
        let channels = b.u8(at + 8).unwrap_or(0) as usize;
        let total: i64 = (0..channels.min(4))
            .filter_map(|i| b.u8(at + 9 + i).map(i64::from))
            .sum();
        if total > 0 {
            props.insert(PropertyId::BitDepth, total);
        }
    }
    // A `colr` box holds an ICC profile only when its kind says so:
    // `prof` or `rICC`. The `nclx` kind every encoder writes is four
    // colour numbers, not a profile.
    let mut from = 0;
    let mut icc = false;
    while let Some(at) = b.find(b"colr", from) {
        icc |= matches!(b.slice(at + 4, 4), Some(b"prof" | b"rICC"));
        from = at + 4;
    }
    // An alpha plane is an auxiliary image tagged with this URN.
    let alpha = b
        .find(b"urn:mpeg:mpegB:cicp:systems:auxiliary:alpha", 0)
        .is_some();
    // Both live among the item properties in `meta`. Found, they are
    // answers; not found, they are answers only if all of `meta` was
    // read, not cut off by the end of the file or of the head.
    let meta_whole = b
        .find(b"meta", 0)
        .and_then(|at| at.checked_sub(4))
        .and_then(|start| Some(start + b.be_u32(start)? as usize))
        .is_some_and(|end| end <= b.len());
    if icc || meta_whole {
        props.insert(PropertyId::IccProfile, icc);
    }
    if alpha || meta_whole {
        props.insert(PropertyId::HasAlpha, alpha);
    }
    let _ = opts;
}

#[cfg(test)]
mod tests {
    use super::*;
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
        v.extend_from_slice(&20u32.to_be_bytes());
        v.extend_from_slice(b"ispe");
        v.extend_from_slice(&0u32.to_be_bytes()); // version + flags
        v.extend_from_slice(&2000u32.to_be_bytes());
        v.extend_from_slice(&3000u32.to_be_bytes());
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
}
