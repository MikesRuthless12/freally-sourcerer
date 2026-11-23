//! Windows Shell preview / thumbnail host.
//!
//! Full IPreviewHandler / IThumbnailProvider COM bridges are deferred —
//! the simpler path that covers the most common case (images) is to
//! read the file directly and emit a `data:image/...` URL the WebView
//! renders natively. Non-image formats fall back to the universal
//! text-head probe in `mod.rs`.

use std::path::Path;

use crate::commands::files::{PreviewKind, PreviewPayload};

// 4 MiB cap: keeps the base64 IPC payload under ~6 MiB so the WebView
// doesn't choke on a giant string. Real photos are typically 1-3 MiB;
// anything larger probably wants the (future) shell-thumbnail path.
const MAX_PREVIEW_BYTES: u64 = 4 * 1024 * 1024;

pub fn preview(path: &Path) -> anyhow::Result<Option<PreviewPayload>> {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_default();
    let mime = match ext.as_str() {
        "png" => "image/png",
        "jpg" | "jpeg" | "jfif" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "bmp" => "image/bmp",
        "svg" => "image/svg+xml",
        "ico" => "image/x-icon",
        "avif" => "image/avif",
        _ => return Ok(None),
    };
    let metadata = match std::fs::metadata(path) {
        Ok(m) => m,
        Err(_) => return Ok(None),
    };
    if metadata.len() > MAX_PREVIEW_BYTES {
        return Ok(Some(PreviewPayload {
            kind: PreviewKind::Unsupported,
            text: None,
            data_url: None,
            message: Some(format!(
                "Image too large to inline-preview ({} bytes; limit {MAX_PREVIEW_BYTES})",
                metadata.len()
            )),
        }));
    }
    let bytes = match std::fs::read(path) {
        Ok(b) => b,
        Err(e) => {
            return Ok(Some(PreviewPayload {
                kind: PreviewKind::Unsupported,
                text: None,
                data_url: None,
                message: Some(format!("Read failed: {e}")),
            }));
        }
    };
    let b64 = base64::Engine::encode(&base64::engine::general_purpose::STANDARD, &bytes);
    Ok(Some(PreviewPayload {
        kind: PreviewKind::Image,
        text: None,
        data_url: Some(format!("data:{mime};base64,{b64}")),
        message: None,
    }))
}

/// Build 10 (TASK-056): the thumbnail Windows draws for `path`, the one Explorer shows (a picture,
/// a video's frame, a document's first page), fitted inside `size`×`size` and never cropped, as a
/// PNG data URL. `None` where the system has no thumbnail of the file's own: its tile then shows
/// the file's type icon.
pub fn thumbnail(path: &Path, size: u32) -> anyhow::Result<Option<String>> {
    use windows::Win32::Foundation::SIZE;
    use windows::Win32::Graphics::Gdi::DeleteObject;
    use windows::Win32::UI::Shell::{
        IShellItemImageFactory, SHCreateItemFromParsingName, SIIGBF_THUMBNAILONLY,
    };
    use windows::core::{HSTRING, PCWSTR};

    let _apartment = crate::shell_actions::Apartment::enter()?;
    let side = i32::try_from(size)?;
    let wide = HSTRING::from(path.as_os_str());
    // SAFETY: `wide` outlives the call; the item is released when it drops.
    let Ok(factory) = (unsafe {
        SHCreateItemFromParsingName::<_, _, IShellItemImageFactory>(PCWSTR(wide.as_ptr()), None)
    }) else {
        return Ok(None);
    };
    // THUMBNAILONLY: a file the system has no thumbnail for answers an error, never its icon.
    // SAFETY: a plain call on a live interface; the bitmap it answers is ours to delete.
    let Ok(bitmap) =
        (unsafe { factory.GetImage(SIZE { cx: side, cy: side }, SIIGBF_THUMBNAILONLY) })
    else {
        return Ok(None);
    };
    let pixels = crate::commands::icons::bitmap_rgba(bitmap);
    // SAFETY: deleted once, after its pixels are read.
    unsafe {
        let _ = DeleteObject(bitmap.into());
    }
    let Some(mut pixels) = pixels else {
        return Ok(None);
    };
    straight_alpha(&mut pixels);
    Ok(crate::commands::icons::png_data_url(&pixels))
}

/// The shell's thumbnails carry premultiplied alpha, or none at all (every alpha byte 0 for a
/// picture with no transparency): made opaque in the second case and straight in the first, as a
/// PNG wants.
fn straight_alpha(pixels: &mut image::RgbaImage) {
    if pixels.pixels().all(|p| p[3] == 0) {
        for p in pixels.pixels_mut() {
            p[3] = 255;
        }
        return;
    }
    for p in pixels.pixels_mut() {
        let a = u32::from(p[3]);
        if a > 0 && a < 255 {
            for c in 0..3 {
                p[c] = ((u32::from(p[c]) * 255 + a / 2) / a).min(255) as u8;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use base64::Engine;

    use super::{straight_alpha, thumbnail};

    #[test]
    fn a_thumbnail_without_alpha_is_opaque_and_a_premultiplied_one_is_straightened() {
        let mut none = image::RgbaImage::from_pixel(2, 1, image::Rgba([10, 20, 30, 0]));
        straight_alpha(&mut none);
        assert!(none.pixels().all(|p| p.0 == [10, 20, 30, 255]));

        // A half-covered red pixel beside a clear one: the red straightened, the clear one kept.
        let mut edge = image::RgbaImage::new(2, 1);
        edge.put_pixel(0, 0, image::Rgba([60, 0, 0, 128]));
        straight_alpha(&mut edge);
        assert_eq!(edge.get_pixel(0, 0).0, [120, 0, 0, 128]);
        assert_eq!(edge.get_pixel(1, 0).0, [0, 0, 0, 0]);
    }

    fn decoded(url: &str) -> image::RgbaImage {
        let b64 = url
            .strip_prefix("data:image/png;base64,")
            .expect("a PNG data URL");
        let bytes = base64::engine::general_purpose::STANDARD
            .decode(b64)
            .expect("base64");
        image::load_from_memory(&bytes).expect("a PNG").to_rgba8()
    }

    /// Build 10 (TASK-056): a picture's tile is drawn by the system, as Explorer draws it, fitted
    /// inside the size asked and opaque where the picture is.
    #[test]
    fn a_picture_s_thumbnail_is_the_system_s_fitted_to_the_size_asked() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("wide-red.png");
        image::RgbaImage::from_pixel(200, 100, image::Rgba([220, 20, 20, 255]))
            .save(&path)
            .unwrap();
        let url = thumbnail(&path, 48)
            .unwrap()
            .expect("Windows draws a picture's thumbnail");
        let img = decoded(&url);
        assert!(
            img.width() > 0 && img.width() <= 48 && img.height() > 0 && img.height() <= 48,
            "{}x{}",
            img.width(),
            img.height()
        );
        let centre = img.get_pixel(img.width() / 2, img.height() / 2);
        assert!(
            centre[0] > 150 && centre[1] < 90 && centre[2] < 90 && centre[3] == 255,
            "{centre:?}"
        );
    }

    /// A file the system draws no thumbnail for has none: the tile shows its type's icon.
    #[test]
    fn a_file_without_a_thumbnail_of_its_own_has_none() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("notes.txt");
        std::fs::write(&path, b"words, not a picture").unwrap();
        assert_eq!(thumbnail(&path, 48).unwrap(), None);
    }
}
