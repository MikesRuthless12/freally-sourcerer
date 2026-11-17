//! Bounds-checked byte reading, shared by every header parser here.
//!
//! Each of these parsers walks a structure written by software we do
//! not control, at offsets the file itself supplies. `buf[off..off+4]`
//! is a panic waiting for a truncated download, so nothing in this
//! crate indexes a slice directly: every read goes through [`Bytes`],
//! which returns `None` past the end. A malformed file yields fewer
//! properties; it never takes the process down.

use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

use crate::error::PropertyError;

/// A byte slice with checked, endian-explicit accessors.
///
/// It may carry a second window of the same file: `far` holds the bytes
/// read at `far_at`, so a structure whose offsets point past the head (a
/// TIFF's directory after its image data) reads through both at their
/// true positions. A read that fits neither window is `None`, like any
/// read past the end.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Bytes<'a> {
    buf: &'a [u8],
    far: &'a [u8],
    far_at: usize,
}

impl<'a> Bytes<'a> {
    pub(crate) fn new(buf: &'a [u8]) -> Self {
        Self {
            buf,
            far: &[],
            far_at: 0,
        }
    }

    /// The head, and `far` read at `far_at`. [`Bytes::starts_with`] and
    /// [`Bytes::find`] look at the head only.
    pub(crate) fn windowed(head: &'a [u8], far_at: usize, far: &'a [u8]) -> Self {
        Self {
            buf: head,
            far,
            far_at,
        }
    }

    /// Where what was read ends.
    pub(crate) fn len(&self) -> usize {
        self.buf
            .len()
            .max(self.far_at.saturating_add(self.far.len()))
    }

    pub(crate) fn slice(&self, at: usize, len: usize) -> Option<&'a [u8]> {
        let end = at.checked_add(len)?;
        if let Some(near) = self.buf.get(at..end) {
            return Some(near);
        }
        let from = at.checked_sub(self.far_at)?;
        self.far.get(from..from.checked_add(len)?)
    }

    pub(crate) fn u8(&self, at: usize) -> Option<u8> {
        self.slice(at, 1).map(|b| b[0])
    }

    pub(crate) fn be_u16(&self, at: usize) -> Option<u16> {
        Some(u16::from_be_bytes(self.slice(at, 2)?.try_into().ok()?))
    }

    pub(crate) fn le_u16(&self, at: usize) -> Option<u16> {
        Some(u16::from_le_bytes(self.slice(at, 2)?.try_into().ok()?))
    }

    pub(crate) fn be_u32(&self, at: usize) -> Option<u32> {
        Some(u32::from_be_bytes(self.slice(at, 4)?.try_into().ok()?))
    }

    pub(crate) fn le_u32(&self, at: usize) -> Option<u32> {
        Some(u32::from_le_bytes(self.slice(at, 4)?.try_into().ok()?))
    }

    pub(crate) fn be_u64(&self, at: usize) -> Option<u64> {
        Some(u64::from_be_bytes(self.slice(at, 8)?.try_into().ok()?))
    }

    /// Read either endianness, chosen at runtime. TIFF/EXIF decides in
    /// its first two bytes, so every accessor downstream needs both.
    pub(crate) fn u16_at(&self, at: usize, little: bool) -> Option<u16> {
        if little {
            self.le_u16(at)
        } else {
            self.be_u16(at)
        }
    }

    pub(crate) fn u32_at(&self, at: usize, little: bool) -> Option<u32> {
        if little {
            self.le_u32(at)
        } else {
            self.be_u32(at)
        }
    }

    pub(crate) fn starts_with(&self, magic: &[u8]) -> bool {
        self.buf.starts_with(magic)
    }

    /// Offset of the first occurrence of `needle`, searched from `from`.
    pub(crate) fn find(&self, needle: &[u8], from: usize) -> Option<usize> {
        if needle.is_empty() || from >= self.buf.len() {
            return None;
        }
        self.buf[from..]
            .windows(needle.len())
            .position(|w| w == needle)
            .map(|p| p + from)
    }
}

/// Read at most `n` bytes from the front of a file.
pub(crate) fn read_head(path: &Path, n: usize) -> Result<Vec<u8>, PropertyError> {
    let mut f = File::open(path).map_err(|e| PropertyError::io(path, e))?;
    let mut buf = vec![0u8; n];
    let mut filled = 0usize;
    while filled < n {
        match f.read(&mut buf[filled..]) {
            Ok(0) => break,
            Ok(k) => filled += k,
            Err(ref e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(PropertyError::io(path, e)),
        }
    }
    buf.truncate(filled);
    Ok(buf)
}

/// Read `len` bytes at `at`.
pub(crate) fn read_at(path: &Path, at: u64, len: usize) -> Result<Vec<u8>, PropertyError> {
    let mut f = File::open(path).map_err(|e| PropertyError::io(path, e))?;
    f.seek(SeekFrom::Start(at))
        .map_err(|e| PropertyError::io(path, e))?;
    let mut buf = vec![0u8; len];
    let mut filled = 0usize;
    while filled < len {
        match f.read(&mut buf[filled..]) {
            Ok(0) => break,
            Ok(k) => filled += k,
            Err(ref e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(PropertyError::io(path, e)),
        }
    }
    buf.truncate(filled);
    Ok(buf)
}

/// UTF-16LE, as Windows structures store text. Stops at the first NUL,
/// which is how VERSIONINFO and shell-link strings are terminated.
pub(crate) fn utf16le_string(bytes: &[u8]) -> String {
    let units: Vec<u16> = bytes
        .chunks_exact(2)
        .map(|c| u16::from_le_bytes([c[0], c[1]]))
        .take_while(|&u| u != 0)
        .collect();
    String::from_utf16_lossy(&units)
}

/// Latin-1 / ASCII text up to the first NUL, trimmed. EXIF strings and
/// most ID-style fields in these formats are ASCII in practice; the
/// lossy path keeps a stray high byte from discarding the whole value.
pub(crate) fn cstr(bytes: &[u8]) -> String {
    let end = bytes.iter().position(|&b| b == 0).unwrap_or(bytes.len());
    String::from_utf8_lossy(&bytes[..end]).trim().to_string()
}

/// Howard Hinnant's `days_from_civil`.
///
/// The same algorithm `freally_query::parser` uses for `date:`, and
/// copied from it rather than shared: this crate cannot depend on the
/// query crate without making the two circular. Within *this* crate
/// there is one copy, here — both the EXIF and the mail parsers turn a
/// calendar date into seconds, and two copies of a date algorithm is
/// two chances to disagree about a leap year.
pub(crate) fn days_from_civil(y: i64, m: u32, d: u32) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = (m as i64 + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn days_from_civil_matches_known_epochs() {
        assert_eq!(days_from_civil(1970, 1, 1), 0);
        assert_eq!(days_from_civil(2000, 3, 1), 11_017);
        assert_eq!(days_from_civil(1969, 12, 31), -1);
        // 2024 is a leap year; 2023 is not. The two callers both depend
        // on this being right and neither would notice if it were not.
        assert_eq!(
            days_from_civil(2024, 3, 1) - days_from_civil(2024, 2, 1),
            29
        );
        assert_eq!(
            days_from_civil(2023, 3, 1) - days_from_civil(2023, 2, 1),
            28
        );
    }

    #[test]
    fn reads_past_the_end_return_none_rather_than_panicking() {
        let b = Bytes::new(&[1, 2, 3]);
        assert_eq!(b.be_u16(1), Some(0x0203));
        assert_eq!(b.be_u16(2), None);
        assert_eq!(b.be_u32(0), None);
        assert_eq!(b.slice(2, 9), None);
        // The overflow case: `at + len` must not wrap.
        assert_eq!(b.slice(usize::MAX, 4), None);
    }

    #[test]
    fn endianness_is_selectable_at_runtime() {
        let b = Bytes::new(&[0x12, 0x34]);
        assert_eq!(b.u16_at(0, true), Some(0x3412));
        assert_eq!(b.u16_at(0, false), Some(0x1234));
    }

    #[test]
    fn find_locates_a_marker() {
        let b = Bytes::new(b"....Exif\0\0rest");
        assert_eq!(b.find(b"Exif", 0), Some(4));
        assert_eq!(b.find(b"Exif", 5), None);
        assert_eq!(b.find(b"", 0), None);
    }

    #[test]
    fn utf16_stops_at_the_terminator() {
        let bytes = [b'h', 0, b'i', 0, 0, 0, b'X', 0];
        assert_eq!(utf16le_string(&bytes), "hi");
    }

    #[test]
    fn cstr_trims_and_stops_at_nul() {
        assert_eq!(cstr(b"Canon \0EOS"), "Canon");
        assert_eq!(cstr(b"no terminator"), "no terminator");
    }

    #[test]
    fn read_head_tolerates_a_short_file() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("tiny");
        std::fs::write(&p, b"ab").unwrap();
        assert_eq!(read_head(&p, 64).unwrap(), b"ab");
        assert_eq!(read_at(&p, 1, 8).unwrap(), b"b");
    }
}
