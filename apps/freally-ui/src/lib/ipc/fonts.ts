import { call } from "./client";

/**
 * The font families installed on this computer, as the system lists them
 * (empty where the app cannot ask the system itself). Asked of the app, never
 * of the webview: `window.queryLocalFonts()` opens a browser permission prompt
 * ("http://tauri.localhost wants to use the fonts on your computer").
 */
export function installed(): Promise<string[]> {
  return call<string[]>("fonts_installed");
}
