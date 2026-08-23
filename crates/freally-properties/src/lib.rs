//! Freally property lens — SRC-N01 … SRC-N15.
//!
//! The fifth lens. Where the filename lens indexes names, the content
//! lens indexes words and the audio lens measures signal, this one reads
//! *containers*: the eight bytes of a PNG header that say 1920×1080, the
//! OOXML part that says who wrote the document, the PE header that says
//! ARM64.
//!
//! ## Shape
//!
//! ```ignore
//! pub enum PropertyValue { Int, Float, Text, Bool }
//! pub struct PropertyMap(BTreeMap<PropertyId, PropertyValue>);
//! pub trait PropertyProvider { fn get(&self, path, mtime_ns) -> …; }
//! pub struct PropertyCache { /* in-memory map + on-disk JSON */ }
//! pub fn extract(path: &Path) -> Result<PropertyMap, PropertyError>;
//! ```
//!
//! [`PropertyCache`] implements [`PropertyProvider`] and is what the
//! query executor holds (`freally_query::execute_with_lenses`).
//!
//! ## Three properties of this lens that are load-bearing
//!
//! **Lazy.** Nothing here runs at index time. A property is extracted
//! the first time a query asks about the file, and cached against its
//! `mtime_ns` after that — so the journal invalidates this lens without
//! the lens ever subscribing to it, exactly as the audio lens does.
//!
//! **Header-only.** No parser here decodes an image, demuxes a stream,
//! renders a page, or reads a row of somebody's database (SRC-N15's row
//! peek is opt-in and off). That line is what keeps `width:>1920`
//! answerable at typing speed on a folder of RAW files, and it is why
//! the deferred perceptual-hash lenses are a different feature.
//!
//! **Total.** No file makes a property query fail. A truncated header,
//! a `.png` that is a text file, an unreadable path: all of them mean
//! "this row has no properties", which is a perfectly good reason not to
//! match `width:>1920`.

#![deny(rust_2018_idioms)]

pub mod cache;
pub mod error;
pub mod extract;
pub mod map;
pub mod provider;
pub mod registry;
pub mod stats;
pub mod value;

pub use cache::{DEFAULT_BUDGET, DEFAULT_SQLITE_BUDGET, PropertyCache};
pub use error::PropertyError;
pub use extract::sqlite::peek_rows as sqlite_peek_rows;
pub use extract::{ExtractOpts, Format, extract, extract_with_opts, format_for_ext};
pub use map::PropertyMap;
pub use provider::{NullProvider, PropertyProvider};
pub use registry::{PROPERTIES, PropertyGroup, PropertyId, PropertySpec, ValueKind, by_key};
pub use stats::{Histogram, HistogramBucket, bucket_label};
pub use value::PropertyValue;

/// RFC-2047 / MIME decoding, shared with the content-lens email
/// extractor in `freally-extractors`.
///
/// It reads the same headers this crate does — a subject that arrives
/// decoded as a property and raw in the full-text index would be one
/// message findable two different ways. One decoder, exported.
pub mod mime {
    pub use crate::extract::email::{base64_decode, decode_words, quoted_printable_decode};
}
