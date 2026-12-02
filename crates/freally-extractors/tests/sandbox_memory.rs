//! Gemini's review, B-23 (2026-12-01): the sandbox's memory ceiling was
//! compared with the whole process's memory, so once the indexer itself held
//! more than the ceiling (256 MiB by default), every extraction that ran past
//! one tick failed. What counts is what the extraction adds.
//!
//! A file of its own, so it runs in a process of its own: the bound is on the
//! process's growth while an extraction runs, and other tests allocating at
//! the same time in a shared process would count too.

use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use freally_extractors::sandbox::{Sandbox, SandboxConfig};
use freally_extractors::{ExtractError, ExtractionStats, Extractor, ExtractorId, TextSink};

/// Runs a little while, allocating nothing, checking for cancel.
struct Slow;

impl Extractor for Slow {
    fn id(&self) -> ExtractorId {
        ExtractorId::new("slow")
    }
    fn matches(&self, _p: &Path, _m: &[u8]) -> bool {
        true
    }
    fn extract(&self, _p: &Path, sink: &mut TextSink) -> Result<ExtractionStats, ExtractError> {
        let start = Instant::now();
        while start.elapsed() < Duration::from_millis(120) {
            if sink.is_cancelled() {
                return Err(ExtractError::Cancelled);
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        Ok(ExtractionStats::default())
    }
}

#[test]
fn the_ceiling_is_what_the_extraction_adds_not_the_whole_process() {
    // The test process alone is several megabytes, far past this ceiling.
    let sb = Sandbox::new(SandboxConfig {
        time_budget: Duration::from_secs(2),
        memory_ceiling_bytes: 1024 * 1024,
        text_cap_bytes: 1024,
        tick: Duration::from_millis(20),
        cancel_grace: Duration::from_millis(100),
    });
    let out = sb.execute(Arc::new(Slow) as Arc<dyn Extractor>, "/x".into());
    assert!(out.is_ok(), "{:?}", out.err());
}
