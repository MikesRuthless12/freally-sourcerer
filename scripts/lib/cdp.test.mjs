// The app leg's launch environment (`scratchEnv`): the window it drives answers on the port it
// was given, and makes no sound on the owner's speakers.
import assert from 'node:assert/strict';
import { test } from 'node:test';

import { scratchEnv } from './cdp.mjs';

test("the leg's page is silent, by the browser's own switch: nothing is kept", () => {
  const args = scratchEnv({}, 'scratch-temp', 9333).WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS;
  assert.match(args, /--remote-debugging-port=9333(\s|$)/);
  // ⛔ Never an audio session muted instead: Windows keeps that for every WebView2 app.
  assert.match(args, /(^|\s)--mute-audio(\s|$)/);
});
