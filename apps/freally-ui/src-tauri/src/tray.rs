//! Build 11 (TASK-061A): the tray / menu-bar icon, as Options › UI › Tray / Menu Bar sets it. The
//! icon sits in Windows' notification area, in macOS's menu bar (unproven until a Mac runs it),
//! and on Linux where the desktop shows indicators (AppIndicator; a desktop without them shows
//! none). It shows while *Show tray / menu-bar icon* is on, and goes the moment it is turned off.
//!
//! A press on it brings the first window forward, or opens a new search window when *Open new
//! window from tray icon* is on: on Windows a double click, or a single one when *Single click
//! tray / menu bar* is on; macOS reports only the single click, and Linux no press at all, only
//! the menu. The menu: Show Freally Sourcerer, New Search Window, Options…, Exit, in the person's
//! language: the first window's page sends the words (`tray_labels`), so the icon waits for it.
//!
//! Closing the first window quits the app, unless *Run in background* is ticked and the icon is
//! there to come back by (record 101, the owner's word of 2026-12-05: real, off by default): then
//! it hides, and the app and its indexer go on in the tray until File › Exit or the menu's Exit.

use std::sync::Mutex;

use serde::{Deserialize, Serialize};
use tauri::menu::{MenuBuilder, MenuItemBuilder};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, Runtime};

use crate::commands::settings::{SettingsState, SettingsStore};
use crate::splash::MAIN_WINDOW;

/// The icon's id: the app has one.
pub const TRAY_ID: &str = "sourcerer";

/// The menu's items. Not command ids: the app's menu relay sends every menu's clicks to the page,
/// which runs only the ids it knows, and these are the tray's own.
pub const SHOW: &str = "tray.show";
pub const NEW_WINDOW: &str = "tray.new_window";
pub const OPTIONS: &str = "tray.options";
pub const EXIT: &str = "tray.exit";

/// Told to the first window's page when the menu's Options… is chosen.
pub const OPEN_OPTIONS: &str = "tray-options";

/// The menu's words, as the first window's page reads them in the person's language.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Labels {
    pub show: String,
    pub new_window: String,
    pub options: String,
    pub exit: String,
}

/// The words the page last sent; none until it has.
#[derive(Default)]
pub struct TrayState {
    labels: Mutex<Option<Labels>>,
}

/// What Options › UI › Tray / Menu Bar says.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Choices {
    pub shown: bool,
    pub single_click: bool,
    pub new_window: bool,
}

impl Choices {
    /// As the settings keep them; a setting never saved is its default (shown, a double click,
    /// the first window).
    pub fn of(settings: &SettingsState) -> Self {
        let flag = |key: &str, default: bool| {
            settings
                .extras
                .get(key)
                .and_then(serde_json::Value::as_bool)
                .unwrap_or(default)
        };
        Self {
            shown: flag("show_tray_icon", true),
            single_click: flag("single_click_tray", false),
            new_window: flag("open_new_window_from_tray", false),
        }
    }
}

/// Options › UI › Tray / Menu Bar › *Run in background*, as the settings keep it (record 101).
/// ⛔ A key of its own: the one the panel showed before (`run_in_background`) was saved ticked
/// by default and read by nothing, so a saved tick there was never anyone's choice. Off unless
/// ticked since.
pub const BACKGROUND: &str = "background_on_close";

/// Whether closing the first window leaves the app running in the tray: only when the person
/// asked for it and there is an icon to come back by (without one, a hidden window would be
/// lost: the hotkey or a second launch alone would bring it back).
pub fn keeps_running(background: bool, choices: Choices, icon_possible: bool) -> bool {
    background && choices.shown && icon_possible
}

/// [`keeps_running`], as this app's settings and desktop say now.
pub fn hides_on_close<R: Runtime>(app: &AppHandle<R>) -> bool {
    let store = app.state::<SettingsStore>();
    let settings = store.state.lock().unwrap_or_else(|p| p.into_inner());
    let background = settings
        .extras
        .get(BACKGROUND)
        .and_then(serde_json::Value::as_bool)
        .unwrap_or(false);
    keeps_running(background, Choices::of(&settings), can_show())
}

/// A press on the icon, as the system reports it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Press {
    Click,
    DoubleClick,
}

/// What a press does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Nothing,
    ShowFirst,
    NewWindow,
}

/// What `press` does under `choices`. `windows`: the system tells a double click from two single
/// ones; elsewhere a click is all there is, and it always answers.
pub fn action(press: Press, choices: Choices, windows: bool) -> Action {
    let answers = match press {
        Press::DoubleClick => !choices.single_click,
        Press::Click => choices.single_click || !windows,
    };
    match (answers, choices.new_window) {
        (false, _) => Action::Nothing,
        (true, false) => Action::ShowFirst,
        (true, true) => Action::NewWindow,
    }
}

fn choices<R: Runtime>(app: &AppHandle<R>) -> Choices {
    let store = app.state::<SettingsStore>();
    let settings = store.state.lock().unwrap_or_else(|p| p.into_inner());
    Choices::of(&settings)
}

/// The icon put as the settings and the page's words say: made, its menu's words changed, or
/// taken away. On the app's own thread, never waited for.
pub fn sync<R: Runtime>(app: &AppHandle<R>) {
    let shown = choices(app).shown;
    let labels = app
        .state::<TrayState>()
        .labels
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .clone();
    let on_main = app.clone();
    let _ = app.run_on_main_thread(move || {
        if let Err(e) = put(&on_main, labels.filter(|_| shown && can_show())) {
            tracing::warn!("the tray icon could not be put: {e}");
        }
    });
}

/// Whether this desktop can hold the icon. On Linux it needs the AppIndicator library, which the
/// icon loads when it is built and panics without: looked for first, once, and without it there
/// is no icon. Elsewhere the system always can.
#[cfg(target_os = "linux")]
fn can_show() -> bool {
    static FOUND: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *FOUND.get_or_init(|| {
        let found = [
            "libayatana-appindicator3.so.1",
            "libappindicator3.so.1",
            "libayatana-appindicator3.so",
            "libappindicator3.so",
        ]
        .iter()
        // SAFETY: a system library loaded by name, as the icon's own loader loads it a moment
        // later; its handle is dropped at once.
        .any(|name| unsafe { libloading::Library::new(name) }.is_ok());
        if !found {
            tracing::info!("no AppIndicator library on this desktop: no tray icon");
        }
        found
    })
}

#[cfg(not(target_os = "linux"))]
fn can_show() -> bool {
    true
}

fn put<R: Runtime>(app: &AppHandle<R>, labels: Option<Labels>) -> tauri::Result<()> {
    let Some(labels) = labels else {
        app.remove_tray_by_id(TRAY_ID);
        return Ok(());
    };
    let menu = MenuBuilder::new(app)
        .item(&MenuItemBuilder::with_id(SHOW, &labels.show).build(app)?)
        .item(&MenuItemBuilder::with_id(NEW_WINDOW, &labels.new_window).build(app)?)
        .item(&MenuItemBuilder::with_id(OPTIONS, &labels.options).build(app)?)
        .separator()
        .item(&MenuItemBuilder::with_id(EXIT, &labels.exit).build(app)?)
        .build()?;
    if let Some(tray) = app.tray_by_id(TRAY_ID) {
        return tray.set_menu(Some(menu));
    }
    let mut tray = TrayIconBuilder::with_id(TRAY_ID)
        .tooltip("Freally Sourcerer")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_tray_icon_event(|tray, event| {
            let press = match event {
                TrayIconEvent::Click {
                    button: MouseButton::Left,
                    button_state: MouseButtonState::Up,
                    ..
                } => Press::Click,
                TrayIconEvent::DoubleClick {
                    button: MouseButton::Left,
                    ..
                } => Press::DoubleClick,
                _ => return,
            };
            pressed(tray.app_handle(), press);
        })
        .on_menu_event(|app, event| chosen(app, event.id().as_ref()));
    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }
    tray.build(app).map(|_| ())
}

/// The icon pressed.
pub fn pressed<R: Runtime>(app: &AppHandle<R>, press: Press) {
    match action(press, choices(app), cfg!(windows)) {
        Action::Nothing => {}
        Action::ShowFirst => show_first(app),
        Action::NewWindow => new_window(app),
    }
}

/// One of the menu's items chosen.
pub fn chosen<R: Runtime>(app: &AppHandle<R>, item: &str) {
    match item {
        SHOW => show_first(app),
        NEW_WINDOW => new_window(app),
        OPTIONS => {
            show_first(app);
            let _ = app.emit_to(MAIN_WINDOW, OPEN_OPTIONS, ());
        }
        EXIT => app.exit(0),
        _ => {}
    }
}

/// The first window, restored and in front, through the intro as the hotkey brings it: during the
/// intro, the intro ends first.
fn show_first<R: Runtime>(app: &AppHandle<R>) {
    crate::splash::bring_forward(app);
}

/// A new search window. ⛔ Built off the app's own thread, which a press answers on: a webview
/// built there waits on that thread and never loads (`search_windows`).
fn new_window<R: Runtime>(app: &AppHandle<R>) {
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        if let Err(e) = crate::search_windows::window_new_search(app).await {
            tracing::warn!("a new search window from the tray: {e}");
        }
    });
}

/// The menu's words in the person's language, from the first window's page: kept, and the icon
/// put with them.
#[tauri::command]
pub fn tray_labels<R: Runtime>(
    app: AppHandle<R>,
    labels: Labels,
    state: tauri::State<'_, TrayState>,
) {
    *state.labels.lock().unwrap_or_else(|p| p.into_inner()) = Some(labels);
    sync(&app);
}

/// The words the icon's menu shows, when it is shown (the app leg's `e2e_tray`).
pub fn shown_with<R: Runtime>(app: &AppHandle<R>) -> Option<Labels> {
    app.tray_by_id(TRAY_ID)?;
    app.state::<TrayState>()
        .labels
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .clone()
}

#[cfg(test)]
mod tests {
    use super::*;

    const DEFAULTS: Choices = Choices {
        shown: true,
        single_click: false,
        new_window: false,
    };

    /// Record 101 (the owner, 2026-12-05): *Run in background*, real and off by default, never
    /// hiding the window with no icon to come back by; an old saved tick of the key the panel
    /// showed before is no choice.
    #[test]
    fn closing_keeps_the_app_only_when_asked_and_with_an_icon_to_come_back_by() {
        assert!(keeps_running(true, DEFAULTS, true));
        assert!(!keeps_running(false, DEFAULTS, true), "off: closing quits");
        let no_icon = Choices {
            shown: false,
            ..DEFAULTS
        };
        assert!(
            !keeps_running(true, no_icon, true),
            "no icon to come back by"
        );
        assert!(
            !keeps_running(true, DEFAULTS, false),
            "a desktop with no tray"
        );

        let mut settings = SettingsState::defaults();
        assert_eq!(
            settings.extras.get(BACKGROUND),
            Some(&serde_json::Value::Bool(false))
        );
        settings
            .extras
            .insert("run_in_background".into(), serde_json::Value::Bool(true));
        let background = settings
            .extras
            .get(BACKGROUND)
            .and_then(serde_json::Value::as_bool);
        assert_eq!(background, Some(false), "the old key's tick is read past");
    }

    #[test]
    fn on_windows_a_double_click_shows_the_first_window_and_a_single_one_nothing() {
        assert_eq!(
            action(Press::DoubleClick, DEFAULTS, true),
            Action::ShowFirst
        );
        assert_eq!(action(Press::Click, DEFAULTS, true), Action::Nothing);
    }

    #[test]
    fn single_click_set_a_click_answers_and_a_double_click_does_not_twice() {
        let single = Choices {
            single_click: true,
            ..DEFAULTS
        };
        assert_eq!(action(Press::Click, single, true), Action::ShowFirst);
        assert_eq!(action(Press::DoubleClick, single, true), Action::Nothing);
    }

    #[test]
    fn where_there_is_no_double_click_a_click_always_answers() {
        assert_eq!(action(Press::Click, DEFAULTS, false), Action::ShowFirst);
    }

    #[test]
    fn new_window_set_a_press_opens_a_search_window() {
        let new = Choices {
            new_window: true,
            ..DEFAULTS
        };
        assert_eq!(action(Press::DoubleClick, new, true), Action::NewWindow);
    }

    #[test]
    fn the_settings_never_saved_are_the_defaults_and_saved_ones_are_read() {
        let mut settings = SettingsState::defaults();
        assert_eq!(
            Choices::of(&settings),
            DEFAULTS,
            "as Options › UI shows them"
        );
        settings.extras.clear();
        assert_eq!(Choices::of(&settings), DEFAULTS);
        settings
            .extras
            .insert("show_tray_icon".into(), serde_json::Value::Bool(false));
        settings
            .extras
            .insert("single_click_tray".into(), serde_json::Value::Bool(true));
        settings.extras.insert(
            "open_new_window_from_tray".into(),
            serde_json::Value::Bool(true),
        );
        assert_eq!(
            Choices::of(&settings),
            Choices {
                shown: false,
                single_click: true,
                new_window: true
            }
        );
    }
}
