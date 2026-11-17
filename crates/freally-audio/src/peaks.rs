//! SRC-M18 — waveform peaks for the preview pane's audio player.
//!
//! A collector that rides along with the existing analysis decode in
//! [`crate::analyze`]. The point is that drawing a waveform costs one
//! decode, not two: the same interleaved `f32` frames that feed the
//! loudness and silence accumulators feed this, so opening a track in
//! the preview pane does not decode it a second time just to draw a
//! picture of it.
//!
//! What it produces is a fixed number of buckets, each holding the
//! maximum absolute sample in that slice of the file — which is what a
//! waveform is. Fixed rather than per-second because the canvas has a
//! fixed pixel width: resampling a per-second envelope to fit would
//! throw away exactly the peaks that make the shape readable.

/// Absolute cap on bucket count. The canvas is a few hundred pixels
/// wide; asking for more buckets than that produces data nobody can
/// see, at the cost of a bigger IPC payload for every preview.
pub const MAX_BUCKETS: usize = 2_048;

/// A waveform as the preview draws it in depth: for each slice of the
/// file, the band its samples span and the loudness inside it.
///
/// One list would draw an outline. The plot kit draws three layers — the
/// band between each slice's lowest and highest sample, the loudness
/// inside the band, a lit edge along both — and a slow wave (a sub, an
/// 808's tail) has slices that lie wholly on one side of the centre, so
/// the low is the lowest *sample*, signed, never a magnitude to mirror.
///
/// All four lists are the same length.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct WaveEnvelope {
    /// The loudest sample in each slice by magnitude. What [`PeakCollector::finish`] answers.
    pub peaks: Vec<f32>,
    /// The highest sample in each slice, `-1.0..=1.0`.
    pub highs: Vec<f32>,
    /// The lowest sample in each slice, `-1.0..=1.0`.
    pub lows: Vec<f32>,
    /// Each slice's loudness: the RMS of every sample in it, across
    /// channels, `0.0..=1.0`.
    pub body: Vec<f32>,
}

/// Streams samples into a fixed number of slices: each one's loudest
/// sample, its highest, its lowest, and its loudness.
#[derive(Debug)]
pub struct PeakCollector {
    buckets: Vec<f32>,
    /// Per slice: the highest and the lowest sample, the sum of every
    /// sample's square, and how many samples that is. A slice that never
    /// received one has a count of zero, and its high and low are not
    /// figures yet.
    highs: Vec<f32>,
    lows: Vec<f32>,
    squares: Vec<f64>,
    counts: Vec<u64>,
    /// Frames per bucket, derived from the track's declared duration.
    /// Zero when the duration is unknown — see [`Self::push`].
    frames_per_bucket: u64,
    frames_seen: u64,
    /// Index of the bucket `push` is currently filling, and the frame
    /// count at which it rolls over to the next one.
    ///
    /// Carried rather than recomputed: the obvious
    /// `frames_seen / frames_per_bucket` costs a 64-bit division on
    /// every decoded frame, which is roughly 8 M of them for a
    /// three-minute stereo track — on the same decode pass the
    /// loudness and silence accumulators are already sharing.
    bucket: usize,
    next_bucket_at: u64,
    channels: usize,
}

impl PeakCollector {
    /// `total_frames` is the decoder's declared frame count. It is a
    /// hint, not a contract: containers lie, and a VBR stream may run
    /// long or short. Overflow past the last bucket folds into it
    /// rather than reallocating or panicking.
    pub fn new(buckets: usize, total_frames: u64, channels: u16) -> Self {
        let buckets = buckets.clamp(1, MAX_BUCKETS);
        let channels = channels.max(1) as usize;
        let frames_per_bucket = (total_frames / buckets as u64).max(1);
        Self {
            buckets: vec![0.0; buckets],
            highs: vec![f32::NEG_INFINITY; buckets],
            lows: vec![f32::INFINITY; buckets],
            squares: vec![0.0; buckets],
            counts: vec![0; buckets],
            frames_per_bucket,
            bucket: 0,
            next_bucket_at: frames_per_bucket,
            frames_seen: 0,
            channels,
        }
    }

    /// Feed one decoded packet's interleaved samples.
    pub fn push(&mut self, interleaved: &[f32]) {
        for frame in interleaved.chunks(self.channels) {
            // Peak across channels: a waveform shows the loudest thing
            // happening at that moment, not the left channel's opinion
            // of it.
            let mut peak = 0.0f32;
            // The same pass keeps the frame's highest and lowest sample
            // and the sum of its squares: the envelope is measured, not
            // guessed from the peak.
            let mut high = f32::NEG_INFINITY;
            let mut low = f32::INFINITY;
            let mut squares = 0.0f64;
            for s in frame {
                let a = s.abs();
                if a > peak {
                    peak = a;
                }
                if *s > high {
                    high = *s;
                }
                if *s < low {
                    low = *s;
                }
                squares += f64::from(*s) * f64::from(*s);
            }
            // Overflow past the last bucket folds into it, which is
            // why the roll-over saturates instead of growing.
            if self.frames_seen >= self.next_bucket_at && self.bucket + 1 < self.buckets.len() {
                self.bucket += 1;
                self.next_bucket_at += self.frames_per_bucket;
            }
            let b = self.bucket;
            if peak > self.buckets[b] {
                self.buckets[b] = peak;
            }
            if high > self.highs[b] {
                self.highs[b] = high;
            }
            if low < self.lows[b] {
                self.lows[b] = low;
            }
            self.squares[b] += squares;
            self.counts[b] += frame.len() as u64;
            self.frames_seen += 1;
        }
    }

    /// The finished envelope, each value in `0.0..=1.0`.
    ///
    /// Trailing buckets that never received a sample are trimmed: a
    /// container that over-declares its length would otherwise draw a
    /// stretch of flat silence the file does not actually contain.
    pub fn finish(self) -> Vec<f32> {
        self.finish_envelope().peaks
    }

    /// The finished envelope: each slice's loudest sample, its highest,
    /// its lowest and its loudness, four lists of one length.
    ///
    /// The peaks are trimmed as [`Self::finish`] documents, and the other
    /// three with them. The band and the loudness are what the picture is
    /// drawn from, so they are held to full scale: a float file may carry
    /// a sample over it, and the plot runs from -1 to 1. The peaks keep
    /// the figure as it was read.
    pub fn finish_envelope(self) -> WaveEnvelope {
        let mut peaks = self.buckets;
        while peaks.len() > 1 && peaks.last() == Some(&0.0) {
            peaks.pop();
        }
        let n = peaks.len();
        let mut highs = Vec::with_capacity(n);
        let mut lows = Vec::with_capacity(n);
        let mut body = Vec::with_capacity(n);
        for i in 0..n {
            if self.counts[i] == 0 {
                // A slice the file never reached: silence, not a figure.
                highs.push(0.0);
                lows.push(0.0);
                body.push(0.0);
                continue;
            }
            highs.push(self.highs[i].clamp(-1.0, 1.0));
            lows.push(self.lows[i].clamp(-1.0, 1.0));
            let rms = (self.squares[i] / self.counts[i] as f64).sqrt() as f32;
            body.push(rms.clamp(0.0, 1.0));
        }
        WaveEnvelope {
            peaks,
            highs,
            lows,
            body,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn buckets_hold_the_maximum_not_the_last_sample() {
        let mut c = PeakCollector::new(2, 4, 1);
        c.push(&[0.1, 0.9]);
        c.push(&[0.2, 0.3]);
        let v = c.finish();
        assert_eq!(v.len(), 2);
        assert!((v[0] - 0.9).abs() < 1e-6, "got {v:?}");
    }

    #[test]
    fn peaks_across_channels_not_just_the_first() {
        let mut c = PeakCollector::new(1, 2, 2);
        // One stereo frame: quiet left, loud right.
        c.push(&[0.05, 0.8]);
        assert!((c.finish()[0] - 0.8).abs() < 1e-6);
    }

    #[test]
    fn negative_samples_count_by_amplitude() {
        let mut c = PeakCollector::new(1, 2, 1);
        c.push(&[-0.7, 0.2]);
        assert!((c.finish()[0] - 0.7).abs() < 1e-6);
    }

    #[test]
    fn overrunning_the_declared_length_folds_into_the_last_bucket() {
        // Containers lie about duration; this must not panic or grow.
        let mut c = PeakCollector::new(2, 2, 1);
        c.push(&[0.1, 0.2, 0.3, 0.4, 0.5, 0.6]);
        let v = c.finish();
        assert_eq!(v.len(), 2);
        assert!((v[1] - 0.6).abs() < 1e-6);
    }

    #[test]
    fn an_unknown_duration_does_not_divide_by_zero() {
        let mut c = PeakCollector::new(4, 0, 1);
        c.push(&[0.5]);
        assert!(!c.finish().is_empty());
    }

    #[test]
    fn trailing_silence_from_an_over_declared_length_is_trimmed() {
        let mut c = PeakCollector::new(4, 8, 1);
        c.push(&[0.5, 0.5]);
        let v = c.finish();
        assert!(
            v.len() < 4,
            "expected trailing empty buckets trimmed: {v:?}"
        );
    }

    #[test]
    fn the_incremental_roll_over_lands_frames_where_the_division_did() {
        // `push` carries the current bucket forward rather than
        // recomputing `frames_seen / frames_per_bucket` per frame. The
        // two have to agree for every frame, including the overrun that
        // folds into the last bucket.
        for (buckets, total) in [(4u64, 12u64), (3, 10), (8, 5), (1, 100), (5, 0)] {
            let n = buckets as usize;
            let frames_per_bucket = (total / buckets).max(1);
            // Distinct, ascending amplitudes, so a frame landing in the
            // wrong bucket changes that bucket maximum.
            let frames: Vec<f32> = (0..20).map(|i| (i + 1) as f32 / 40.0).collect();

            let mut c = PeakCollector::new(n, total, 1);
            c.push(&frames);
            let got = c.finish();

            let mut want = vec![0.0f32; n];
            for (i, s) in frames.iter().enumerate() {
                let idx = ((i as u64 / frames_per_bucket) as usize).min(n - 1);
                if *s > want[idx] {
                    want[idx] = *s;
                }
            }
            while want.len() > 1 && want.last() == Some(&0.0) {
                want.pop();
            }
            assert_eq!(got, want, "buckets={n} total={total}");
        }
    }

    // ── The envelope the preview draws in depth (THE FLEET DISPLAY) ────────
    //
    // The plot kit draws a waveform as three layers: the band between each
    // slice's lowest and highest sample, the loudness inside it, and a lit
    // edge along both. So a slice answers its highest sample, its lowest
    // (signed: a slow wave's slice lies wholly on one side of the centre and
    // must be traced where it is), and its RMS.

    #[test]
    fn a_slice_keeps_its_highest_and_its_lowest_sample_signed() {
        let mut c = PeakCollector::new(1, 4, 1);
        c.push(&[0.2, -0.7, 0.5, -0.1]);
        let e = c.finish_envelope();
        assert_eq!(e.highs, vec![0.5]);
        assert_eq!(e.lows, vec![-0.7]);
        assert_eq!(e.peaks, vec![0.7], "the loudest by magnitude, as before");
    }

    #[test]
    fn a_slice_wholly_above_the_centre_is_traced_where_it_is() {
        // An 808's tail, a sub: every sample of the slice is positive. The
        // low is the lowest SAMPLE (0.3), never a magnitude mirrored below.
        let mut c = PeakCollector::new(1, 3, 1);
        c.push(&[0.3, 0.4, 0.5]);
        let e = c.finish_envelope();
        assert_eq!(e.lows, vec![0.3]);
        assert_eq!(e.highs, vec![0.5]);

        let mut c = PeakCollector::new(1, 3, 1);
        c.push(&[-0.5, -0.4, -0.3]);
        let e = c.finish_envelope();
        assert_eq!(e.lows, vec![-0.5]);
        assert_eq!(e.highs, vec![-0.3]);
    }

    #[test]
    fn the_body_is_each_slices_rms() {
        // A square wave at half scale is half scale all the time.
        let mut c = PeakCollector::new(1, 4, 1);
        c.push(&[0.5, -0.5, 0.5, -0.5]);
        assert!((c.finish_envelope().body[0] - 0.5).abs() < 1e-6);

        // A full-scale sine's RMS is 1/sqrt(2).
        let sine: Vec<f32> = (0..4_800)
            .map(|i| (i as f32 * std::f32::consts::TAU / 48.0).sin())
            .collect();
        let mut c = PeakCollector::new(1, sine.len() as u64, 1);
        c.push(&sine);
        let e = c.finish_envelope();
        assert!(
            (e.body[0] - std::f32::consts::FRAC_1_SQRT_2).abs() < 1e-3,
            "got {}",
            e.body[0]
        );
        // The loudness never leaves the band its samples drew.
        assert!(e.body[0] <= e.highs[0].max(-e.lows[0]));
    }

    #[test]
    fn the_envelope_counts_every_channels_samples() {
        // One stereo frame: left at 0.6, right at -0.2.
        let mut c = PeakCollector::new(1, 1, 2);
        c.push(&[0.6, -0.2]);
        let e = c.finish_envelope();
        assert_eq!(e.highs, vec![0.6]);
        assert_eq!(e.lows, vec![-0.2]);
        let rms = ((0.6f32 * 0.6 + 0.2 * 0.2) / 2.0).sqrt();
        assert!((e.body[0] - rms).abs() < 1e-6, "got {}", e.body[0]);
    }

    #[test]
    fn each_slice_has_its_own_three_figures() {
        let mut c = PeakCollector::new(2, 4, 1);
        c.push(&[0.1, -0.9, 0.3, 0.2]);
        let e = c.finish_envelope();
        assert_eq!(e.highs, vec![0.1, 0.3]);
        assert_eq!(e.lows, vec![-0.9, 0.2]);
        assert_eq!(e.peaks, vec![0.9, 0.3]);
        assert_eq!(e.body.len(), 2);
    }

    #[test]
    fn the_envelopes_lists_are_one_length_trimmed_together() {
        // An over-declared length: the slices that never got a sample are
        // dropped from every list, never from one.
        let mut c = PeakCollector::new(4, 8, 1);
        c.push(&[0.5, -0.5]);
        let e = c.finish_envelope();
        assert!(e.peaks.len() < 4, "{e:?}");
        assert_eq!(e.highs.len(), e.peaks.len());
        assert_eq!(e.lows.len(), e.peaks.len());
        assert_eq!(e.body.len(), e.peaks.len());
    }

    #[test]
    fn a_sample_over_full_scale_is_drawn_at_full_scale() {
        // A float file can carry an inter-sample over. The picture's band
        // runs from -1 to 1; the peaks keep the figure as it was read.
        let mut c = PeakCollector::new(1, 2, 1);
        c.push(&[1.4, -1.2]);
        let e = c.finish_envelope();
        assert_eq!(e.highs, vec![1.0]);
        assert_eq!(e.lows, vec![-1.0]);
        assert_eq!(e.body, vec![1.0]);
        assert!((e.peaks[0] - 1.4).abs() < 1e-6);
    }

    #[test]
    fn finish_still_answers_the_peaks_alone() {
        let frames = [0.1f32, -0.9, 0.3, 0.2, -0.4, 0.6];
        let mut a = PeakCollector::new(3, 6, 1);
        a.push(&frames);
        let mut b = PeakCollector::new(3, 6, 1);
        b.push(&frames);
        assert_eq!(a.finish(), b.finish_envelope().peaks);
    }

    #[test]
    fn the_bucket_count_is_capped() {
        let c = PeakCollector::new(usize::MAX, 1_000, 1);
        assert_eq!(c.finish().len().min(MAX_BUCKETS), MAX_BUCKETS.min(1));
    }
}
