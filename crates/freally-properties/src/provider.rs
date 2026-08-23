//! Provider abstraction the query executor talks to.
//!
//! Same shape as [`freally_audio::AudioAttributesProvider`]: the
//! executor holds a `&dyn` and never learns whether the answer came
//! from a warm map, a cold header read, or a stub in a test.

use std::path::Path;
use std::sync::Arc;

use crate::error::PropertyError;
use crate::map::PropertyMap;

pub trait PropertyProvider: Send + Sync {
    /// Cached or freshly-extracted properties for one file.
    ///
    /// `Ok(None)` means "this file has no properties" — an unclaimed
    /// extension, a disabled lens, or a malformed header. It is not an
    /// error, and the executor treats it as an empty map: a row with no
    /// `width` simply does not match `width:>1920`.
    ///
    /// `mtime_ns` is the modification time the caller believes the file
    /// has. A cached entry recorded against a different one is stale and
    /// gets re-extracted, which is how the journal invalidates this lens
    /// without the lens subscribing to it.
    ///
    /// The map comes back behind an `Arc` because every caller reads it
    /// and drops it, and the cache would otherwise clone a `BTreeMap`
    /// and every `String` in it once per row.
    fn get(&self, path: &Path, mtime_ns: i64) -> Result<Option<Arc<PropertyMap>>, PropertyError>;

    /// What is already known about this file, without reading it.
    ///
    /// The difference from [`get`](Self::get) is the whole point: this
    /// one never touches the disk. SRC-N07's statistics popover
    /// summarises a result set of up to two hundred thousand rows, and
    /// it says of itself that a glance must not take longer than the
    /// search did — so it charts what the cache holds and reports the
    /// denominator honestly, rather than extracting a header per row
    /// because someone clicked a number.
    ///
    /// The default is "nothing is cached", which is the truth for a
    /// provider that has no cache.
    fn get_cached(&self, _path: &Path, _mtime_ns: i64) -> Option<Arc<PropertyMap>> {
        None
    }
}

/// Returns `Ok(None)` for every path. Wired for "the user turned the
/// property lens off", so the executor still answers instead of failing.
#[derive(Debug, Default, Clone, Copy)]
pub struct NullProvider;

impl PropertyProvider for NullProvider {
    fn get(&self, _path: &Path, _mtime_ns: i64) -> Result<Option<Arc<PropertyMap>>, PropertyError> {
        Ok(None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn null_provider_returns_none() {
        let p = NullProvider;
        assert!(p.get(&PathBuf::from("/tmp/x.png"), 0).unwrap().is_none());
        assert!(p.get_cached(&PathBuf::from("/tmp/x.png"), 0).is_none());
    }
}
