// Build 11 (TASK-061A): the tray / menu-bar icon's menu, in the person's language. The app has no
// Fluent of its own, so the first window's page tells it the words (`tray_labels`, `tray.rs`), and
// again whenever the language changes; the icon waits for them.

import { call } from "./ipc/client";
import { t } from "./i18n/t";

/** The menu's words, as `tray.rs`'s `Labels` reads them. */
export function trayLabels() {
  return {
    show: t("tray-show"),
    new_window: t("menu-file-new-window"),
    options: t("menu-tools-options"),
    exit: t("menu-file-exit")
  };
}

/** Tells the app the menu's words now, and each time the language changes, until stopped. */
export function followLanguage(): () => void {
  return $effect.root(() => {
    $effect(() => {
      const labels = trayLabels();
      call<void>("tray_labels", { labels }).catch((e) => {
        console.warn("[tray] the menu's words did not reach the app:", e);
      });
    });
  });
}
