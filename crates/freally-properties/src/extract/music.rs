//! SRC-N16 — music tags, read from the header (Build 6, TASK-034).
//!
//! symphonia's probe, the audio lens's own reader, opens the container and
//! reads its tags: ID3v2 ahead of an MP3, Vorbis comments in FLAC and Ogg,
//! MP4's `ilst` in M4A, RIFF INFO in WAV. It never decodes a sample:
//! making the format reader reads headers and tags only, which keeps a tag
//! query at the property lens's typing speed.

use std::path::Path;

use symphonia::core::formats::FormatOptions;
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::{MetadataOptions, MetadataRevision, StandardTagKey};
use symphonia::core::probe::Hint;

use crate::error::PropertyError;
use crate::extract::ExtractOpts;
use crate::map::PropertyMap;
use crate::registry::PropertyId;

pub(crate) fn extract(path: &Path, opts: &ExtractOpts) -> Result<PropertyMap, PropertyError> {
    let mut props = PropertyMap::new();
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
    // Build 6, TASK-036B: a sample's loop, root note, tempo and beats, from
    // a WAV's own chunks. First, so a WAV the tag reader refuses keeps them.
    if ext.eq_ignore_ascii_case("wav") || ext.eq_ignore_ascii_case("wave") {
        sampler_chunks(path, opts, &mut props);
    }

    let file = std::fs::File::open(path).map_err(|e| PropertyError::io(path, e))?;
    let source = MediaSourceStream::new(Box::new(file), Default::default());
    let mut hint = Hint::new();
    hint.with_extension(ext);
    let probed = symphonia::default::get_probe().format(
        &hint,
        source,
        &FormatOptions::default(),
        &MetadataOptions::default(),
    );
    let mut probed = match probed {
        Ok(probed) => probed,
        Err(_) if !props.is_empty() => return Ok(props),
        Err(e) => return Err(PropertyError::malformed("audio", path, e.to_string())),
    };

    // The container's own tags first; then a tag found ahead of it (an
    // ID3v2 before an MP3's frames), which fills only what is still empty.
    if let Some(revision) = probed.format.metadata().current() {
        read_tags(revision, &mut props);
    }
    if let Some(ahead) = probed.metadata.get()
        && let Some(revision) = ahead.current()
    {
        read_tags(revision, &mut props);
    }
    // The length the header states, as a video's container states it:
    // `length:` falls back to `duration`, so a long file answers before
    // the audio lens has decoded it, or when it gives up on its budget.
    if let Some(params) = probed.format.default_track().map(|t| &t.codec_params) {
        if let (Some(frames), Some(rate)) = (params.n_frames, params.sample_rate)
            && rate > 0
        {
            props.insert(PropertyId::Duration, frames as f64 / f64::from(rate));
        }
        // Build 6, TASK-036A: `bit-depth:`, the key images use, for the
        // bits per sample a lossless or PCM header states.
        if let Some(bits) = params.bits_per_sample {
            props.insert(PropertyId::BitDepth, i64::from(bits));
        }
    }
    Ok(props)
}

/// SRC-N16B. Walk a WAV's RIFF chunks for `smpl` (a sampler's loops and
/// MIDI unity note) and `acid` (one-shot or loop, root note, beats,
/// tempo), seeking past every other chunk, `data` above all: samplers
/// write `smpl` after the audio, so the walk never reads a sample.
fn sampler_chunks(path: &Path, opts: &ExtractOpts, props: &mut PropertyMap) {
    use std::io::{Read, Seek, SeekFrom};

    /// More than any real WAV carries; a file that claims more is lying.
    const MAX_CHUNKS: usize = 256;
    let Ok(mut file) = std::fs::File::open(path) else {
        return;
    };
    let mut riff = [0u8; 12];
    if file.read_exact(&mut riff).is_err() || &riff[0..4] != b"RIFF" || &riff[8..12] != b"WAVE" {
        return;
    }
    let (mut loops, mut unity_note, mut acid) = (None::<u32>, None::<u32>, None::<[u8; 24]>);
    for _ in 0..MAX_CHUNKS {
        if opts.expired() {
            break;
        }
        let mut head = [0u8; 8];
        if file.read_exact(&mut head).is_err() {
            break;
        }
        let size = u32::from_le_bytes([head[4], head[5], head[6], head[7]]);
        let padded = u64::from(size) + u64::from(size % 2);
        match &head[0..4] {
            b"smpl" if size >= 36 => {
                let mut body = [0u8; 36];
                if file.read_exact(&mut body).is_err() {
                    break;
                }
                let field =
                    |i: usize| u32::from_le_bytes([body[i], body[i + 1], body[i + 2], body[i + 3]]);
                unity_note = Some(field(12));
                loops = Some(field(28));
                if file.seek(SeekFrom::Current(padded as i64 - 36)).is_err() {
                    break;
                }
            }
            b"acid" if size >= 24 => {
                let mut body = [0u8; 24];
                if file.read_exact(&mut body).is_err() {
                    break;
                }
                acid = Some(body);
                if file.seek(SeekFrom::Current(padded as i64 - 24)).is_err() {
                    break;
                }
            }
            _ => {
                if file.seek(SeekFrom::Current(padded as i64)).is_err() {
                    break;
                }
            }
        }
    }

    let one_shot = acid.map(|a| a[0] & 0x01 != 0);
    let looped = match (loops, one_shot) {
        (Some(n), _) if n > 0 => Some(true),
        (_, Some(one_shot)) => Some(!one_shot),
        (Some(_), None) => Some(false),
        (None, None) => None,
    };
    if let Some(looped) = looped {
        props.insert(PropertyId::Loop, looped);
    }
    // The sampler's note first; ACID's only when its "root note set" flag is.
    let acid_root = acid
        .filter(|a| a[0] & 0x02 != 0)
        .map(|a| u32::from(u16::from_le_bytes([a[4], a[5]])));
    if let Some(name) = unity_note.or(acid_root).and_then(note_name) {
        props.insert_text(PropertyId::RootNote, name);
    }
    if let Some(a) = acid {
        let beats = u32::from_le_bytes([a[12], a[13], a[14], a[15]]);
        let tempo = f32::from_le_bytes([a[20], a[21], a[22], a[23]]);
        if beats > 0 {
            props.insert(PropertyId::Beats, i64::from(beats));
        }
        if tempo.is_finite() && tempo > 0.0 {
            props.insert(PropertyId::Tempo, f64::from(tempo));
        }
    }
}

/// MIDI note → its name, middle C (60) as `C4`.
fn note_name(midi: u32) -> Option<String> {
    const NAMES: [&str; 12] = [
        "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B",
    ];
    (midi <= 127).then(|| format!("{}{}", NAMES[(midi % 12) as usize], midi as i64 / 12 - 1))
}

/// The tags SRC-N16 searches, first value wins.
fn read_tags(revision: &MetadataRevision, props: &mut PropertyMap) {
    for tag in revision.tags() {
        let Some(key) = tag.std_key else { continue };
        let value = tag.value.to_string();
        // RIFF INFO strings keep their NUL terminator.
        let value = value.trim_matches(|c: char| c.is_whitespace() || c == '\0');
        if value.is_empty() {
            continue;
        }
        let (id, parsed) = match key {
            StandardTagKey::Artist => (PropertyId::Artist, Some(Tag::Text(value.to_string()))),
            StandardTagKey::AlbumArtist => {
                (PropertyId::AlbumArtist, Some(Tag::Text(value.to_string())))
            }
            StandardTagKey::Album => (PropertyId::Album, Some(Tag::Text(value.to_string()))),
            StandardTagKey::TrackTitle => (PropertyId::Title, Some(Tag::Text(value.to_string()))),
            StandardTagKey::Composer => (PropertyId::Composer, Some(Tag::Text(value.to_string()))),
            StandardTagKey::Genre => (PropertyId::Genre, Some(Tag::Text(genre(value)))),
            StandardTagKey::Date | StandardTagKey::ReleaseDate | StandardTagKey::OriginalDate => (
                PropertyId::Year,
                leading_number(value)
                    .filter(|y| (1000..=9999).contains(y))
                    .map(Tag::Int),
            ),
            StandardTagKey::TrackNumber => (PropertyId::Track, leading_number(value).map(Tag::Int)),
            _ => continue,
        };
        if props.contains(id) {
            continue;
        }
        match parsed {
            Some(Tag::Text(s)) => props.insert_text(id, s),
            Some(Tag::Int(n)) => props.insert(id, n),
            None => {}
        }
    }
}

enum Tag {
    Text(String),
    Int(i64),
}

/// `7/12` → 7, `1843-07-10` → 1843, `03` → 3.
fn leading_number(s: &str) -> Option<i64> {
    let digits: String = s.chars().take_while(char::is_ascii_digit).collect();
    digits.parse().ok()
}

/// A genre as a person reads it. ID3v2 still writes ID3v1's numbered
/// genres, `(17)` or `(17)Rock` or a bare `17`; the number's name is
/// used where nothing follows it.
fn genre(raw: &str) -> String {
    let inner = raw.strip_prefix('(').and_then(|r| r.split_once(')'));
    let (number, rest) = match inner {
        Some((n, rest)) => (n, rest.trim()),
        None => (raw, ""),
    };
    if !rest.is_empty() {
        return rest.to_string();
    }
    number
        .parse::<usize>()
        .ok()
        .and_then(|n| ID3V1_GENRES.get(n))
        .map_or_else(|| raw.to_string(), |g| (*g).to_string())
}

/// ID3v1's 80 numbered genres.
const ID3V1_GENRES: [&str; 80] = [
    "Blues",
    "Classic Rock",
    "Country",
    "Dance",
    "Disco",
    "Funk",
    "Grunge",
    "Hip-Hop",
    "Jazz",
    "Metal",
    "New Age",
    "Oldies",
    "Other",
    "Pop",
    "R&B",
    "Rap",
    "Reggae",
    "Rock",
    "Techno",
    "Industrial",
    "Alternative",
    "Ska",
    "Death Metal",
    "Pranks",
    "Soundtrack",
    "Euro-Techno",
    "Ambient",
    "Trip-Hop",
    "Vocal",
    "Jazz+Funk",
    "Fusion",
    "Trance",
    "Classical",
    "Instrumental",
    "Acid",
    "House",
    "Game",
    "Sound Clip",
    "Gospel",
    "Noise",
    "Alternative Rock",
    "Bass",
    "Soul",
    "Punk",
    "Space",
    "Meditative",
    "Instrumental Pop",
    "Instrumental Rock",
    "Ethnic",
    "Gothic",
    "Darkwave",
    "Techno-Industrial",
    "Electronic",
    "Pop-Folk",
    "Eurodance",
    "Dream",
    "Southern Rock",
    "Comedy",
    "Cult",
    "Gangsta",
    "Top 40",
    "Christian Rap",
    "Pop/Funk",
    "Jungle",
    "Native American",
    "Cabaret",
    "New Wave",
    "Psychedelic",
    "Rave",
    "Showtunes",
    "Trailer",
    "Lo-Fi",
    "Tribal",
    "Acid Punk",
    "Acid Jazz",
    "Polka",
    "Retro",
    "Musical",
    "Rock & Roll",
    "Hard Rock",
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::registry::PropertyId;
    use crate::value::PropertyValue;

    fn text(props: &PropertyMap, id: PropertyId) -> Option<&str> {
        match props.get(id) {
            Some(PropertyValue::Text(s)) => Some(s),
            _ => None,
        }
    }

    fn int(props: &PropertyMap, id: PropertyId) -> Option<i64> {
        match props.get(id) {
            Some(PropertyValue::Int(n)) => Some(*n),
            _ => None,
        }
    }

    /// An ID3v2.3 text frame: id, big-endian size, flags, ISO-8859-1 text.
    fn id3_frame(id: &[u8; 4], text: &str) -> Vec<u8> {
        let mut body = vec![0u8];
        body.extend_from_slice(text.as_bytes());
        let mut f = id.to_vec();
        f.extend_from_slice(&(body.len() as u32).to_be_bytes());
        f.extend_from_slice(&[0, 0]);
        f.extend(body);
        f
    }

    /// An MP3: an ID3v2.3 tag, then four silent MPEG-1 Layer III frames
    /// (128 kb/s, 44.1 kHz: 417 bytes each).
    fn mp3(frames: &[(&[u8; 4], &str)]) -> Vec<u8> {
        let tag: Vec<u8> = frames.iter().flat_map(|(id, t)| id3_frame(id, t)).collect();
        let n = tag.len() as u32;
        let size = [
            (n >> 21) as u8 & 0x7f,
            (n >> 14) as u8 & 0x7f,
            (n >> 7) as u8 & 0x7f,
            n as u8 & 0x7f,
        ];
        let mut out = b"ID3\x03\x00\x00".to_vec();
        out.extend_from_slice(&size);
        out.extend(tag);
        for _ in 0..4 {
            let mut frame = vec![0u8; 417];
            frame[..4].copy_from_slice(&[0xFF, 0xFB, 0x90, 0x00]);
            out.extend(frame);
        }
        out
    }

    /// A FLAC: STREAMINFO (44.1 kHz, stereo, 16-bit) and a Vorbis comment.
    fn flac(comments: &[&str]) -> Vec<u8> {
        let mut out = b"fLaC".to_vec();
        let mut info = vec![0x10, 0x00, 0x10, 0x00, 0, 0, 0, 0, 0, 0];
        let packed: u64 = (44_100u64 << 44) | (1u64 << 41) | (15u64 << 36);
        info.extend_from_slice(&packed.to_be_bytes());
        info.extend_from_slice(&[0u8; 16]);
        out.push(0x00);
        out.extend_from_slice(&(info.len() as u32).to_be_bytes()[1..]);
        out.extend(info);
        let mut vc = Vec::new();
        let vendor = b"freally test";
        vc.extend_from_slice(&(vendor.len() as u32).to_le_bytes());
        vc.extend_from_slice(vendor);
        vc.extend_from_slice(&(comments.len() as u32).to_le_bytes());
        for c in comments {
            vc.extend_from_slice(&(c.len() as u32).to_le_bytes());
            vc.extend_from_slice(c.as_bytes());
        }
        out.push(0x80 | 0x04);
        out.extend_from_slice(&(vc.len() as u32).to_be_bytes()[1..]);
        out.extend(vc);
        out.extend(flac_silent_frame());
        out
    }

    /// One FLAC frame: 192 samples at 44.1 kHz, two 16-bit channels, each a
    /// CONSTANT subframe of zero, with the header's CRC-8 and the frame's
    /// CRC-16, as a reader that syncs on the first frame wants.
    fn flac_silent_frame() -> Vec<u8> {
        fn crc8(bytes: &[u8]) -> u8 {
            bytes.iter().fold(0u8, |mut crc, b| {
                crc ^= b;
                for _ in 0..8 {
                    crc = if crc & 0x80 != 0 {
                        (crc << 1) ^ 0x07
                    } else {
                        crc << 1
                    };
                }
                crc
            })
        }
        fn crc16(bytes: &[u8]) -> u16 {
            bytes.iter().fold(0u16, |mut crc, b| {
                crc ^= u16::from(*b) << 8;
                for _ in 0..8 {
                    crc = if crc & 0x8000 != 0 {
                        (crc << 1) ^ 0x8005
                    } else {
                        crc << 1
                    };
                }
                crc
            })
        }
        let mut frame = vec![0xFF, 0xF8, 0x19, 0x18, 0x00];
        frame.push(crc8(&frame));
        frame.extend_from_slice(&[0, 0, 0, 0, 0, 0]);
        let crc = crc16(&frame);
        frame.extend_from_slice(&crc.to_be_bytes());
        frame
    }

    /// A WAV: PCM `fmt `, a RIFF `LIST INFO`, and a little silence.
    fn wav(info: &[(&[u8; 4], &str)]) -> Vec<u8> {
        let mut chunks = Vec::new();
        chunks.extend_from_slice(b"fmt ");
        chunks.extend_from_slice(&16u32.to_le_bytes());
        chunks.extend_from_slice(&1u16.to_le_bytes());
        chunks.extend_from_slice(&2u16.to_le_bytes());
        chunks.extend_from_slice(&44_100u32.to_le_bytes());
        chunks.extend_from_slice(&(44_100u32 * 4).to_le_bytes());
        chunks.extend_from_slice(&4u16.to_le_bytes());
        chunks.extend_from_slice(&16u16.to_le_bytes());
        let mut list = b"INFO".to_vec();
        for (id, value) in info {
            let mut v = value.as_bytes().to_vec();
            v.push(0);
            list.extend_from_slice(*id);
            list.extend_from_slice(&(v.len() as u32).to_le_bytes());
            if v.len() % 2 == 1 {
                v.push(0);
            }
            list.extend(v);
        }
        chunks.extend_from_slice(b"LIST");
        chunks.extend_from_slice(&(list.len() as u32).to_le_bytes());
        chunks.extend(list);
        chunks.extend_from_slice(b"data");
        chunks.extend_from_slice(&64u32.to_le_bytes());
        chunks.extend_from_slice(&[0u8; 64]);
        let mut out = b"RIFF".to_vec();
        out.extend_from_slice(&((chunks.len() + 4) as u32).to_le_bytes());
        out.extend_from_slice(b"WAVE");
        out.extend(chunks);
        out
    }

    fn written(name: &str, bytes: &[u8]) -> (tempfile::TempDir, std::path::PathBuf) {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(name);
        std::fs::write(&path, bytes).unwrap();
        (dir, path)
    }

    #[test]
    fn an_mp3_answers_from_its_id3_tag() {
        let (_dir, path) = written(
            "song.mp3",
            &mp3(&[
                (b"TPE1", "Ada Lovelace"),
                (b"TPE2", "The Engines"),
                (b"TALB", "Analytical"),
                (b"TIT2", "Note G"),
                (b"TCON", "(17)"),
                (b"TYER", "1843"),
                (b"TRCK", "7/12"),
                (b"TCOM", "Charles Babbage"),
            ]),
        );
        let props = extract(&path, &ExtractOpts::default()).unwrap();
        assert_eq!(text(&props, PropertyId::Artist), Some("Ada Lovelace"));
        assert_eq!(text(&props, PropertyId::AlbumArtist), Some("The Engines"));
        assert_eq!(text(&props, PropertyId::Album), Some("Analytical"));
        assert_eq!(text(&props, PropertyId::Title), Some("Note G"));
        // ID3v1's numbered genres, as ID3v2 still writes them: 17 is Rock.
        assert_eq!(text(&props, PropertyId::Genre), Some("Rock"));
        assert_eq!(int(&props, PropertyId::Year), Some(1843));
        assert_eq!(int(&props, PropertyId::Track), Some(7));
        assert_eq!(text(&props, PropertyId::Composer), Some("Charles Babbage"));
    }

    #[test]
    fn a_flac_answers_from_its_vorbis_comment() {
        let (_dir, path) = written(
            "song.flac",
            &flac(&[
                "ARTIST=Ada Lovelace",
                "ALBUM=Analytical",
                "TITLE=Note G",
                "GENRE=Electronic",
                "DATE=1843-07-10",
                "TRACKNUMBER=03",
            ]),
        );
        let props = extract(&path, &ExtractOpts::default()).unwrap();
        assert_eq!(text(&props, PropertyId::Artist), Some("Ada Lovelace"));
        assert_eq!(text(&props, PropertyId::Album), Some("Analytical"));
        assert_eq!(text(&props, PropertyId::Title), Some("Note G"));
        assert_eq!(text(&props, PropertyId::Genre), Some("Electronic"));
        assert_eq!(int(&props, PropertyId::Year), Some(1843));
        assert_eq!(int(&props, PropertyId::Track), Some(3));
    }

    #[test]
    fn a_wav_answers_from_its_info_list() {
        let (_dir, path) = written(
            "take.wav",
            &wav(&[
                (b"IART", "Ada Lovelace"),
                (b"INAM", "Note G"),
                (b"IPRD", "Analytical"),
                (b"IGNR", "Ambient"),
            ]),
        );
        let props = extract(&path, &ExtractOpts::default()).unwrap();
        assert_eq!(text(&props, PropertyId::Artist), Some("Ada Lovelace"));
        assert_eq!(text(&props, PropertyId::Title), Some("Note G"));
        assert_eq!(text(&props, PropertyId::Album), Some("Analytical"));
        assert_eq!(text(&props, PropertyId::Genre), Some("Ambient"));
    }

    /// `length:` falls back to `duration`, so a song's length is known from
    /// its header, as a video's is, without decoding it: a long file
    /// answers before the audio lens has measured it, or when it gives up.
    #[test]
    fn a_wav_knows_its_length_from_its_header() {
        let mut bytes = wav(&[]);
        // Two seconds of 16-bit stereo at 44.1 kHz in place of the silence.
        let data = 44_100 * 4 * 2;
        let at = bytes.windows(4).position(|w| w == b"data").unwrap();
        bytes.truncate(at);
        bytes.extend_from_slice(b"data");
        bytes.extend_from_slice(&(data as u32).to_le_bytes());
        bytes.resize(bytes.len() + data, 0);
        let riff = (bytes.len() - 8) as u32;
        bytes[4..8].copy_from_slice(&riff.to_le_bytes());
        let (_dir, path) = written("two-seconds.wav", &bytes);
        let props = extract(&path, &ExtractOpts::default()).unwrap();
        match props.get(PropertyId::Duration) {
            Some(PropertyValue::Float(s)) => assert!((s - 2.0).abs() < 1e-6, "{s}"),
            other => panic!("no duration: {other:?}"),
        }
        // TASK-036A: `bit-depth:` answers for audio too, from the same read.
        assert_eq!(int(&props, PropertyId::BitDepth), Some(16));
    }

    /// A WAV with `extra` chunks appended after its `data`, where samplers
    /// usually write `smpl` (Build 6, TASK-036B).
    fn wav_with(extra: &[(&[u8; 4], Vec<u8>)]) -> Vec<u8> {
        let mut bytes = wav(&[]);
        for (id, body) in extra {
            bytes.extend_from_slice(*id);
            bytes.extend_from_slice(&(body.len() as u32).to_le_bytes());
            bytes.extend_from_slice(body);
            if body.len() % 2 == 1 {
                bytes.push(0);
            }
        }
        let riff = (bytes.len() - 8) as u32;
        bytes[4..8].copy_from_slice(&riff.to_le_bytes());
        bytes
    }

    /// `smpl`: nine u32 fields (the MIDI unity note fourth, the loop count
    /// eighth), then 24 bytes per loop.
    fn smpl(unity_note: u32, loops: u32) -> Vec<u8> {
        let mut b = Vec::new();
        for field in [0, 0, 22_675, unity_note, 0, 0, 0, loops, 0] {
            b.extend_from_slice(&u32::to_le_bytes(field));
        }
        b.resize(b.len() + 24 * loops as usize, 0);
        b
    }

    /// `acid`: flags, root note, two unknowns, beats, meter, tempo.
    fn acid(one_shot: bool, root: u16, beats: u32, tempo: f32) -> Vec<u8> {
        let mut b = Vec::new();
        let flags: u32 = u32::from(one_shot) | 0x02;
        b.extend_from_slice(&flags.to_le_bytes());
        b.extend_from_slice(&root.to_le_bytes());
        b.extend_from_slice(&0u16.to_le_bytes());
        b.extend_from_slice(&0f32.to_le_bytes());
        b.extend_from_slice(&beats.to_le_bytes());
        b.extend_from_slice(&4u16.to_le_bytes());
        b.extend_from_slice(&4u16.to_le_bytes());
        b.extend_from_slice(&tempo.to_le_bytes());
        b
    }

    fn boolean(props: &PropertyMap, id: PropertyId) -> Option<bool> {
        match props.get(id) {
            Some(PropertyValue::Bool(b)) => Some(*b),
            _ => None,
        }
    }

    #[test]
    fn a_looped_sample_says_so_and_names_its_root_note() {
        let (_dir, path) = written("pad-loop.wav", &wav_with(&[(b"smpl", smpl(60, 1))]));
        let props = extract(&path, &ExtractOpts::default()).unwrap();
        assert_eq!(boolean(&props, PropertyId::Loop), Some(true));
        assert_eq!(text(&props, PropertyId::RootNote), Some("C4"));
    }

    #[test]
    fn an_acid_one_shot_gives_its_tempo_and_beats() {
        let (_dir, path) = written(
            "kick-one-shot.wav",
            &wav_with(&[(b"acid", acid(true, 61, 4, 120.0))]),
        );
        let props = extract(&path, &ExtractOpts::default()).unwrap();
        assert_eq!(boolean(&props, PropertyId::Loop), Some(false));
        assert_eq!(text(&props, PropertyId::RootNote), Some("C#4"));
        assert_eq!(int(&props, PropertyId::Beats), Some(4));
        match props.get(PropertyId::Tempo) {
            Some(PropertyValue::Float(t)) => assert!((t - 120.0).abs() < 1e-6, "{t}"),
            other => panic!("no tempo: {other:?}"),
        }
    }

    #[test]
    fn a_plain_wav_says_nothing_about_looping() {
        let (_dir, path) = written("plain.wav", &wav(&[]));
        let props = extract(&path, &ExtractOpts::default()).unwrap();
        assert_eq!(props.get(PropertyId::Loop), None);
        assert_eq!(props.get(PropertyId::RootNote), None);
    }

    #[test]
    fn an_untagged_or_broken_file_says_nothing_rather_than_failing() {
        let (_dir, bare) = written("bare.wav", &wav(&[]));
        let props = extract(&bare, &ExtractOpts::default()).unwrap();
        assert_eq!(props.get(PropertyId::Artist), None);
        let (_dir2, junk) = written("junk.mp3", b"not audio at all");
        assert!(super::super::extract(&junk).unwrap().is_empty());
    }
}
