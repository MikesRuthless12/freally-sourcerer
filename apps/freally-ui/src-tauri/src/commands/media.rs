//! SRC-M18 — inline media playback for the preview pane.
//!
//! Two commands: the waveform envelope plus the technical badges for an
//! audio file, and the bytes themselves for the `<audio>` / `<video>`
//! element to play.
//!
//! ## Why the bytes go through IPC instead of the asset protocol
//!
//! Tauri's asset protocol is the conventional way to feed a media
//! element, and it was rejected here. Enabling it means declaring a
//! filesystem scope the *webview* may read directly, and any scope wide
//! enough to cover "wherever the user's media happens to live" is wide
//! enough to undo the [`KnownPaths`] gate the rest of this surface is
//! built on — the property that a compromised frontend dependency
//! cannot ask for a file the daemon never returned. Routing the bytes
//! through a command keeps every read behind the same check as every
//! other file operation.
//!
//! The cost is that playback is buffered rather than streamed, so there
//! is a size ceiling. That is stated in the UI rather than hidden: past
//! the cap the pane offers to open the file in the system player.

use serde::Serialize;
use tauri::State;

use super::known_paths::{KnownPaths, Provenance};

/// Largest file served inline.
///
/// The whole file lands in the webview's memory, so this is a real
/// budget rather than a formality: a 4K video would be gigabytes. 192 MB
/// comfortably covers an hour of lossless audio and short video clips,
/// which is what a preview pane is for.
pub const MAX_INLINE_BYTES: u64 = 192 * 1024 * 1024;

/// Waveform resolution. The canvas is a few hundred CSS pixels wide;
/// 800 buckets survives a 2× device-pixel-ratio display with headroom
/// and still costs about 3 KB on the wire.
const WAVEFORM_BUCKETS: usize = 800;

/// How long the preview's waveform may decode before it gives up (Build 5.9's review). A hover
/// rests on a long film as readily as on a sample: without a budget the whole of its sound track
/// was decoded, every time, and nothing stopped it once the pointer moved on. Past the budget the
/// page draws no waveform and the sound still plays.
const WAVEFORM_TIME_BUDGET: std::time::Duration = std::time::Duration::from_secs(10);

/// The waveform and the badges from one decode, given up after `budget`.
fn decode(
    path: &std::path::Path,
    budget: std::time::Duration,
) -> Result<(freally_audio::AudioAttributes, freally_audio::WaveEnvelope), freally_audio::AudioError>
{
    freally_audio::analyze_with_envelope(
        path,
        WAVEFORM_BUCKETS,
        freally_audio::AnalysisOpts::with_time_budget(budget),
    )
}

#[derive(Debug, Serialize)]
pub struct Waveform {
    /// Peak amplitude per bucket, each `0.0..=1.0`.
    pub peaks: Vec<f32>,
    /// THE FLEET DISPLAY — the waveform drawn in depth, not as an outline.
    /// Each bucket's highest sample and its lowest, `-1.0..=1.0` (signed:
    /// a slow wave's bucket lies wholly on one side of the centre), and
    /// its loudness, the RMS of every sample in it, `0.0..=1.0`. The same
    /// length as `peaks`, from the same single decode.
    pub highs: Vec<f32>,
    pub lows: Vec<f32>,
    pub body: Vec<f32>,
    pub duration_ms: u64,
    pub codec: String,
    pub sample_rate: u32,
    pub channels: u16,
    /// Integrated loudness. `None` when the measurement came back
    /// non-finite — a clip shorter than one gating block has no
    /// meaningful integrated value, and rendering `-inf LUFS` as a badge
    /// would be worse than rendering nothing.
    pub lufs_integrated: Option<f32>,
}

#[tauri::command]
pub async fn media_waveform(
    path: String,
    known: State<'_, KnownPaths>,
) -> Result<Waveform, String> {
    // Daemon-attested, not the frontend-asserted read level: this hands
    // the *complete* contents of a named file to the webview, and
    // `files_whitelist_user_chosen` lets the webview mint
    // `FrontendAsserted` for any string it likes. `content_view` and
    // `copy_file_contents` — the other two commands that return file
    // contents — already demand this level, for this reason.
    known.verify(&path, Provenance::QueryHit)?;
    let p = std::path::PathBuf::from(&path);
    // Decoding is CPU-bound and can run for seconds on a long file;
    // holding the async runtime's worker for that would stall every
    // other command.
    let (attrs, envelope) = tokio::task::spawn_blocking(move || decode(&p, WAVEFORM_TIME_BUDGET))
        .await
        .map_err(|e| format!("waveform task failed: {e}"))?
        .map_err(|e| e.to_string())?;

    Ok(Waveform {
        peaks: envelope.peaks,
        highs: envelope.highs,
        lows: envelope.lows,
        body: envelope.body,
        duration_ms: attrs.duration_ns / 1_000_000,
        codec: attrs.codec.to_string(),
        sample_rate: attrs.sample_rate,
        channels: attrs.channels,
        lufs_integrated: attrs
            .lufs_integrated
            .is_finite()
            .then_some(attrs.lufs_integrated),
    })
}

/// The file's bytes, for a media element to play.
///
/// Returns a raw byte response rather than a base64 data URL: base64
/// inflates the payload by a third and costs a full re-encode on both
/// sides of the bridge for a file that can be a hundred megabytes.
#[tauri::command]
pub async fn media_bytes(
    path: String,
    known: State<'_, KnownPaths>,
) -> Result<tauri::ipc::Response, String> {
    // Daemon-attested, not the frontend-asserted read level: this hands
    // the *complete* contents of a named file to the webview, and
    // `files_whitelist_user_chosen` lets the webview mint
    // `FrontendAsserted` for any string it likes. `content_view` and
    // `copy_file_contents` — the other two commands that return file
    // contents — already demand this level, for this reason.
    known.verify(&path, Provenance::QueryHit)?;
    let p = std::path::PathBuf::from(&path);

    // Check the size before reading, not after: `read` on an oversized
    // file would allocate the whole thing first and only then let us
    // refuse it.
    let len = tokio::fs::metadata(&p)
        .await
        .map_err(|e| e.to_string())?
        .len();
    if len > MAX_INLINE_BYTES {
        return Err(format!(
            "file is {len} bytes; inline playback is capped at {MAX_INLINE_BYTES}"
        ));
    }

    // A whole read, or a whole decode: off the async workers.
    let bytes = tokio::task::spawn_blocking(move || playable_bytes(&p))
        .await
        .map_err(|e| e.to_string())??;
    Ok(tauri::ipc::Response::new(bytes))
}

/// What the webview is handed to play: the file's bytes, or, for a sound it cannot play itself
/// (AIFF), the sound decoded as a WAV.
fn playable_bytes(path: &std::path::Path) -> Result<Vec<u8>, String> {
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
    if freally_audio::playable::needs_wav(ext) {
        return freally_audio::playable::decode_to_wav(path, MAX_INLINE_BYTES)
            .map_err(|e| e.to_string());
    }
    std::fs::read(path).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_inline_cap_is_a_real_budget_not_a_formality() {
        // Guards against someone "simplifying" this to a token value:
        // the whole file lands in webview memory, so the number has to
        // stay in a range a renderer can actually hold.
        //
        // `const` blocks, so a bad value fails the build rather than
        // waiting for someone to run the tests.
        const { assert!(MAX_INLINE_BYTES >= 64 * 1024 * 1024) };
        const { assert!(MAX_INLINE_BYTES <= 512 * 1024 * 1024) };
    }

    /// The owner, 2026-11-18: the hover preview plays "any sound file". An AIFF (a sample pack's
    /// staple) is decoded to a WAV the webview can play; a sound it plays itself goes as it is.
    #[test]
    fn an_aiff_is_handed_over_decoded_and_a_wav_as_it_is() {
        let dir = tempfile::tempdir().unwrap();
        let wav = dir.path().join("hit.wav");
        std::fs::write(&wav, b"not even a sound").unwrap();
        assert_eq!(
            playable_bytes(&wav).unwrap(),
            b"not even a sound",
            "as it is"
        );
        // Not a sound either: handed as it is, the page would get its bytes; decoded, it fails.
        let aiff = dir.path().join("hit.aiff");
        std::fs::write(&aiff, b"FORM\0\0\0\x04AIFF").unwrap();
        assert!(
            playable_bytes(&aiff).is_err(),
            "an AIFF goes through the decoder"
        );
    }

    /// A WAV of silence, 16-bit PCM.
    fn silent_wav(rate: u32, channels: u16, secs: u32) -> Vec<u8> {
        let data = rate * u32::from(channels) * 2 * secs;
        let mut wav = Vec::with_capacity(44 + data as usize);
        wav.extend_from_slice(b"RIFF");
        wav.extend_from_slice(&(36 + data).to_le_bytes());
        wav.extend_from_slice(b"WAVEfmt ");
        wav.extend_from_slice(&16u32.to_le_bytes());
        wav.extend_from_slice(&1u16.to_le_bytes()); // PCM
        wav.extend_from_slice(&channels.to_le_bytes());
        wav.extend_from_slice(&rate.to_le_bytes());
        wav.extend_from_slice(&(rate * u32::from(channels) * 2).to_le_bytes());
        wav.extend_from_slice(&(channels * 2).to_le_bytes());
        wav.extend_from_slice(&16u16.to_le_bytes());
        wav.extend_from_slice(b"data");
        wav.extend_from_slice(&data.to_le_bytes());
        wav.resize(44 + data as usize, 0);
        wav
    }

    /// Build 5.9's review: the preview's decode keeps a time budget, so a long track or film
    /// is given up rather than decoded whole (the page then draws no waveform; the sound still
    /// plays). A minute of sound given 100 ms is `Cancelled`.
    #[test]
    fn the_waveform_gives_up_past_its_time_budget() {
        let dir = tempfile::tempdir().unwrap();
        let long = dir.path().join("long.wav");
        std::fs::write(&long, silent_wav(44_100, 2, 60)).unwrap();
        let err = decode(&long, std::time::Duration::from_millis(100)).unwrap_err();
        assert!(
            matches!(err, freally_audio::AudioError::Cancelled),
            "expected Cancelled, got {err:?}"
        );
    }

    /// The page's `Waveform` (`src/lib/ipc/media.ts`) reads these names:
    /// the band's two lists and the loudness, beside the peaks.
    #[test]
    fn the_waveform_carries_the_band_and_the_loudness_by_name() {
        let wire = serde_json::to_value(Waveform {
            peaks: vec![0.7],
            highs: vec![0.5],
            lows: vec![-0.7],
            body: vec![0.4],
            duration_ms: 1_000,
            codec: "flac".into(),
            sample_rate: 44_100,
            channels: 2,
            lufs_integrated: None,
        })
        .unwrap();
        for (name, value) in [
            ("peaks", 0.7),
            ("highs", 0.5),
            ("lows", -0.7),
            ("body", 0.4),
        ] {
            let got = wire[name][0].as_f64().unwrap_or(f64::NAN);
            assert!((got - value).abs() < 1e-6, "{name}: {got}");
        }
    }

    #[test]
    fn waveform_resolution_fits_a_hidpi_canvas() {
        const { assert!(WAVEFORM_BUCKETS >= 400) };
        const { assert!(WAVEFORM_BUCKETS <= freally_audio::peaks::MAX_BUCKETS) };
    }
}
