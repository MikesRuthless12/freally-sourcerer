//! A sound the webview cannot play from its own bytes, as a WAV it can (the owner, 2026-11-18, of
//! the hover preview: "it should be able to preview samples/mp3's (any sound file)"). AIFF is a
//! sample pack's staple, and Chromium (WebView2, and so the preview pane and the hover preview) has
//! no decoder for it; symphonia has.

use std::fs::File;
use std::path::Path;

use symphonia::core::audio::SampleBuffer;
use symphonia::core::codecs::{CODEC_TYPE_NULL, DecoderOptions};
use symphonia::core::errors::Error as SymphoniaError;
use symphonia::core::formats::FormatOptions;
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;
use symphonia::core::probe::Hint;

use crate::AudioError;

/// Extensions the webview cannot play itself and symphonia decodes, case aside.
pub const NEEDS_WAV: &[&str] = &["aif", "aiff", "aifc"];

/// Whether a sound with this extension is handed to the webview as a WAV.
pub fn needs_wav(ext: &str) -> bool {
    NEEDS_WAV.iter().any(|e| e.eq_ignore_ascii_case(ext))
}

/// The whole of `path` decoded and written as a 16-bit PCM WAV, refused past `max_bytes`.
pub fn decode_to_wav(path: &Path, max_bytes: u64) -> Result<Vec<u8>, AudioError> {
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
    let file = File::open(path).map_err(|e| AudioError::io(path, e))?;
    let mut hint = Hint::new();
    hint.with_extension(ext);
    let probed = symphonia::default::get_probe()
        .format(
            &hint,
            MediaSourceStream::new(Box::new(file), Default::default()),
            &FormatOptions::default(),
            &MetadataOptions::default(),
        )
        .map_err(|e| AudioError::Probe {
            path: path.to_path_buf(),
            reason: e.to_string(),
        })?;
    let mut format = probed.format;
    let track = format
        .tracks()
        .iter()
        .find(|t| t.codec_params.codec != CODEC_TYPE_NULL)
        .ok_or_else(|| AudioError::Unsupported("no decodable audio track".into()))?
        .clone();
    let rate = track
        .codec_params
        .sample_rate
        .ok_or_else(|| AudioError::Unsupported("track missing sample_rate".into()))?;
    let channels = track
        .codec_params
        .channels
        .map(|c| c.count() as u16)
        .filter(|&c| (1..=64).contains(&c))
        .ok_or_else(|| AudioError::Unsupported("track's channels unknown or past 64".into()))?;
    let mut decoder = symphonia::default::get_codecs()
        .make(&track.codec_params, &DecoderOptions::default())
        .map_err(|e| AudioError::Decode {
            packet: 0,
            reason: e.to_string(),
        })?;

    // A rate a WAV header cannot hold is refused: the byte rate overflowed
    // u32, a panic in a debug build and a wrong header in a release one
    // (Gemini's review, B-27).
    let byte_rate = rate
        .checked_mul(u32::from(channels) * 2)
        .filter(|_| rate > 0)
        .ok_or_else(|| AudioError::Unsupported(format!("sample rate {rate} past a WAV's")))?;
    // A WAV says its lengths in u32: past that it would lie about them.
    let max_bytes = max_bytes.min(u64::from(u32::MAX) - 8);

    // The header first, its two lengths filled in at the end.
    let mut wav = Vec::with_capacity(44);
    wav.extend_from_slice(b"RIFF\0\0\0\0WAVEfmt ");
    wav.extend_from_slice(&16u32.to_le_bytes());
    wav.extend_from_slice(&1u16.to_le_bytes()); // PCM
    wav.extend_from_slice(&channels.to_le_bytes());
    wav.extend_from_slice(&rate.to_le_bytes());
    wav.extend_from_slice(&byte_rate.to_le_bytes());
    wav.extend_from_slice(&(channels * 2).to_le_bytes());
    wav.extend_from_slice(&16u16.to_le_bytes());
    wav.extend_from_slice(b"data\0\0\0\0");

    let mut samples: Option<SampleBuffer<i16>> = None;
    let mut packet_idx = 0usize;
    // Damaged packets in a row before the file is given up on.
    const DAMAGED_IN_A_ROW: usize = 1_000;
    let mut damaged = 0usize;
    loop {
        let packet = match format.next_packet() {
            Ok(p) => p,
            Err(SymphoniaError::IoError(e)) if e.kind() == std::io::ErrorKind::UnexpectedEof => {
                break;
            }
            Err(e) => {
                return Err(AudioError::Decode {
                    packet: packet_idx,
                    reason: e.to_string(),
                });
            }
        };
        packet_idx += 1;
        if packet.track_id() != track.id {
            continue;
        }
        match decoder.decode(&packet) {
            Ok(decoded) => {
                damaged = 0;
                let buf = samples.get_or_insert_with(|| {
                    SampleBuffer::<i16>::new(decoded.capacity() as u64, *decoded.spec())
                });
                buf.copy_interleaved_ref(decoded);
                if (wav.len() + buf.samples().len() * 2) as u64 > max_bytes {
                    return Err(AudioError::Unsupported(format!(
                        "decoded, it is past {max_bytes} bytes"
                    )));
                }
                for s in buf.samples() {
                    wav.extend_from_slice(&s.to_le_bytes());
                }
            }
            // A damaged packet is skipped, as the analysis skips it, but not
            // without end (B-27).
            Err(SymphoniaError::DecodeError(e)) => {
                damaged += 1;
                if damaged >= DAMAGED_IN_A_ROW {
                    return Err(AudioError::Decode {
                        packet: packet_idx,
                        reason: format!("{damaged} damaged packets in a row: {e}"),
                    });
                }
            }
            // The stream changed under the decoder: it starts afresh (B-27).
            Err(SymphoniaError::ResetRequired) => decoder.reset(),
            Err(e) => {
                return Err(AudioError::Decode {
                    packet: packet_idx,
                    reason: e.to_string(),
                });
            }
        }
    }
    // Within u32: `max_bytes` was held under it above.
    let data = u32::try_from(wav.len() - 44).unwrap_or(u32::MAX - 36);
    wav[4..8].copy_from_slice(&(data + 36).to_le_bytes());
    wav[40..44].copy_from_slice(&data.to_le_bytes());
    Ok(wav)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    /// A 16-bit big-endian AIFF, as a sampler writes one.
    fn aiff(rate: u32, channels: u16, samples: &[i16]) -> Vec<u8> {
        // The sample rate as an 80-bit extended float: sign and exponent, then a 64-bit mantissa.
        let exp = 31 - rate.leading_zeros();
        let mut rate80 = Vec::with_capacity(10);
        rate80.extend_from_slice(&((16383 + exp) as u16).to_be_bytes());
        rate80.extend_from_slice(&((rate as u64) << (63 - exp)).to_be_bytes());
        let frames = (samples.len() / channels as usize) as u32;
        let mut comm = Vec::new();
        comm.extend_from_slice(&channels.to_be_bytes());
        comm.extend_from_slice(&frames.to_be_bytes());
        comm.extend_from_slice(&16u16.to_be_bytes());
        comm.extend_from_slice(&rate80);
        let mut ssnd = vec![0u8; 8];
        for s in samples {
            ssnd.extend_from_slice(&s.to_be_bytes());
        }
        let mut body = b"AIFF".to_vec();
        for (id, data) in [(b"COMM", comm), (b"SSND", ssnd)] {
            body.extend_from_slice(id);
            body.extend_from_slice(&(data.len() as u32).to_be_bytes());
            body.extend_from_slice(&data);
        }
        let mut out = b"FORM".to_vec();
        out.extend_from_slice(&(body.len() as u32).to_be_bytes());
        out.extend_from_slice(&body);
        out
    }

    fn ramp(frames: usize, channels: u16) -> Vec<i16> {
        (0..frames * channels as usize)
            .map(|i| ((i as i32 * 37) % 20_000 - 10_000) as i16)
            .collect()
    }

    #[test]
    fn the_aiff_family_is_the_one_handed_over_as_wav() {
        assert!(needs_wav("aiff") && needs_wav("AIF") && needs_wav("aifc"));
        assert!(!needs_wav("wav") && !needs_wav("mp3") && !needs_wav("flac"));
    }

    #[test]
    fn an_aiff_sample_is_measured() {
        let dir = tempdir().unwrap();
        let p = dir.path().join("kick.aiff");
        std::fs::write(&p, aiff(44_100, 2, &ramp(22_050, 2))).unwrap();
        let attrs = crate::analyze_file(&p).expect("an AIFF is decoded");
        assert_eq!(attrs.sample_rate, 44_100);
        assert_eq!(attrs.channels, 2);
        let ms = attrs.duration_ns / 1_000_000;
        assert!((ms as i64 - 500).abs() <= 2, "{ms} ms");
    }

    #[test]
    fn an_aiff_sample_becomes_the_same_sound_as_a_wav() {
        let dir = tempdir().unwrap();
        let p = dir.path().join("pad.aif");
        let samples = ramp(4_800, 2);
        std::fs::write(&p, aiff(48_000, 2, &samples)).unwrap();
        let wav = decode_to_wav(&p, 1 << 20).expect("decoded");
        assert_eq!(&wav[0..4], b"RIFF");
        assert_eq!(&wav[8..16], b"WAVEfmt ");
        assert_eq!(u16::from_le_bytes([wav[20], wav[21]]), 1, "PCM");
        assert_eq!(u16::from_le_bytes([wav[22], wav[23]]), 2, "channels");
        assert_eq!(
            u32::from_le_bytes([wav[24], wav[25], wav[26], wav[27]]),
            48_000
        );
        assert_eq!(u16::from_le_bytes([wav[34], wav[35]]), 16, "bits");
        assert_eq!(&wav[36..40], b"data");
        let data = u32::from_le_bytes([wav[40], wav[41], wav[42], wav[43]]) as usize;
        assert_eq!(data, samples.len() * 2);
        assert_eq!(wav.len(), 44 + data);
        let back: Vec<i16> = wav[44..]
            .chunks_exact(2)
            .map(|b| i16::from_le_bytes([b[0], b[1]]))
            .collect();
        assert_eq!(back, samples, "sample for sample");
    }

    /// B-27 (Gemini, 2026-12-01): a header with a sample rate near u32::MAX
    /// overflowed the byte rate (`rate × channels × 2`), a panic in a debug
    /// build and a wrong header in a release one. It is refused.
    #[test]
    fn a_sample_rate_past_what_a_wav_can_say_is_refused() {
        let dir = tempdir().unwrap();
        let p = dir.path().join("odd.aif");
        std::fs::write(&p, aiff(u32::MAX, 2, &ramp(64, 2))).unwrap();
        assert!(decode_to_wav(&p, 1 << 20).is_err());
    }

    #[test]
    fn a_sound_that_would_make_too_big_a_wav_is_refused() {
        let dir = tempdir().unwrap();
        let p = dir.path().join("long.aiff");
        std::fs::write(&p, aiff(44_100, 2, &ramp(44_100, 2))).unwrap();
        assert!(decode_to_wav(&p, 1_000).is_err());
    }
}
