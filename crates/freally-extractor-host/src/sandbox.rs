//! wasmtime sandbox host.
//!
//! Each extraction call instantiates a fresh `Store` so per-call
//! resource budgets (memory + CPU fuel) start clean. Only two host
//! functions are visible to the guest:
//!
//! - `host_log(ptr: i32, len: i32)` — debug logging; truncated at 4 KiB.
//! - `host_now_ms() -> i64` — host-injected milliseconds-since-epoch
//!   (matches the request's `now_ms`); the guest cannot observe wall
//!   time independently.
//!
//! The guest exports `alloc(size) -> i32` (host calls this to allocate
//! request space) and `extract(ptr, len) -> i64` (high 32 bits =
//! result pointer, low 32 bits = result length).

use std::path::Path;

use serde::{Deserialize, Serialize};
use thiserror::Error;
use wasmtime::{Caller, Config, Engine, Linker, Memory, Module, ResourceLimiter, Store};

use crate::manifest::Manifest;

#[derive(Debug, Error)]
pub enum HostError {
    #[error("wasmtime: {0}")]
    Wasm(String),

    #[error("guest exited with error: {0}")]
    Guest(String),

    #[error("guest exceeded memory budget: {0} MiB")]
    OutOfMemory(u32),

    #[error("guest exceeded time budget: {0} ms")]
    Timeout(u32),

    #[error("guest output is invalid utf-8 / json: {0}")]
    BadOutput(String),

    #[error("io: {0}")]
    Io(#[from] std::io::Error),

    #[error("guest is missing export `{0}`")]
    MissingExport(&'static str),

    #[error("extractor `{0}` is not trusted")]
    NotTrusted(String),

    #[error("extractor `{0}` is disabled (3+ crashes; re-trust to re-enable)")]
    Disabled(String),

    #[error("extractor `{0}` has changed since it was trusted; re-trust it to run it")]
    Modified(String),
}

/// The largest sidecar the host reads (it is read whole, once, then hashed
/// and compiled from those same bytes).
const MAX_SIDECAR_BYTES: u64 = 64 * 1024 * 1024;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExtractRequest {
    pub path: String,
    pub bytes: Vec<u8>,
    pub now_ms: u64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ExtractResponse {
    pub sections: Vec<Section>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Section {
    pub label: String,
    pub text: String,
}

/// State threaded through the wasmtime call.
struct CallState {
    log_buf: Vec<u8>,
    memory_budget_bytes: usize,
}

/// The most a guest may log in one call, in all: each `host_log` adds up to
/// 4 KiB, and it could call as often as its fuel allowed (Gemini's review,
/// S-19).
const MAX_LOG_BYTES: usize = 64 * 1024;

/// The most entries a guest's table may hold.
const MAX_TABLE_ELEMENTS: usize = 100_000;

impl CallState {
    /// Keep `text` in the log, as far as [`MAX_LOG_BYTES`] allows.
    fn log(&mut self, text: &str) {
        let room = MAX_LOG_BYTES - self.log_buf.len();
        self.log_buf
            .extend_from_slice(&text.as_bytes()[..text.len().min(room)]);
    }
}

/// `ResourceLimiter` that rejects linear-memory growth past the per-call
/// budget at the `memory.grow` syscall — *before* the host process
/// commits the pages, so a hostile guest cannot OOM the daemon by
/// declaring a huge memory.grow and then using it before the post-call
/// check fires.
impl ResourceLimiter for CallState {
    fn memory_growing(
        &mut self,
        current: usize,
        desired: usize,
        _maximum: Option<usize>,
    ) -> wasmtime::Result<bool> {
        let _ = current;
        Ok(desired <= self.memory_budget_bytes)
    }

    fn table_growing(
        &mut self,
        _current: usize,
        desired: usize,
        _maximum: Option<usize>,
    ) -> wasmtime::Result<bool> {
        Ok(desired <= MAX_TABLE_ELEMENTS)
    }

    // One instance and one linear memory: the memory budget is per memory,
    // and wasmtime allows 10,000 of them by default (S-19).
    fn instances(&self) -> usize {
        1
    }

    fn memories(&self) -> usize {
        1
    }

    fn tables(&self) -> usize {
        4
    }
}

pub struct Host {
    engine: Engine,
}

impl Host {
    pub fn new() -> Result<Self, HostError> {
        let mut cfg = Config::new();
        cfg.consume_fuel(true);
        // Cooperative epoch interruption isn't strictly necessary here
        // because we run extractions serially per file and rely on
        // fuel + memory caps; if a future phase wants real preemption
        // we'd flip this on.
        let engine = Engine::new(&cfg).map_err(|e| HostError::Wasm(e.to_string()))?;
        Ok(Self { engine })
    }

    pub fn engine(&self) -> &Engine {
        &self.engine
    }

    /// Run one extraction inside a fresh sandbox.
    ///
    /// The caller must enforce trust + disabled state via
    /// `run_for_entry` (or check `RegistryEntry::state` and call
    /// `run` directly only when the bypass is intentional, e.g.
    /// dev-only smoke tests).
    pub fn run(
        &self,
        manifest: &Manifest,
        sidecar_path: &Path,
        request: &ExtractRequest,
    ) -> Result<ExtractResponse, HostError> {
        self.run_bytes(manifest, &read_sidecar(sidecar_path)?, request)
    }

    /// [`Host::run`] on a sidecar already read: the bytes checked are the
    /// bytes compiled, with no second open to race.
    fn run_bytes(
        &self,
        manifest: &Manifest,
        sidecar: &[u8],
        request: &ExtractRequest,
    ) -> Result<ExtractResponse, HostError> {
        let module =
            Module::new(&self.engine, sidecar).map_err(|e| HostError::Wasm(e.to_string()))?;

        let memory_budget_bytes = (manifest.memory_budget_mb as usize).saturating_mul(1024 * 1024);
        let mut store: Store<CallState> = Store::new(
            &self.engine,
            CallState {
                log_buf: Vec::with_capacity(1024),
                memory_budget_bytes,
            },
        );
        // Wire the ResourceLimiter so memory growth is rejected at the
        // `memory.grow` syscall — *before* the kernel commits pages.
        // The post-call check is kept as a defense-in-depth for the
        // edge case where a guest declares a memory size at instantiate
        // time larger than the budget.
        store.limiter(|state| state as &mut dyn ResourceLimiter);
        // CPU budget. Wasmtime fuel ≈ 1 unit per wasm instruction; a
        // typical CPU executes 1-10B instructions per second. The
        // budget formula here aims for 1ms ≈ 1M fuel, so a 1000ms
        // budget gives ~1B fuel, which corresponds to roughly one
        // second of wasm work on a typical CPU. A more accurate bound
        // requires runtime calibration; Phase 13 records executed
        // fuel + wall-clock per call to refine.
        let fuel = (manifest.time_budget_ms as u64).saturating_mul(1_000_000);
        store
            .set_fuel(fuel)
            .map_err(|e| HostError::Wasm(e.to_string()))?;

        let mut linker: Linker<CallState> = Linker::new(&self.engine);
        // host_log(ptr, len)
        linker
            .func_wrap(
                "freally",
                "host_log",
                |mut caller: Caller<'_, CallState>, ptr: i32, len: i32| {
                    let mem = match caller.get_export("memory").and_then(|e| e.into_memory()) {
                        Some(m) => m,
                        None => return,
                    };
                    // Guard against negative len (i32 → usize would
                    // wrap to ~4 GiB). Cap at 4 KiB.
                    let len = (len.max(0) as usize).min(4096);
                    let mut buf = vec![0_u8; len];
                    let _ = mem.read(&mut caller, ptr as usize, &mut buf);
                    if let Ok(s) = std::str::from_utf8(&buf) {
                        tracing::debug!(extractor_log = s);
                        caller.data_mut().log(s);
                    }
                },
            )
            .map_err(|e| HostError::Wasm(e.to_string()))?;
        // host_now_ms() -> i64
        let now_ms = request.now_ms as i64;
        linker
            .func_wrap("freally", "host_now_ms", move || -> i64 { now_ms })
            .map_err(|e| HostError::Wasm(e.to_string()))?;

        let instance = linker
            .instantiate(&mut store, &module)
            .map_err(|e| HostError::Wasm(e.to_string()))?;

        let memory: Memory = instance
            .get_memory(&mut store, "memory")
            .ok_or(HostError::MissingExport("memory"))?;
        let alloc = instance
            .get_typed_func::<i32, i32>(&mut store, "alloc")
            .map_err(|_| HostError::MissingExport("alloc"))?;
        let extract = instance
            .get_typed_func::<(i32, i32), i64>(&mut store, "extract")
            .map_err(|_| HostError::MissingExport("extract"))?;

        let payload = serde_json::to_vec(request)
            .map_err(|e| HostError::BadOutput(format!("encode request: {e}")))?;
        let buf_ptr = alloc
            .call(&mut store, payload.len() as i32)
            .map_err(|e| classify_trap(e, manifest))?;
        memory
            .write(&mut store, buf_ptr as usize, &payload)
            .map_err(|e| HostError::Wasm(e.to_string()))?;

        let packed = extract
            .call(&mut store, (buf_ptr, payload.len() as i32))
            .map_err(|e| classify_trap(e, manifest))?;
        let resp_ptr = (packed >> 32) as usize;
        let resp_len = (packed & 0xFFFF_FFFF) as usize;
        if resp_len > 16 * 1024 * 1024 {
            return Err(HostError::BadOutput(format!(
                "result {} bytes exceeds 16 MiB cap",
                resp_len
            )));
        }
        // Pointer arithmetic guard: reject `resp_ptr + resp_len` overflow
        // even though `Memory::read` does its own bounds-check; explicit
        // is clearer than relying on wasmtime's internal handling.
        resp_ptr
            .checked_add(resp_len)
            .ok_or_else(|| HostError::BadOutput("result pointer arithmetic overflow".into()))?;
        let mut out = vec![0_u8; resp_len];
        memory
            .read(&store, resp_ptr, &mut out)
            .map_err(|e| HostError::Wasm(e.to_string()))?;

        // Memory-budget defense-in-depth (the ResourceLimiter above
        // already rejects growth at the syscall level; this catches
        // the case where the module's declared initial memory is over
        // budget at instantiate time).
        let used_bytes = memory.data_size(&store);
        if used_bytes > memory_budget_bytes {
            return Err(HostError::OutOfMemory(manifest.memory_budget_mb));
        }

        let resp: ExtractResponse =
            serde_json::from_slice(&out).map_err(|e| HostError::BadOutput(e.to_string()))?;
        if let Some(msg) = &resp.error {
            return Err(HostError::Guest(msg.clone()));
        }
        Ok(resp)
    }
}

impl Host {
    /// Trust-aware entry point — refuses to load a sidecar whose
    /// registry state has `trusted = false` or `disabled = true`.
    /// Production callers go through this; only smoke tests bypass
    /// via the bare `run()` method.
    pub fn run_for_entry(
        &self,
        entry: &crate::registry::RegistryEntry,
        request: &ExtractRequest,
    ) -> Result<ExtractResponse, HostError> {
        if !entry.state.trusted {
            return Err(HostError::NotTrusted(entry.manifest.id.clone()));
        }
        if entry.state.disabled {
            return Err(HostError::Disabled(entry.manifest.id.clone()));
        }
        // ⛔ Only the sidecar the user trusted, byte for byte (Gemini's
        // review, S-6): trusting it records its hash, and these exact bytes,
        // read once, are what is checked and then compiled. A sidecar
        // changed on disk since used to run as trusted.
        let sidecar = read_sidecar(&entry.sidecar_path)?;
        let hash = blake3::hash(&sidecar).to_hex().to_string();
        if entry.state.trusted_blake3_hash.as_deref() != Some(hash.as_str()) {
            return Err(HostError::Modified(entry.manifest.id.clone()));
        }
        self.run_bytes(&entry.manifest, &sidecar, request)
    }
}

/// Read a sidecar whole, refusing one past [`MAX_SIDECAR_BYTES`].
fn read_sidecar(path: &Path) -> Result<Vec<u8>, HostError> {
    use std::io::Read;
    let mut bytes = Vec::new();
    std::fs::File::open(path)?
        .take(MAX_SIDECAR_BYTES + 1)
        .read_to_end(&mut bytes)?;
    if bytes.len() as u64 > MAX_SIDECAR_BYTES {
        return Err(HostError::Wasm(format!(
            "{} is larger than {MAX_SIDECAR_BYTES} bytes",
            path.display()
        )));
    }
    Ok(bytes)
}

/// Classifier accepts any error whose `Display` impl carries the trap
/// message — wasmtime upgraded its public error type from
/// `anyhow::Error` to its own `wasmtime::Error` between 26 and 44; the
/// generic signature insulates this code from that detail.
fn classify_trap<E: std::fmt::Display>(e: E, manifest: &Manifest) -> HostError {
    let s = e.to_string();
    if s.contains("all fuel consumed") {
        return HostError::Timeout(manifest.time_budget_ms);
    }
    if s.contains("out of memory") || s.contains("memory limit") {
        return HostError::OutOfMemory(manifest.memory_budget_mb);
    }
    HostError::Wasm(s)
}

#[cfg(test)]
mod tests {
    use super::*;

    // The full wasmtime round-trip needs a real `*.wasm` sidecar, which
    // we don't ship as a test fixture in Phase 12 (the smoke test
    // phase_12_custom_extractor.rs builds one with `wat` instead).
    // These tests just check the `Host::new` path and trap
    // classification without instantiating.
    /// S-19 (Gemini, 2026-12-01): a guest has one instance, one memory and a
    /// few tables, each table bounded; its log is bounded in all, not only
    /// per call (each call could add 4 KiB, as often as its fuel allowed).
    #[test]
    fn a_guest_is_held_to_its_limits() {
        let mut state = CallState {
            log_buf: Vec::new(),
            memory_budget_bytes: 1 << 20,
        };
        assert!(!matches!(state.table_growing(0, 1_000_000, None), Ok(true)));
        assert!(matches!(state.table_growing(0, 100, None), Ok(true)));
        assert_eq!((state.instances(), state.memories()), (1, 1));
        assert!(state.tables() <= 4);
        let chunk = "x".repeat(4096);
        for _ in 0..1_000 {
            state.log(&chunk);
        }
        assert_eq!(state.log_buf.len(), MAX_LOG_BYTES);
    }

    #[test]
    fn host_new_succeeds() {
        let _ = Host::new().expect("engine init");
    }

    /// S-6 (Gemini, 2026-12-01): a trusted sidecar runs only while it is
    /// byte for byte the one the user trusted, checked on the very bytes
    /// that are compiled; a changed one is refused, even after the hash the
    /// UI shows has been refreshed.
    #[test]
    fn a_sidecar_changed_since_it_was_trusted_is_refused() {
        let tmp = tempfile::TempDir::new().unwrap();
        let dir = tmp.path().join("ext.a");
        std::fs::create_dir_all(&dir).unwrap();
        let wasm = dir.join("ext.wasm");
        std::fs::write(&wasm, b"\x00asm\x01\x00\x00\x00").unwrap();
        std::fs::write(
            dir.join("manifest.toml"),
            "id = \"ext.a\"\ndisplay_name = \"a\"\nversion = \"0.1.0\"\nformats = [\"x\"]\nsidecar = \"ext.wasm\"\n",
        )
        .unwrap();
        let mut registry = crate::registry::Registry::open(tmp.path()).unwrap();
        registry.set_trusted("ext.a", true).unwrap();
        let host = Host::new().unwrap();
        let request = ExtractRequest {
            path: "x".into(),
            bytes: vec![],
            now_ms: 0,
        };

        let as_trusted = host.run_for_entry(registry.entry("ext.a").unwrap(), &request);
        assert!(
            !matches!(as_trusted, Err(HostError::Modified(_))),
            "{as_trusted:?}"
        );

        // the same module with a custom section appended: still valid wasm
        std::fs::write(&wasm, b"\x00asm\x01\x00\x00\x00\x00\x04\x01x\x00\x00").unwrap();
        let mut registry = crate::registry::Registry::open(tmp.path()).unwrap();
        registry.refresh_hashes().unwrap();
        let changed = host.run_for_entry(registry.entry("ext.a").unwrap(), &request);
        assert!(
            matches!(changed, Err(HostError::Modified(_))),
            "{changed:?}"
        );
    }

    #[test]
    fn classify_trap_recognizes_fuel() {
        let e = anyhow::anyhow!("wasm trap: all fuel consumed");
        let m = super::super::manifest::Manifest {
            id: "x".into(),
            display_name: "x".into(),
            version: "0".into(),
            formats: vec!["x".into()],
            magic: vec![],
            sidecar: "x.wasm".into(),
            time_budget_ms: 500,
            memory_budget_mb: 16,
        };
        match super::classify_trap(e, &m) {
            HostError::Timeout(500) => {}
            other => panic!("expected Timeout(500), got {other:?}"),
        }
    }
}
