//! SRC-N05 — video technical properties from container headers.
//!
//! Three container families, three shapes:
//!
//! - **ISOBMFF** (MP4 / MOV / M4V) — nested boxes. `mvhd` gives the
//!   duration, each `trak` a handler type and a sample description whose
//!   four-character code is the codec.
//! - **Matroska** (MKV / WebM) — EBML. Variable-length ids and sizes,
//!   a `Duration` in timecode units, one `TrackEntry` per stream.
//! - **RIFF** (AVI) — `avih` for frame count and microseconds-per-frame,
//!   `strh`/`strf` per stream.
//!
//! Metadata only. Nothing here demuxes a packet, and the deferred
//! perceptual-hash video lens (A-07) is what would.

use std::path::Path;

use crate::error::PropertyError;
use crate::map::PropertyMap;
use crate::registry::PropertyId;
use crate::value::PropertyValue;

use super::image::derive_dimensions;
use super::util::{Bytes, read_at, read_head};
use super::{ExtractOpts, Format};

/// Container headers live at the front, except an MP4's `moov`, which a
/// camera or a phone writes after the media: [`mp4_file`] finds it by
/// its box headers and reads it where it sits.
const HEAD_BYTES: usize = 512 * 1024;

/// The largest `moov` read whole. It holds every sample table, so a long
/// film's runs to megabytes; past this its track counts go unsaid rather
/// than counted from part of it.
const MOOV_CAP: u64 = 32 * 1024 * 1024;

/// Bound on how many boxes / elements / chunks a walk will visit.
const MAX_NODES: usize = 8_192;

pub(crate) fn extract(
    path: &Path,
    format: Format,
    opts: &ExtractOpts,
) -> Result<PropertyMap, PropertyError> {
    let head = read_head(path, HEAD_BYTES)?;
    let mut props = PropertyMap::new();

    match format {
        Format::Mp4 => mp4_file(path, &head, &mut props, opts),
        Format::Matroska => matroska(&Bytes::new(&head), &mut props, opts),
        Format::Avi => avi(&Bytes::new(&head), &mut props, opts),
        _ => {
            return Err(PropertyError::malformed(
                "video",
                path,
                "format does not route here",
            ));
        }
    }

    if props.is_empty() {
        return Err(PropertyError::malformed(
            "video",
            path,
            "no container fields recognised",
        ));
    }
    finish(&mut props);
    Ok(props)
}

/// Derived fields every container shares.
fn finish(props: &mut PropertyMap) {
    derive_dimensions(props, false);
    if let (Some(w), Some(h)) = (
        props.get(PropertyId::Width).and_then(PropertyValue::as_i64),
        props
            .get(PropertyId::Height)
            .and_then(PropertyValue::as_i64),
    ) {
        props.insert(PropertyId::Resolution, format!("{w}x{h}"));
    }
}

// ------------------------------------------------------------ ISOBMFF

fn mp4_file(path: &Path, head: &[u8], props: &mut PropertyMap, opts: &ExtractOpts) {
    let b = Bytes::new(head);
    if let (Some(b"ftyp"), Some(brand)) = (b.slice(4, 4), b.slice(8, 4)) {
        props.insert_text(PropertyId::Container, String::from_utf8_lossy(brand).trim());
    }
    let file_len = std::fs::metadata(path).map_or(head.len() as u64, |m| m.len());
    let top = top_level_boxes(path, head, file_len, opts);
    let Some((at, size)) = top.moov else {
        return;
    };
    let mut state = Mp4State::default();
    // `moov` read whole: from the head when it holds it, from where it
    // sits when it does not (after the media, or longer than the head).
    let whole = if at.saturating_add(size) <= head.len() as u64 {
        walk_boxes(
            &b,
            at as usize,
            (at + size) as usize,
            0,
            &mut state,
            props,
            opts,
        );
        true
    } else {
        let want = size.min(MOOV_CAP).min(file_len.saturating_sub(at)) as usize;
        match read_at(path, at, want) {
            Ok(moov) => {
                walk_boxes(
                    &Bytes::new(&moov),
                    0,
                    moov.len(),
                    0,
                    &mut state,
                    props,
                    opts,
                );
                moov.len() as u64 == size
            }
            Err(_) => false,
        }
    };
    // A count of tracks is an answer only when every `trak` was read.
    if whole {
        props.insert(PropertyId::AudioTracks, state.audio_tracks);
        props.insert(PropertyId::SubtitleTracks, state.subtitle_tracks);
    }
    if let Some(secs) = state.duration_secs {
        props.insert(PropertyId::Duration, secs);
        // Not the true video bitrate: `mdat` holds every track. It is the
        // honest approximation a header gives; the alternative is summing
        // sample sizes.
        if top.mdat_bytes > 0 {
            props.insert(
                PropertyId::VideoBitrate,
                (top.mdat_bytes as f64 * 8.0 / secs) as i64,
            );
        }
    }
}

/// Where the file's top-level boxes are.
#[derive(Debug, Default)]
struct TopLevel {
    /// `moov`'s offset and size.
    moov: Option<(u64, u64)>,
    /// Every `mdat`'s size, added up.
    mdat_bytes: u64,
}

/// Walk the top-level boxes, each header read where it sits: a `moov`
/// after four gigabytes of `mdat` costs one 16-byte read, never the
/// gigabytes.
fn top_level_boxes(path: &Path, head: &[u8], file_len: u64, opts: &ExtractOpts) -> TopLevel {
    use std::io::{Read, Seek, SeekFrom};
    let mut top = TopLevel::default();
    let mut file: Option<std::fs::File> = None;
    let mut at = 0u64;
    for _ in 0..MAX_NODES {
        if opts.expired() || at.saturating_add(8) > file_len {
            break;
        }
        let mut far = [0u8; 16];
        let header: &[u8] = match head.get(at as usize..at as usize + 16) {
            Some(near) => near,
            None => {
                if file.is_none() {
                    file = std::fs::File::open(path).ok();
                }
                let Some(f) = file.as_mut() else { break };
                if f.seek(SeekFrom::Start(at)).is_err() {
                    break;
                }
                let mut got = 0;
                while got < far.len() {
                    match f.read(&mut far[got..]) {
                        Ok(0) | Err(_) => break,
                        Ok(n) => got += n,
                    }
                }
                &far[..got]
            }
        };
        let b = Bytes::new(header);
        let (Some(size32), Some(kind)) = (b.be_u32(0), b.slice(4, 4)) else {
            break;
        };
        let size = match size32 {
            // 0 means "to the end of the file".
            0 => file_len - at,
            // 1 means the real size is a 64-bit field after the type.
            1 => match b.be_u64(8) {
                Some(large) => large,
                None => break,
            },
            n => u64::from(n),
        };
        if size < 8 {
            break;
        }
        match kind {
            b"moov" => top.moov = Some((at, size)),
            b"mdat" => top.mdat_bytes = top.mdat_bytes.saturating_add(size),
            _ => {}
        }
        let Some(next) = at.checked_add(size) else {
            break;
        };
        at = next;
    }
    top
}

#[derive(Debug, Default)]
struct Mp4State {
    duration_secs: Option<f64>,
    audio_tracks: i64,
    subtitle_tracks: i64,
    /// Handler of the `trak` currently being walked.
    current_handler: Option<[u8; 4]>,
}

/// Boxes that contain other boxes. Everything else is a leaf we either
/// read or step over.
fn is_container_box(kind: &[u8]) -> bool {
    matches!(
        kind,
        b"moov" | b"trak" | b"mdia" | b"minf" | b"stbl" | b"udta" | b"edts" | b"mvex"
    )
}

fn walk_boxes(
    b: &Bytes<'_>,
    start: usize,
    end: usize,
    depth: usize,
    state: &mut Mp4State,
    props: &mut PropertyMap,
    opts: &ExtractOpts,
) {
    if depth > 6 {
        return;
    }
    let mut at = start;
    let mut nodes = 0usize;
    while at.checked_add(8).is_some_and(|head| head <= end) && nodes < MAX_NODES {
        nodes += 1;
        if opts.expired() {
            return;
        }
        let Some(size32) = b.be_u32(at) else { return };
        let Some(kind) = b.slice(at + 4, 4) else {
            return;
        };
        let (body, size) = match size32 {
            // 0 means "to the end of the file".
            0 => (at + 8, end - at),
            // 1 means the real size is a 64-bit field after the type.
            1 => {
                let Some(large) = b.be_u64(at + 8) else {
                    return;
                };
                // an extended box holds at least its own 16-byte header (B-9)
                if large < 16 {
                    return;
                }
                (at + 16, usize::try_from(large).unwrap_or(usize::MAX))
            }
            n => (at + 8, n as usize),
        };
        if size < 8 {
            return;
        }
        // A 64-bit size overflowed `at + size` (Gemini's review, B-9).
        let Some(box_end) = at.checked_add(size) else {
            return;
        };
        let body_end = box_end.min(end);

        match kind {
            b"mvhd" => {
                // version(1) flags(3), then creation/modification, then
                // timescale and duration — 32-bit in v0, 64-bit in v1.
                let version = b.u8(body).unwrap_or(0);
                let (scale, dur) = if version == 1 {
                    (b.be_u32(body + 20).map(u64::from), b.be_u64(body + 24))
                } else {
                    (
                        b.be_u32(body + 12).map(u64::from),
                        b.be_u32(body + 16).map(u64::from),
                    )
                };
                // A duration of zero is a fragmented file's: its length
                // is in the fragments, unknown from here.
                if let (Some(scale), Some(dur)) = (scale, dur) {
                    if scale > 0 && dur > 0 {
                        state.duration_secs = Some(dur as f64 / scale as f64);
                    }
                }
            }
            b"hdlr" => {
                if let Some(h) = b.slice(body + 8, 4) {
                    let h: [u8; 4] = h.try_into().unwrap_or([0; 4]);
                    state.current_handler = Some(h);
                    match &h {
                        b"soun" => state.audio_tracks += 1,
                        b"sbtl" | b"subt" | b"text" | b"clcp" => state.subtitle_tracks += 1,
                        _ => {}
                    }
                }
            }
            b"tkhd" => {
                // Track dimensions are 16.16 fixed point at the end of
                // the box. Only the video track has non-zero ones.
                let version = b.u8(body).unwrap_or(0);
                let off = if version == 1 { body + 88 } else { body + 76 };
                if let (Some(w), Some(h)) = (b.be_u32(off), b.be_u32(off + 4)) {
                    let (w, h) = (w >> 16, h >> 16);
                    if w > 0 && h > 0 {
                        props.insert(PropertyId::Width, i64::from(w));
                        props.insert(PropertyId::Height, i64::from(h));
                    }
                }
            }
            // entry_count at +4, then the first entry: size(4),
            // format(4). For a video track the format is the codec.
            b"stsd" if state.current_handler == Some(*b"vide") => {
                if let Some(fmt) = b.slice(body + 12, 4) {
                    props.insert_text(PropertyId::VideoCodec, String::from_utf8_lossy(fmt).trim());
                }
                // Visual sample entries carry their own dimensions,
                // which are the coded ones rather than the display
                // ones in `tkhd`.
                if let (Some(w), Some(h)) = (b.be_u16(body + 40), b.be_u16(body + 42)) {
                    if w > 0 && h > 0 {
                        props.insert(PropertyId::Width, i64::from(w));
                        props.insert(PropertyId::Height, i64::from(h));
                    }
                }
            }
            _ => {}
        }

        if is_container_box(kind) {
            walk_boxes(b, body, body_end, depth + 1, state, props, opts);
        }
        let Some(next) = at.checked_add(size) else {
            return;
        };
        if next <= at {
            return;
        }
        at = next;
    }
}

// ----------------------------------------------------------- Matroska

const EBML_HEADER: u64 = 0x1A45_DFA3;
const EBML_DOC_TYPE: u64 = 0x4282;
const EBML_SEGMENT: u64 = 0x1853_8067;
const EBML_INFO: u64 = 0x1549_A966;
const EBML_TRACKS: u64 = 0x1654_AE6B;
const EBML_TRACK_ENTRY: u64 = 0xAE;
const EBML_TIMECODE_SCALE: u64 = 0x002A_D7B1;
const EBML_DURATION: u64 = 0x4489;
const EBML_TRACK_TYPE: u64 = 0x83;
const EBML_CODEC_ID: u64 = 0x86;
const EBML_VIDEO: u64 = 0xE0;
const EBML_PIXEL_WIDTH: u64 = 0xB0;
const EBML_PIXEL_HEIGHT: u64 = 0xBA;
const EBML_DEFAULT_DURATION: u64 = 0x0023_83E3;

fn matroska(b: &Bytes<'_>, props: &mut PropertyMap, opts: &ExtractOpts) {
    if !b.starts_with(&[0x1A, 0x45, 0xDF, 0xA3]) {
        return;
    }
    let mut state = MkvState::default();
    walk_ebml(b, 0, b.len(), 0, &mut state, props, opts);

    // The EBML header's DocType says which: `webm`, or `matroska`, its
    // default when absent. A header cut short says neither.
    match state.doc_type.as_deref() {
        Some(doc) => props.insert_text(PropertyId::Container, doc.to_ascii_lowercase()),
        None if state.header_whole => props.insert(PropertyId::Container, "matroska"),
        None => {}
    }
    // Counts and the duration are answers only from elements read whole:
    // a cut `Tracks` would count the tracks it kept, a cut `Info` might
    // hold the duration and not yet the scale it is measured in.
    if state.tracks_whole {
        props.insert(PropertyId::AudioTracks, state.audio_tracks);
        props.insert(PropertyId::SubtitleTracks, state.subtitle_tracks);
    }
    if let (Some(dur), true) = (state.duration_ticks, state.info_whole) {
        // Duration is in timecode units; the scale is nanoseconds each.
        props.insert(
            PropertyId::Duration,
            dur * state.timecode_scale as f64 / 1e9,
        );
    }
    if let Some(ns) = state.default_frame_ns {
        if ns > 0 {
            props.insert(PropertyId::Framerate, 1e9 / ns as f64);
        }
    }
}

#[derive(Debug)]
struct MkvState {
    timecode_scale: u64,
    duration_ticks: Option<f64>,
    audio_tracks: i64,
    subtitle_tracks: i64,
    /// The first video track's frame duration.
    default_frame_ns: Option<u64>,
    /// Track type of the `TrackEntry` being walked: 1 video, 2 audio,
    /// 17 subtitle.
    current_track: u64,
    video_codec: Option<String>,
    /// The frame duration of the `TrackEntry` being walked: an audio
    /// track has one too (an AAC frame's 21.3 ms).
    track_frame_ns: Option<u64>,
    doc_type: Option<String>,
    header_whole: bool,
    info_whole: bool,
    tracks_whole: bool,
}

impl Default for MkvState {
    fn default() -> Self {
        Self {
            // The default the spec assigns when the element is absent.
            timecode_scale: 1_000_000,
            duration_ticks: None,
            audio_tracks: 0,
            subtitle_tracks: 0,
            default_frame_ns: None,
            current_track: 0,
            video_codec: None,
            track_frame_ns: None,
            doc_type: None,
            header_whole: false,
            info_whole: false,
            tracks_whole: false,
        }
    }
}

fn walk_ebml(
    b: &Bytes<'_>,
    start: usize,
    end: usize,
    depth: usize,
    state: &mut MkvState,
    props: &mut PropertyMap,
    opts: &ExtractOpts,
) {
    if depth > 6 {
        return;
    }
    let mut at = start;
    let mut nodes = 0usize;
    while at < end && nodes < MAX_NODES {
        nodes += 1;
        if opts.expired() {
            return;
        }
        let Some((id, id_len)) = read_vint(b, at, true) else {
            return;
        };
        let Some((size, size_len)) = read_vint(b, at + id_len, false) else {
            return;
        };
        let body = at + id_len + size_len;
        // An unknown-length element (all size bits set) runs to the end
        // of its parent. Only `Segment` uses it in practice.
        let body_end = if size == u64::MAX {
            end
        } else {
            body.saturating_add(size as usize).min(end)
        };
        // Whether the element's every byte is here: its stated end within
        // its parent's, and so within what was read.
        let whole = size != u64::MAX && body.saturating_add(size as usize) <= end;

        match id {
            EBML_HEADER | EBML_SEGMENT | EBML_INFO | EBML_TRACKS | EBML_TRACK_ENTRY
            | EBML_VIDEO => {
                match id {
                    EBML_HEADER => state.header_whole = whole,
                    EBML_INFO => state.info_whole = whole,
                    EBML_TRACKS => state.tracks_whole = whole,
                    EBML_TRACK_ENTRY => {
                        state.current_track = 0;
                        state.video_codec = None;
                        state.track_frame_ns = None;
                    }
                    _ => {}
                }
                walk_ebml(b, body, body_end, depth + 1, state, props, opts);
                if id == EBML_TRACK_ENTRY {
                    match state.current_track {
                        2 => state.audio_tracks += 1,
                        17 => state.subtitle_tracks += 1,
                        1 => {
                            if let Some(codec) = state.video_codec.take() {
                                props.insert_text(PropertyId::VideoCodec, mkv_codec(&codec));
                            }
                            if state.default_frame_ns.is_none() {
                                state.default_frame_ns = state.track_frame_ns;
                            }
                        }
                        _ => {}
                    }
                }
            }
            // A value cut short is not read from the bytes it kept.
            _ if !whole => return,
            EBML_DOC_TYPE => {
                state.doc_type = b
                    .slice(body, size as usize)
                    .map(|s| {
                        String::from_utf8_lossy(s)
                            .trim_end_matches('\0')
                            .trim()
                            .to_string()
                    })
                    .filter(|s| !s.is_empty());
            }
            EBML_TIMECODE_SCALE => {
                if let Some(v) = uint_body(b, body, body_end) {
                    if v > 0 {
                        state.timecode_scale = v;
                    }
                }
            }
            EBML_DURATION => state.duration_ticks = float_body(b, body, body_end),
            EBML_TRACK_TYPE => state.current_track = uint_body(b, body, body_end).unwrap_or(0),
            EBML_CODEC_ID => {
                state.video_codec = b
                    .slice(body, body_end.saturating_sub(body))
                    .map(|s| String::from_utf8_lossy(s).trim().to_string());
            }
            EBML_PIXEL_WIDTH => {
                if let Some(v) = uint_body(b, body, body_end) {
                    props.insert(PropertyId::Width, v as i64);
                }
            }
            EBML_PIXEL_HEIGHT => {
                if let Some(v) = uint_body(b, body, body_end) {
                    props.insert(PropertyId::Height, v as i64);
                }
            }
            EBML_DEFAULT_DURATION => state.track_frame_ns = uint_body(b, body, body_end),
            _ => {}
        }

        if body_end <= at {
            return;
        }
        at = body_end;
    }
}

/// EBML variable-length integer. `keep_marker` distinguishes element
/// ids (which include the length marker in their value) from sizes
/// (which do not).
fn read_vint(b: &Bytes<'_>, at: usize, keep_marker: bool) -> Option<(u64, usize)> {
    let first = b.u8(at)?;
    if first == 0 {
        return None;
    }
    let len = first.leading_zeros() as usize + 1;
    if len > 8 {
        return None;
    }
    // `0xFF >> 8` shifts by the whole width: a panic in a debug build, and in
    // release the marker bit kept (Gemini's review, B-6). An 8-byte number's
    // first byte holds no value bits.
    let mask = 0xFFu8.checked_shr(len as u32).unwrap_or(0);
    let mut value = if keep_marker {
        u64::from(first)
    } else {
        u64::from(first & mask)
    };
    let mut all_ones = !keep_marker && value == u64::from(mask);
    for i in 1..len {
        let byte = b.u8(at + i)?;
        value = (value << 8) | u64::from(byte);
        all_ones &= byte == 0xFF;
    }
    if all_ones {
        // Unknown length.
        return Some((u64::MAX, len));
    }
    Some((value, len))
}

fn uint_body(b: &Bytes<'_>, body: usize, end: usize) -> Option<u64> {
    let len = end.checked_sub(body)?;
    if len == 0 || len > 8 {
        return None;
    }
    let mut v = 0u64;
    for i in 0..len {
        v = (v << 8) | u64::from(b.u8(body + i)?);
    }
    Some(v)
}

fn float_body(b: &Bytes<'_>, body: usize, end: usize) -> Option<f64> {
    match end.checked_sub(body)? {
        4 => Some(f32::from_bits(b.be_u32(body)?) as f64),
        8 => Some(f64::from_bits(b.be_u64(body)?)),
        _ => None,
    }
}

/// `V_MPEG4/ISO/AVC` is how Matroska spells H.264. The last path
/// component is the useful half, and lower-casing it makes
/// `video-codec:avc` match what a user would type.
fn mkv_codec(raw: &str) -> String {
    raw.trim_start_matches("V_")
        .rsplit('/')
        .next()
        .unwrap_or(raw)
        .to_ascii_lowercase()
}

// ---------------------------------------------------------------- AVI

fn avi(b: &Bytes<'_>, props: &mut PropertyMap, opts: &ExtractOpts) {
    if !(b.starts_with(b"RIFF") && b.slice(8, 4) == Some(b"AVI ")) {
        return;
    }
    props.insert(PropertyId::Container, "avi");
    // `avih` is inside LIST/hdrl; finding it directly is exact because
    // the four-character code appears nowhere else in a header.
    let Some(avih) = b.find(b"avih", 0) else {
        return;
    };
    // The main header's first forty bytes, whole: a cut one would read
    // its missing frame count as none, and its duration as zero.
    let Some(header) = b.slice(avih + 8, 40) else {
        return;
    };
    let header = Bytes::new(header);
    let micros_per_frame = header.le_u32(0).unwrap_or(0);
    let total_frames = header.le_u32(16).unwrap_or(0);
    let streams = header.le_u32(24).unwrap_or(0);
    if let (Some(w), Some(h)) = (header.le_u32(32), header.le_u32(36)) {
        if w > 0 && h > 0 {
            props.insert(PropertyId::Width, w as i64);
            props.insert(PropertyId::Height, h as i64);
        }
    }
    if micros_per_frame > 0 && total_frames > 0 {
        props.insert(PropertyId::Framerate, 1e6 / f64::from(micros_per_frame));
        props.insert(
            PropertyId::Duration,
            f64::from(total_frames) * f64::from(micros_per_frame) / 1e6,
        );
    }

    // Per-stream headers: `strh` then a four-character type, then the
    // codec handler.
    let mut at = 0usize;
    let mut audio = 0i64;
    let mut seen = 0u32;
    let mut nodes = 0usize;
    while let Some(strh) = b.find(b"strh", at) {
        nodes += 1;
        if nodes > MAX_NODES || opts.expired() {
            break;
        }
        match b.slice(strh + 8, 4) {
            Some(b"vids") => {
                if let Some(handler) = b.slice(strh + 12, 4) {
                    let codec = String::from_utf8_lossy(handler).trim().to_ascii_lowercase();
                    if !codec.is_empty() && codec != "\0\0\0\0" {
                        props.insert_text(PropertyId::VideoCodec, codec);
                    }
                }
            }
            Some(b"auds") => audio += 1,
            Some(_) => {}
            // A stream header cut before its type.
            None => break,
        }
        seen += 1;
        at = strh + 4;
    }
    // The count is an answer once every stream the main header names has
    // been read. AVI has no subtitle stream type; a sidecar `.srt` is how
    // it is done, and that is a different file.
    if streams > 0 && seen >= streams {
        props.insert(PropertyId::AudioTracks, audio);
        props.insert(PropertyId::SubtitleTracks, 0i64);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::extract::extract as extract_path;
    use tempfile::TempDir;

    /// B-6 (Gemini, 2026-12-01): an 8-byte EBML number shifted `0xFF` by 8,
    /// which panics in a debug build and kept the marker bit in release.
    #[test]
    fn an_eight_byte_ebml_number_reads_without_overflow() {
        let bytes = [0x01, 0, 0, 0, 0, 0, 0, 5];
        assert_eq!(read_vint(&Bytes::new(&bytes), 0, false), Some((5, 8)));
    }

    /// B-9 (Gemini, 2026-12-01): an MP4 box claiming a 64-bit size overflowed
    /// `at + size`, and an extended-size box under its own 16-byte header
    /// passed the check meant for 8.
    #[test]
    fn an_mp4_box_claiming_an_enormous_size_is_read_safely() {
        let mut mp4 = Vec::new();
        mp4.extend_from_slice(&16u32.to_be_bytes());
        mp4.extend_from_slice(b"ftypisom");
        mp4.extend_from_slice(&0u32.to_be_bytes());
        for large in [u64::MAX, 9] {
            let mut file = mp4.clone();
            file.extend_from_slice(&1u32.to_be_bytes());
            file.extend_from_slice(b"moov");
            file.extend_from_slice(&large.to_be_bytes());
            file.extend_from_slice(&[0u8; 32]);
            let dir = TempDir::new().unwrap();
            let path = dir.path().join("x.mp4");
            std::fs::write(&path, &file).unwrap();
            let _ = extract_path(&path);
        }
    }

    /// A Matroska walk's state starts at the spec's own default scale, a
    /// millisecond a tick, wherever it is made (Build 4 closeout's code
    /// review: a derived default of 0 would read every duration as 0 s).
    #[test]
    fn a_matroska_walk_starts_at_the_spec_default_scale() {
        assert_eq!(MkvState::default().timecode_scale, 1_000_000);
    }

    fn bx(kind: &[u8; 4], payload: &[u8]) -> Vec<u8> {
        let mut v = ((payload.len() + 8) as u32).to_be_bytes().to_vec();
        v.extend_from_slice(kind);
        v.extend_from_slice(payload);
        v
    }

    fn mvhd(timescale: u32, duration: u32) -> Vec<u8> {
        let mut p = vec![0u8; 4]; // version + flags
        p.extend_from_slice(&0u32.to_be_bytes()); // creation
        p.extend_from_slice(&0u32.to_be_bytes()); // modification
        p.extend_from_slice(&timescale.to_be_bytes());
        p.extend_from_slice(&duration.to_be_bytes());
        p.extend(std::iter::repeat_n(0u8, 80));
        bx(b"mvhd", &p)
    }

    fn hdlr(handler: &[u8; 4]) -> Vec<u8> {
        let mut p = vec![0u8; 8];
        p.extend_from_slice(handler);
        p.extend(std::iter::repeat_n(0u8, 12));
        bx(b"hdlr", &p)
    }

    fn stsd_video(codec: &[u8; 4], w: u16, h: u16) -> Vec<u8> {
        let mut p = vec![0u8; 4]; // version + flags
        p.extend_from_slice(&1u32.to_be_bytes()); // entry count
        p.extend_from_slice(&86u32.to_be_bytes()); // entry size
        p.extend_from_slice(codec);
        // 6 reserved + 2 data-ref + 16 pre-defined => width at +40 of body
        p.extend(std::iter::repeat_n(0u8, 24));
        p.extend_from_slice(&w.to_be_bytes());
        p.extend_from_slice(&h.to_be_bytes());
        p.extend(std::iter::repeat_n(0u8, 46));
        bx(b"stsd", &p)
    }

    #[test]
    fn mp4_reads_duration_codec_and_track_counts() {
        let dir = TempDir::new().unwrap();
        let mut ftyp = 24u32.to_be_bytes().to_vec();
        ftyp.extend_from_slice(b"ftypisom");
        ftyp.extend(std::iter::repeat_n(0u8, 12));

        let mut video_trak = Vec::new();
        video_trak.extend(hdlr(b"vide"));
        let mut stbl = Vec::new();
        stbl.extend(stsd_video(b"avc1", 1920, 1080));
        let mut minf = Vec::new();
        minf.extend(bx(b"stbl", &stbl));
        let mut mdia = Vec::new();
        mdia.extend(hdlr(b"vide"));
        mdia.extend(bx(b"minf", &minf));
        video_trak.clear();
        video_trak.extend(bx(b"mdia", &mdia));

        let mut audio_mdia = Vec::new();
        audio_mdia.extend(hdlr(b"soun"));

        let mut moov = Vec::new();
        moov.extend(mvhd(600, 3600)); // 6 seconds
        moov.extend(bx(b"trak", &video_trak));
        moov.extend(bx(b"trak", &bx(b"mdia", &audio_mdia)));

        let mut file = ftyp;
        file.extend(bx(b"moov", &moov));
        let p = dir.path().join("clip.mp4");
        std::fs::write(&p, &file).unwrap();

        let props = extract_path(&p).unwrap();
        assert_eq!(
            props.get(PropertyId::Duration),
            Some(&PropertyValue::Float(6.0))
        );
        assert_eq!(
            props.get(PropertyId::VideoCodec),
            Some(&PropertyValue::Text("avc1".into()))
        );
        assert_eq!(
            props.get(PropertyId::Resolution),
            Some(&PropertyValue::Text("1920x1080".into()))
        );
        assert_eq!(
            props.get(PropertyId::AudioTracks),
            Some(&PropertyValue::Int(1))
        );
        assert_eq!(
            props.get(PropertyId::Container),
            Some(&PropertyValue::Text("isom".into()))
        );
    }

    #[test]
    fn a_box_claiming_size_zero_does_not_loop() {
        let dir = TempDir::new().unwrap();
        let mut file = 24u32.to_be_bytes().to_vec();
        file.extend_from_slice(b"ftypisom");
        file.extend(std::iter::repeat_n(0u8, 12));
        // size 0 = "runs to end of file", which must terminate the walk.
        file.extend_from_slice(&0u32.to_be_bytes());
        file.extend_from_slice(b"free");
        file.extend(std::iter::repeat_n(0u8, 16));
        let p = dir.path().join("odd.mp4");
        std::fs::write(&p, &file).unwrap();
        let props = extract_path(&p).unwrap();
        assert_eq!(
            props.get(PropertyId::Container),
            Some(&PropertyValue::Text("isom".into()))
        );
    }

    fn ebml_elem(id: &[u8], payload: &[u8]) -> Vec<u8> {
        let mut v = id.to_vec();
        // Sizes below 127 fit in a one-byte vint with the 0x80 marker.
        assert!(payload.len() < 127);
        v.push(0x80 | payload.len() as u8);
        v.extend_from_slice(payload);
        v
    }

    #[test]
    fn matroska_reads_duration_dimensions_and_codec() {
        let dir = TempDir::new().unwrap();
        let mut info = Vec::new();
        info.extend(ebml_elem(&[0x2A, 0xD7, 0xB1], &1_000_000u32.to_be_bytes()));
        info.extend(ebml_elem(&[0x44, 0x89], &(9_000f64).to_be_bytes()));

        let mut video = Vec::new();
        video.extend(ebml_elem(&[0xB0], &[0x07, 0x80])); // 1920
        video.extend(ebml_elem(&[0xBA], &[0x04, 0x38])); // 1080

        let mut track = Vec::new();
        track.extend(ebml_elem(&[0x83], &[1])); // video
        track.extend(ebml_elem(&[0x86], b"V_MPEG4/ISO/AVC"));
        track.extend(ebml_elem(&[0xE0], &video));

        let mut audio_track = Vec::new();
        audio_track.extend(ebml_elem(&[0x83], &[2]));

        let mut tracks = Vec::new();
        tracks.extend(ebml_elem(&[0xAE], &track));
        tracks.extend(ebml_elem(&[0xAE], &audio_track));

        let mut segment = Vec::new();
        segment.extend(ebml_elem(&[0x15, 0x49, 0xA9, 0x66], &info));
        segment.extend(ebml_elem(&[0x16, 0x54, 0xAE, 0x6B], &tracks));

        let mut file = vec![0x1A, 0x45, 0xDF, 0xA3, 0x84, 0, 0, 0, 0];
        file.extend(ebml_elem(&[0x18, 0x53, 0x80, 0x67], &segment));
        let p = dir.path().join("movie.mkv");
        std::fs::write(&p, &file).unwrap();

        let props = extract_path(&p).unwrap();
        // 9000 ticks x 1 ms = 9 s.
        assert_eq!(
            props.get(PropertyId::Duration),
            Some(&PropertyValue::Float(9.0))
        );
        assert_eq!(
            props.get(PropertyId::Width),
            Some(&PropertyValue::Int(1920))
        );
        assert_eq!(
            props.get(PropertyId::VideoCodec),
            Some(&PropertyValue::Text("avc".into()))
        );
        assert_eq!(
            props.get(PropertyId::AudioTracks),
            Some(&PropertyValue::Int(1))
        );
    }

    #[test]
    fn avi_reads_frame_rate_and_stream_types() {
        let dir = TempDir::new().unwrap();
        let mut avih = vec![0u8; 56];
        avih[0..4].copy_from_slice(&41_708u32.to_le_bytes()); // ~23.976 fps
        avih[16..20].copy_from_slice(&2_400u32.to_le_bytes());
        avih[24..28].copy_from_slice(&2u32.to_le_bytes());
        avih[32..36].copy_from_slice(&1_280u32.to_le_bytes());
        avih[36..40].copy_from_slice(&720u32.to_le_bytes());

        let mut file = Vec::new();
        file.extend_from_slice(b"RIFF");
        file.extend_from_slice(&0u32.to_le_bytes());
        file.extend_from_slice(b"AVI ");
        file.extend_from_slice(b"avih");
        file.extend_from_slice(&(avih.len() as u32).to_le_bytes());
        file.extend_from_slice(&avih);
        file.extend_from_slice(b"strh");
        file.extend_from_slice(&64u32.to_le_bytes());
        file.extend_from_slice(b"vidsxvid");
        file.extend(std::iter::repeat_n(0u8, 56));
        file.extend_from_slice(b"strh");
        file.extend_from_slice(&64u32.to_le_bytes());
        file.extend_from_slice(b"audsms\0\0");
        file.extend(std::iter::repeat_n(0u8, 56));

        let p = dir.path().join("old.avi");
        std::fs::write(&p, &file).unwrap();
        let props = extract_path(&p).unwrap();
        assert_eq!(
            props.get(PropertyId::Resolution),
            Some(&PropertyValue::Text("1280x720".into()))
        );
        assert_eq!(
            props.get(PropertyId::VideoCodec),
            Some(&PropertyValue::Text("xvid".into()))
        );
        assert_eq!(
            props.get(PropertyId::AudioTracks),
            Some(&PropertyValue::Int(1))
        );
        let fps = props
            .get(PropertyId::Framerate)
            .and_then(PropertyValue::as_f64)
            .unwrap();
        assert!((fps - 23.976).abs() < 0.01, "fps was {fps}");
    }

    #[test]
    fn vint_reads_ids_with_their_marker_and_sizes_without() {
        let b = Bytes::new(&[0x1A, 0x45, 0xDF, 0xA3, 0x84]);
        assert_eq!(read_vint(&b, 0, true), Some((0x1A45DFA3, 4)));
        assert_eq!(read_vint(&b, 4, false), Some((4, 1)));
        // A leading zero byte is not a legal vint start.
        assert_eq!(read_vint(&Bytes::new(&[0x00, 0x01]), 0, false), None);
    }

    #[test]
    fn an_unknown_length_element_is_recognised() {
        // 0xFF is a one-byte vint whose value bits are all ones.
        let b = Bytes::new(&[0xFF]);
        assert_eq!(read_vint(&b, 0, false), Some((u64::MAX, 1)));
    }

    // ------------------------------------------- Build 4, TASK-009

    fn read(dir: &TempDir, name: &str, bytes: &[u8]) -> PropertyMap {
        let p = dir.path().join(name);
        std::fs::write(&p, bytes).unwrap();
        extract_path(&p).unwrap()
    }

    fn text(s: &str) -> Option<PropertyValue> {
        Some(PropertyValue::Text(s.into()))
    }

    fn ftyp(brand: &[u8; 4]) -> Vec<u8> {
        let mut v = brand.to_vec();
        v.extend_from_slice(&0u32.to_be_bytes());
        v.extend_from_slice(b"isom");
        v.extend_from_slice(brand);
        bx(b"ftyp", &v)
    }

    /// A movie's `moov`: six seconds, an H.264 track 1920 × 1080, then
    /// one audio track.
    fn movie_moov() -> Vec<u8> {
        let stbl = bx(b"stbl", &stsd_video(b"avc1", 1920, 1080));
        let video = [hdlr(b"vide"), bx(b"minf", &stbl)].concat();
        let mut moov = mvhd(600, 3600);
        moov.extend(bx(b"trak", &bx(b"mdia", &video)));
        moov.extend(bx(b"trak", &bx(b"mdia", &hdlr(b"soun"))));
        bx(b"moov", &moov)
    }

    /// An `mdat` of `n` bytes, in the 64-bit size form a camera uses for
    /// anything past 4 GB.
    fn mdat64(n: usize) -> Vec<u8> {
        let mut v = 1u32.to_be_bytes().to_vec();
        v.extend_from_slice(b"mdat");
        v.extend_from_slice(&(16 + n as u64).to_be_bytes());
        v.resize(16 + n, 0);
        v
    }

    /// A phone or a camera writes the media first and `moov` last.
    /// Found 2026-11-16: past the head, the tail read walked from
    /// whatever byte the last 512 KB began on, never found `moov`, and
    /// such a video had no duration, so `length:` never found it.
    #[test]
    fn an_mp4_with_its_moov_after_the_media_reads_the_moov_where_it_is() {
        let dir = TempDir::new().unwrap();
        let media = 3 * 1024 * 1024;
        let file = [ftyp(b"mp42"), mdat64(media), movie_moov()].concat();
        let props = read(&dir, "phone.mp4", &file);
        assert_eq!(
            props.get(PropertyId::Duration),
            Some(&PropertyValue::Float(6.0))
        );
        assert_eq!(props.get(PropertyId::VideoCodec).cloned(), text("avc1"));
        assert_eq!(
            props.get(PropertyId::Resolution).cloned(),
            text("1920x1080")
        );
        assert_eq!(
            props.get(PropertyId::AudioTracks),
            Some(&PropertyValue::Int(1))
        );
        let bitrate = ((16 + media) as f64 * 8.0 / 6.0) as i64;
        assert_eq!(
            props.get(PropertyId::VideoBitrate),
            Some(&PropertyValue::Int(bitrate))
        );
    }

    #[test]
    fn a_mov_file_names_its_container_qt() {
        let dir = TempDir::new().unwrap();
        let props = read(&dir, "take.mov", &[ftyp(b"qt  "), movie_moov()].concat());
        assert_eq!(props.get(PropertyId::Container).cloned(), text("qt"));
        assert_eq!(
            props.get(PropertyId::Duration),
            Some(&PropertyValue::Float(6.0))
        );
    }

    fn ebml_header(doc_type: &[u8]) -> Vec<u8> {
        ebml_elem(
            &[0x1A, 0x45, 0xDF, 0xA3],
            &ebml_elem(&[0x42, 0x82], doc_type),
        )
    }

    /// Nine seconds, a video track (`codec`, 1920 × 1080, 23.976 frames
    /// a second), then an audio track with its own frame duration (21.3
    /// ms, an AAC frame) as mkvmerge writes it.
    fn matroska_bytes(doc_type: &[u8], codec: &[u8]) -> Vec<u8> {
        let mut info = ebml_elem(&[0x2A, 0xD7, 0xB1], &1_000_000u32.to_be_bytes());
        info.extend(ebml_elem(&[0x44, 0x89], &9_000f64.to_be_bytes()));
        let video = [
            ebml_elem(&[0xB0], &[0x07, 0x80]),
            ebml_elem(&[0xBA], &[0x04, 0x38]),
        ]
        .concat();
        let picture = [
            ebml_elem(&[0x83], &[1]),
            ebml_elem(&[0x86], codec),
            ebml_elem(&[0x23, 0x83, 0xE3], &41_708_333u32.to_be_bytes()),
            ebml_elem(&[0xE0], &video),
        ]
        .concat();
        let sound = [
            ebml_elem(&[0x83], &[2]),
            ebml_elem(&[0x86], b"A_AAC"),
            ebml_elem(&[0x23, 0x83, 0xE3], &21_333_333u32.to_be_bytes()),
        ]
        .concat();
        let tracks = [ebml_elem(&[0xAE], &picture), ebml_elem(&[0xAE], &sound)].concat();
        let segment = [
            ebml_elem(&[0x15, 0x49, 0xA9, 0x66], &info),
            ebml_elem(&[0x16, 0x54, 0xAE, 0x6B], &tracks),
        ]
        .concat();
        let mut file = ebml_header(doc_type);
        // The segment is bigger than a one-byte size: a two-byte vint.
        file.extend_from_slice(&[0x18, 0x53, 0x80, 0x67]);
        file.extend_from_slice(&(0x4000u16 | segment.len() as u16).to_be_bytes());
        file.extend(segment);
        file
    }

    /// Found 2026-11-16: every WebM said `container:matroska`, so
    /// `container:webm` found none.
    #[test]
    fn webm_and_matroska_each_name_their_own_container() {
        let dir = TempDir::new().unwrap();
        let webm = read(&dir, "clip.webm", &matroska_bytes(b"webm", b"V_VP9"));
        assert_eq!(webm.get(PropertyId::Container).cloned(), text("webm"));
        assert_eq!(webm.get(PropertyId::VideoCodec).cloned(), text("vp9"));
        let mkv = read(
            &dir,
            "film.mkv",
            &matroska_bytes(b"matroska", b"V_MPEG4/ISO/AVC"),
        );
        assert_eq!(mkv.get(PropertyId::Container).cloned(), text("matroska"));
    }

    /// The frame rate is the video track's. Found 2026-11-16: an audio
    /// track after it, with its own frame duration, gave its own rate (an
    /// AAC track: `framerate:46.875`).
    #[test]
    fn the_frame_rate_is_the_video_tracks_not_the_audios() {
        let dir = TempDir::new().unwrap();
        let props = read(
            &dir,
            "film.mkv",
            &matroska_bytes(b"matroska", b"V_MPEG4/ISO/AVC"),
        );
        let fps = props
            .get(PropertyId::Framerate)
            .and_then(PropertyValue::as_f64)
            .unwrap();
        assert!((fps - 23.976).abs() < 0.001, "fps was {fps}");
        assert_eq!(
            props.get(PropertyId::AudioTracks),
            Some(&PropertyValue::Int(1))
        );
    }

    /// A video cut short (a copy still arriving) says only what its bytes
    /// say. Every property a cut reports is the whole file's, at every
    /// length. Found 2026-11-16: every container counted the tracks it
    /// had not read as none (`audio-tracks:0`); a cut AVI header gave a
    /// duration of 0 s; a cut Matroska number was read from the bytes it
    /// kept.
    #[test]
    fn a_video_cut_short_never_reports_what_the_whole_file_does_not() {
        let dir = TempDir::new().unwrap();
        let mut avih = vec![0u8; 56];
        avih[0..4].copy_from_slice(&41_708u32.to_le_bytes());
        avih[16..20].copy_from_slice(&2_400u32.to_le_bytes());
        avih[24..28].copy_from_slice(&2u32.to_le_bytes());
        avih[32..36].copy_from_slice(&1_280u32.to_le_bytes());
        avih[36..40].copy_from_slice(&720u32.to_le_bytes());
        let mut avi = b"RIFF".to_vec();
        avi.extend_from_slice(&0u32.to_le_bytes());
        avi.extend_from_slice(b"AVI avih");
        avi.extend_from_slice(&(avih.len() as u32).to_le_bytes());
        avi.extend_from_slice(&avih);
        for kind in [b"vidsxvid", b"audsms\0\0"] {
            avi.extend_from_slice(b"strh");
            avi.extend_from_slice(&64u32.to_le_bytes());
            avi.extend_from_slice(kind);
            avi.extend(std::iter::repeat_n(0u8, 56));
        }

        let fixtures = [
            (
                "cut.mp4",
                [ftyp(b"isom"), movie_moov(), mdat64(64)].concat(),
            ),
            (
                "late.mp4",
                [ftyp(b"mp42"), mdat64(64), movie_moov()].concat(),
            ),
            ("cut.mkv", matroska_bytes(b"matroska", b"V_MPEG4/ISO/AVC")),
            ("cut.webm", matroska_bytes(b"webm", b"V_VP9")),
            ("cut.avi", avi),
        ];
        for (name, whole) in fixtures {
            let full = read(&dir, name, &whole);
            assert!(
                full.contains(PropertyId::Duration),
                "{name} whole has a duration"
            );
            for len in 0..whole.len() {
                let p = dir.path().join(name);
                std::fs::write(&p, &whole[..len]).unwrap();
                let Ok(part) = extract_path(&p) else {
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
