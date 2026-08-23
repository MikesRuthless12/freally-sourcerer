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
use super::util::{Bytes, read_head};
use super::{ExtractOpts, Format};

/// Container headers live at the front, except when an MP4 was written
/// for streaming with `moov` at the back — [`extract`] falls back to a
/// tail read for exactly that case.
const HEAD_BYTES: usize = 512 * 1024;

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
        Format::Mp4 => {
            mp4(&Bytes::new(&head), &mut props, opts);
            // A file authored for progressive download puts `moov`
            // last. One extra read of the tail is the whole cost of
            // supporting it, and it is a large share of real MP4s.
            if !props.contains(PropertyId::Duration) {
                if let Ok(tail) = super::util::read_tail(path, HEAD_BYTES) {
                    mp4(&Bytes::new(&tail), &mut props, opts);
                }
            }
        }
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

fn mp4(b: &Bytes<'_>, props: &mut PropertyMap, opts: &ExtractOpts) {
    if let Some(brand) = b.slice(8, 4) {
        if b.slice(4, 4) == Some(b"ftyp") {
            props.insert_text(PropertyId::Container, String::from_utf8_lossy(brand).trim());
        }
    }
    let mut state = Mp4State::default();
    walk_boxes(b, 0, b.len(), 0, &mut state, props, opts);
    props.insert(PropertyId::AudioTracks, state.audio_tracks);
    props.insert(PropertyId::SubtitleTracks, state.subtitle_tracks);
    if let Some(secs) = state.duration_secs {
        props.insert(PropertyId::Duration, secs);
        if let Some(bytes) = state.video_bytes {
            if secs > 0.0 {
                props.insert(PropertyId::VideoBitrate, (bytes as f64 * 8.0 / secs) as i64);
            }
        }
    }
}

#[derive(Debug, Default)]
struct Mp4State {
    duration_secs: Option<f64>,
    audio_tracks: i64,
    subtitle_tracks: i64,
    /// Handler of the `trak` currently being walked.
    current_handler: Option<[u8; 4]>,
    video_bytes: Option<u64>,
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
    while at + 8 <= end && nodes < MAX_NODES {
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
                (at + 16, large as usize)
            }
            n => (at + 8, n as usize),
        };
        if size < 8 {
            return;
        }
        let body_end = (at + size).min(end);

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
                if let (Some(scale), Some(dur)) = (scale, dur) {
                    if scale > 0 {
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
            b"stsd" => {
                // entry_count at +4, then the first entry: size(4),
                // format(4). For a video track the format is the codec.
                if state.current_handler == Some(*b"vide") {
                    if let Some(fmt) = b.slice(body + 12, 4) {
                        props.insert_text(
                            PropertyId::VideoCodec,
                            String::from_utf8_lossy(fmt).trim(),
                        );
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
            }
            b"mdat" => {
                // Not the true video bitrate — the media box holds every
                // track. It is the honest approximation available from a
                // header, and the alternative is summing sample sizes.
                state.video_bytes = Some(state.video_bytes.unwrap_or(0) + size as u64);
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
    props.insert(PropertyId::Container, "matroska");
    let mut state = MkvState::default();
    walk_ebml(b, 0, b.len(), 0, &mut state, props, opts);

    props.insert(PropertyId::AudioTracks, state.audio_tracks);
    props.insert(PropertyId::SubtitleTracks, state.subtitle_tracks);
    if let (Some(dur), scale) = (state.duration_ticks, state.timecode_scale) {
        // Duration is in timecode units; the scale is nanoseconds each.
        props.insert(PropertyId::Duration, dur * scale as f64 / 1e9);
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
    default_frame_ns: Option<u64>,
    /// Track type of the `TrackEntry` being walked: 1 video, 2 audio,
    /// 17 subtitle.
    current_track: u64,
    video_codec: Option<String>,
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

        match id {
            EBML_SEGMENT | EBML_INFO | EBML_TRACKS | EBML_TRACK_ENTRY | EBML_VIDEO => {
                if id == EBML_TRACK_ENTRY {
                    state.current_track = 0;
                    state.video_codec = None;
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
                        }
                        _ => {}
                    }
                }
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
            EBML_DEFAULT_DURATION => state.default_frame_ns = uint_body(b, body, body_end),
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
    let mut value = if keep_marker {
        u64::from(first)
    } else {
        u64::from(first & (0xFF >> len))
    };
    let mut all_ones = !keep_marker && value == u64::from(0xFFu8 >> len);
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
    let body = avih + 8;
    let micros_per_frame = b.le_u32(body).unwrap_or(0);
    let total_frames = b.le_u32(body + 16).unwrap_or(0);
    let streams = b.le_u32(body + 24).unwrap_or(0);
    if let (Some(w), Some(h)) = (b.le_u32(body + 32), b.le_u32(body + 36)) {
        if w > 0 && h > 0 {
            props.insert(PropertyId::Width, w as i64);
            props.insert(PropertyId::Height, h as i64);
        }
    }
    if micros_per_frame > 0 {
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
            _ => {}
        }
        at = strh + 4;
    }
    props.insert(PropertyId::AudioTracks, audio);
    // AVI has no subtitle stream type; a sidecar `.srt` is how it is
    // done, and that is a different file.
    props.insert(PropertyId::SubtitleTracks, 0i64);
    if streams > 0 && audio == 0 {
        props.insert(PropertyId::AudioTracks, 0i64);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::extract::extract as extract_path;
    use tempfile::TempDir;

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
}
