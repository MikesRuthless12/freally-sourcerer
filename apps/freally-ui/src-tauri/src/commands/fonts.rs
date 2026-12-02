//! The font families installed on this computer, for Options › Fonts & Colors.
//!
//! Asked of the system by the app, never by the page: the webview's own way,
//! `window.queryLocalFonts()`, opens a browser permission prompt ("http://
//! tauri.localhost wants to use the fonts on your computer"), found by the
//! owner on 2026-11-17. Empty where the app does not ask the system (macOS,
//! Linux): the panel then keeps its own short list.

/// Every family once, sorted as a person reads a list (case aside).
#[tauri::command]
pub fn fonts_installed() -> Vec<String> {
    let mut families = families();
    families.sort_by_key(|f| f.to_lowercase());
    families.dedup();
    families
}

#[cfg(windows)]
fn families() -> Vec<String> {
    use windows::Win32::Foundation::LPARAM;
    use windows::Win32::Graphics::Gdi::{
        DEFAULT_CHARSET, EnumFontFamiliesExW, GetDC, LOGFONTW, ReleaseDC, TEXTMETRICW,
    };

    unsafe extern "system" fn each(
        font: *const LOGFONTW,
        _metrics: *const TEXTMETRICW,
        _kind: u32,
        found: LPARAM,
    ) -> i32 {
        // SAFETY: `found` is the `Vec` below, alive for the whole call, and
        // GDI hands a valid `LOGFONTW` for each family.
        let (found, face) = unsafe { (&mut *(found.0 as *mut Vec<String>), &(*font).lfFaceName) };
        let len = face.iter().position(|&c| c == 0).unwrap_or(face.len());
        let name = String::from_utf16_lossy(&face[..len]);
        // An `@` name is a family set vertically, for East Asian text: the same family again.
        if !name.is_empty() && !name.starts_with('@') {
            found.push(name);
        }
        1
    }

    let mut found: Vec<String> = Vec::new();
    let every = LOGFONTW {
        lfCharSet: DEFAULT_CHARSET,
        ..Default::default()
    };
    // SAFETY: the screen's device context, released before returning; the
    // callback only writes to `found`, which outlives the call.
    unsafe {
        let screen = GetDC(None);
        // No screen to ask (a service session, a remote session going away):
        // no families, rather than enumerating on a null context (Gemini's
        // review, B-47).
        if screen.is_invalid() {
            return found;
        }
        EnumFontFamiliesExW(
            screen,
            &every,
            Some(each),
            LPARAM(&mut found as *mut Vec<String> as isize),
            0,
        );
        ReleaseDC(None, screen);
    }
    found
}

#[cfg(not(windows))]
fn families() -> Vec<String> {
    Vec::new()
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;

    #[test]
    fn the_installed_families_are_listed_once_each_in_order() {
        let families = fonts_installed();
        // Every Windows ships these two.
        assert!(families.iter().any(|f| f == "Arial"), "{families:?}");
        assert!(families.iter().any(|f| f == "Segoe UI"), "{families:?}");
        assert!(families.iter().all(|f| !f.starts_with('@')));
        let mut sorted = families.clone();
        sorted.sort_by_key(|f| f.to_lowercase());
        sorted.dedup();
        assert_eq!(families, sorted);
    }
}
