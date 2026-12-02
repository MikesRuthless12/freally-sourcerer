//! Real Windows shell-icon extraction for the result list.
//!
//! The TS side calls `icon_for_ext(ext, is_dir)` once per unique
//! (extension, is_dir) pair and caches the result as a `data:image/png`
//! URL. We use `SHGetFileInfoW` with `SHGFI_USEFILEATTRIBUTES` so a
//! dummy path like `_.xml` resolves the system-registered icon without
//! the file actually existing on disk. Folders pass any directory path
//! (or a dummy with `FILE_ATTRIBUTE_DIRECTORY`).
//!
//! Non-Windows platforms return `None`; the UI falls back to a textual
//! glyph for now.

#[cfg(windows)]
mod imp {
    use base64::Engine;
    use image::{ImageFormat, RgbaImage};
    use windows::Win32::Graphics::Gdi::{
        BI_RGB, BITMAP, BITMAPINFO, BITMAPINFOHEADER, DIB_RGB_COLORS, DeleteObject, GetDC,
        GetDIBits, GetObjectW, HBITMAP, HDC, ReleaseDC,
    };
    use windows::Win32::Storage::FileSystem::{FILE_ATTRIBUTE_DIRECTORY, FILE_ATTRIBUTE_NORMAL};
    use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx, CoUninitialize};
    use windows::Win32::UI::Shell::{
        SHFILEINFOW, SHGFI_ICON, SHGFI_LARGEICON, SHGFI_USEFILEATTRIBUTES, SHGetFileInfoW,
    };
    use windows::Win32::UI::WindowsAndMessaging::{DestroyIcon, GetIconInfo, HICON, ICONINFO};
    use windows::core::PCWSTR;

    /// Returns a `data:image/png;base64,…` URL for the system shell icon
    /// associated with the given extension. `is_dir = true` forces the
    /// generic folder icon. Returns `None` if extraction fails.
    pub fn icon_data_url(ext: &str, is_dir: bool) -> Option<String> {
        png_data_url(&extract_rgba(ext, is_dir)?)
    }

    /// `pixels` as a `data:image/png;base64,…` URL.
    pub fn png_data_url(pixels: &RgbaImage) -> Option<String> {
        let mut png = Vec::with_capacity(2048);
        pixels
            .write_to(&mut std::io::Cursor::new(&mut png), ImageFormat::Png)
            .ok()?;
        let b64 = base64::engine::general_purpose::STANDARD.encode(png);
        Some(format!("data:image/png;base64,{b64}"))
    }

    fn extract_rgba(ext: &str, is_dir: bool) -> Option<RgbaImage> {
        let (path_w, attrs) = if is_dir {
            // Any non-empty path works; SHGFI_USEFILEATTRIBUTES + the
            // DIRECTORY attribute tell Shell to return the folder icon.
            (encode_wide("folder"), FILE_ATTRIBUTE_DIRECTORY)
        } else {
            // Build a dummy filename with the requested extension so the
            // Shell looks up its associated icon (e.g. ".xml" → the
            // registered handler's icon) without needing a real file.
            let dummy = if ext.is_empty() {
                "_".to_string()
            } else {
                format!("_.{}", ext)
            };
            (encode_wide(&dummy), FILE_ATTRIBUTE_NORMAL)
        };

        // SHGetFileInfo needs COM on the thread that calls it (its own
        // documentation), and this runs on a blocking worker that has none
        // (Gemini's review, B-47).
        let _com = ComGuard::enter();
        let mut sfi = SHFILEINFOW::default();
        let ok = unsafe {
            SHGetFileInfoW(
                PCWSTR(path_w.as_ptr()),
                attrs,
                Some(&mut sfi),
                std::mem::size_of::<SHFILEINFOW>() as u32,
                SHGFI_ICON | SHGFI_LARGEICON | SHGFI_USEFILEATTRIBUTES,
            )
        };
        if ok == 0 || sfi.hIcon.is_invalid() {
            return None;
        }
        let pixels = icon_rgba(sfi.hIcon);
        unsafe {
            let _ = DestroyIcon(sfi.hIcon);
        }
        pixels
    }

    /// COM on this thread for as long as it lives. Uninitialised only if this
    /// initialised it: a thread that already has COM another way
    /// (`RPC_E_CHANGED_MODE`) keeps it, and that serves.
    struct ComGuard(bool);

    impl ComGuard {
        fn enter() -> Self {
            // S_OK or S_FALSE: this call owes a CoUninitialize.
            Self(unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) }.is_ok())
        }
    }

    impl Drop for ComGuard {
        fn drop(&mut self) {
            if self.0 {
                unsafe { CoUninitialize() };
            }
        }
    }

    fn icon_rgba(hicon: HICON) -> Option<RgbaImage> {
        let mut info = ICONINFO::default();
        unsafe { GetIconInfo(hicon, &mut info).ok()? };
        let pixels = bitmap_rgba(info.hbmColor);
        unsafe {
            let _ = DeleteObject(info.hbmColor.into());
            let _ = DeleteObject(info.hbmMask.into());
        }
        pixels
    }

    /// The pixels of a bitmap the shell gave, read as 32-bit BGRA and turned to RGBA; the bitmap
    /// stays the caller's to delete. Its alpha is as the shell wrote it.
    pub fn bitmap_rgba(bitmap: HBITMAP) -> Option<RgbaImage> {
        // Pull the bitmap dimensions.
        let mut bmp = BITMAP::default();
        let got = unsafe {
            GetObjectW(
                bitmap.into(),
                std::mem::size_of::<BITMAP>() as i32,
                Some(&mut bmp as *mut _ as *mut _),
            )
        };
        if got == 0 {
            return None;
        }
        let width = bmp.bmWidth;
        let height = bmp.bmHeight;
        // The shell's pictures are an icon or a tile's thumbnail: past this
        // on a side, a bitmap is refused rather than read into a buffer as
        // big as its own header says (Gemini's review, B-47).
        const MAX_SIDE: i32 = 2048;
        if width <= 0 || height <= 0 || width > MAX_SIDE || height > MAX_SIDE {
            return None;
        }

        // Pull 32-bit BGRA pixels out of the bitmap.
        let mut bi = BITMAPINFO::default();
        bi.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
        bi.bmiHeader.biWidth = width;
        // Negative height = top-down DIB so row 0 is the top row.
        bi.bmiHeader.biHeight = -height;
        bi.bmiHeader.biPlanes = 1;
        bi.bmiHeader.biBitCount = 32;
        bi.bmiHeader.biCompression = BI_RGB.0;

        let bytes = (width as usize)
            .checked_mul(height as usize)?
            .checked_mul(4)?;
        let mut bgra = vec![0u8; bytes];

        let hdc: HDC = unsafe { GetDC(None) };
        if hdc.is_invalid() {
            return None;
        }
        let scanlines = unsafe {
            GetDIBits(
                hdc,
                bitmap,
                0,
                height as u32,
                Some(bgra.as_mut_ptr() as *mut _),
                &mut bi,
                DIB_RGB_COLORS,
            )
        };
        unsafe {
            ReleaseDC(None, hdc);
        }
        if scanlines == 0 {
            return None;
        }

        // Convert BGRA → RGBA. The alpha is left as the shell wrote it, usually
        // premultiplied per Win32 convention: the row's small icons use it as is,
        // and the tiles' thumbnails straighten it (`preview::windows_host`).
        let mut rgba = bgra;
        for px in rgba.chunks_exact_mut(4) {
            px.swap(0, 2);
        }

        RgbaImage::from_raw(width as u32, height as u32, rgba)
    }

    fn encode_wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }
}

// Build 10 (TASK-056): the result tiles' thumbnails read the shell's bitmaps the same way.
#[cfg(windows)]
pub(crate) use imp::{bitmap_rgba, png_data_url};

#[cfg(not(windows))]
mod imp {
    pub fn icon_data_url(_ext: &str, _is_dir: bool) -> Option<String> {
        None
    }
}

/// Tauri command: returns the icon for an extension (or a folder) as a
/// base64-encoded PNG data URL, or `None` if the system can't supply
/// one. The TS side caches by `(ext, is_dir)` so we only do this work
/// once per unique key.
///
/// Async + `spawn_blocking` so the Win32 SHGetFileInfo + DIB extraction
/// + PNG encoding don't block Tauri's IPC dispatch thread. With 200
/// result rows triggering icon lookups on first render, a synchronous
/// version was freezing the entire UI for seconds.
#[tauri::command]
pub async fn icon_for_ext(ext: String, is_dir: bool) -> Option<String> {
    let t0 = std::time::Instant::now();
    let ext_for_log = ext.clone();
    tracing::info!(target: "freally::icons",
        ext = %ext_for_log, is_dir, "icon_for_ext ENTER");
    let result = tokio::task::spawn_blocking(move || imp::icon_data_url(&ext, is_dir))
        .await
        .ok()
        .flatten();
    tracing::info!(target: "freally::icons",
        ext = %ext_for_log,
        is_dir,
        ms = t0.elapsed().as_millis() as u64,
        ok = result.is_some(),
        "icon_for_ext EXIT");
    result
}

#[cfg(all(test, windows))]
mod bitmap_tests {
    use windows::Win32::Graphics::Gdi::{CreateBitmap, DeleteObject};

    /// B-47 (Gemini, 2026-12-01): a bitmap's own size was trusted, its bytes
    /// counted unchecked and read into a buffer that big. The shell's
    /// pictures are an icon or a tile's thumbnail: past 2048 on a side, one
    /// is refused.
    #[test]
    fn a_bitmap_past_any_icon_or_thumbnail_is_refused() {
        let big = unsafe { CreateBitmap(4096, 4096, 1, 32, None) };
        assert!(!big.is_invalid(), "the test's bitmap");
        let read = super::bitmap_rgba(big);
        unsafe {
            let _ = DeleteObject(big.into());
        }
        assert!(read.is_none());

        let icon = unsafe { CreateBitmap(48, 48, 1, 32, None) };
        let small = super::bitmap_rgba(icon);
        unsafe {
            let _ = DeleteObject(icon.into());
        }
        assert_eq!(small.map(|p| p.dimensions()), Some((48, 48)));
    }
}
