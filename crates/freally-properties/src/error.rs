//! Property-lens error surface.
//!
//! Three variants, because there are three things that can go wrong and
//! they want different answers:
//!
//! - [`PropertyError::Io`] — the file could not be read. Transient, and
//!   the caller should try again next time rather than remember it.
//! - [`PropertyError::Malformed`] — the file is not what its extension
//!   claims, or a header ran off the end. Never surfaced to a user:
//!   [`extract_with_opts`](crate::extract_with_opts) absorbs it and
//!   returns whatever it managed to read.
//! - [`PropertyError::Json`] — the on-disk cache is corrupt.

use std::path::PathBuf;

#[derive(Debug, thiserror::Error)]
pub enum PropertyError {
    #[error("property I/O at {path}: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    /// The magic or structure contradicts the extension, or a header ran
    /// off the end of the file.
    #[error("malformed {format} at {path}: {reason}")]
    Malformed {
        format: &'static str,
        path: PathBuf,
        reason: String,
    },
    #[error("property cache JSON: {0}")]
    Json(#[from] serde_json::Error),
}

impl PropertyError {
    pub fn io(path: impl Into<PathBuf>, source: std::io::Error) -> Self {
        Self::Io {
            path: path.into(),
            source,
        }
    }

    pub fn malformed(
        format: &'static str,
        path: impl Into<PathBuf>,
        reason: impl Into<String>,
    ) -> Self {
        Self::Malformed {
            format,
            path: path.into(),
            reason: reason.into(),
        }
    }
}
