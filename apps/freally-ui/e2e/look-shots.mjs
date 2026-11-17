// The display's before/after pictures: the two surfaces Sourcerer draws
// from data (the audio preview's waveform, the statistics popover's
// bars), photographed from the REAL built interface in each theme.
//
// The owner judges the look from pictures, so the same script takes the
// BEFORE and the AFTER: same fixture, same window, same framing. Only the
// drawing differs between the two.
//
// Run from apps/freally-ui, after `pnpm build`:
//   node e2e/look-shots.mjs "<out folder>" BEFORE
//   node e2e/look-shots.mjs "<out folder>" AFTER
//
// Not a test and not in CI: it asserts nothing but "the surface showed".
import { createServer } from "node:http";
import { mkdir, readFile } from "node:fs/promises";
import { extname, join, resolve } from "node:path";
import { chromium } from "@playwright/test";

const [outArg, label = "BEFORE"] = process.argv.slice(2);
if (!outArg) {
  console.error('usage: node e2e/look-shots.mjs "<out folder>" BEFORE|AFTER');
  process.exit(2);
}
const OUT = resolve(outArg);
const DIST = resolve("dist");
const MOCK = resolve("e2e/tauri-mock.js");

const MIME = {
  ".html": "text/html",
  ".js": "text/javascript",
  ".css": "text/css",
  ".json": "application/json",
  ".svg": "image/svg+xml",
  ".png": "image/png",
  ".ico": "image/x-icon",
  ".woff2": "font/woff2",
};

function serveDist() {
  const server = createServer(async (req, res) => {
    const path = decodeURIComponent(new URL(req.url, "http://x").pathname);
    const file = join(DIST, path === "/" ? "index.html" : path);
    try {
      const body = await readFile(file.startsWith(DIST) ? file : join(DIST, "index.html"));
      res.writeHead(200, { "content-type": MIME[extname(file)] ?? "application/octet-stream" });
      res.end(body);
    } catch {
      res.writeHead(404).end();
    }
  });
  return new Promise((done) => server.listen(0, "127.0.0.1", () => done(server)));
}

// Runs in the page after tauri-mock.js. The mock's own waveform is 64
// points of a sine and its audio is zero bytes, which shows neither what
// a real file's 800 peaks look like nor a played part. This swaps in a
// track-shaped envelope and a silent WAV of the same length, so the real
// <audio> element has a duration and the real seek path draws the played
// part. Everything is computed from a fixed seed: the BEFORE and the
// AFTER get the same numbers.
function fixtures() {
  const SECONDS = 213;

  function seeded(seed) {
    let a = seed >>> 0;
    return () => {
      a = (a + 0x6d2b79f5) >>> 0;
      let t = a;
      t = Math.imul(t ^ (t >>> 15), t | 1);
      t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
      return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
    };
  }

  function peaks(count) {
    const rand = seeded(20261116);
    const out = [];
    for (let i = 0; i < count; i++) {
      const at = i / count;
      // A quiet intro, two loud sections with a break between, a fade.
      const section =
        at < 0.08 ? 0.25 + at * 3 : at < 0.42 ? 0.72 : at < 0.5 ? 0.38 : at < 0.9 ? 0.86 : 0.86 * (1 - (at - 0.9) / 0.1);
      const beat = 0.75 + 0.25 * Math.abs(Math.sin(i * 0.39));
      const grain = 0.7 + 0.3 * rand();
      out.push(Math.max(0.02, Math.min(1, section * beat * grain)));
    }
    return out;
  }

  function silentWav(seconds) {
    const rate = 8000;
    const n = rate * seconds;
    const buf = new ArrayBuffer(44 + n);
    const v = new DataView(buf);
    const text = (at, s) => [...s].forEach((c, i) => v.setUint8(at + i, c.charCodeAt(0)));
    text(0, "RIFF");
    v.setUint32(4, 36 + n, true);
    text(8, "WAVEfmt ");
    v.setUint32(16, 16, true);
    v.setUint16(20, 1, true);
    v.setUint16(22, 1, true);
    v.setUint32(24, rate, true);
    v.setUint32(28, rate, true);
    v.setUint16(32, 1, true);
    v.setUint16(34, 8, true);
    text(36, "data");
    v.setUint32(40, n, true);
    new Uint8Array(buf, 44).fill(0x80);
    return buf;
  }

  // What the analysis measures beside each slice's loudest sample: its
  // highest and its lowest sample (a band that is not the same above and
  // below) and its loudness inside the band. From the same peaks, so the
  // BEFORE picture (peaks alone) and the AFTER are of one track.
  function envelope(count) {
    const loudest = peaks(count);
    const rand = seeded(1116);
    const highs = [];
    const lows = [];
    const body = [];
    for (const peak of loudest) {
      const above = rand() < 0.5;
      const other = peak * (0.72 + 0.26 * rand());
      highs.push(above ? peak : other);
      lows.push(above ? -other : -peak);
      body.push(peak * (0.34 + 0.2 * rand()));
    }
    return { peaks: loudest, highs, lows, body };
  }

  const answers = {
    media_waveform: () => ({
      ...envelope(800),
      duration_ms: SECONDS * 1000,
      codec: "flac",
      sample_rate: 44100,
      channels: 2,
      lufs_integrated: -14.2,
    }),
    media_bytes: () => silentWav(SECONDS),
    query_stats: () => ({
      files: 48213,
      folders: 1906,
      total_bytes: 268_415_923_114,
      by_kind: [
        { key: "image", count: 18422, bytes: 61_204_118_002 },
        { key: "document", count: 11903, bytes: 9_882_410_337 },
        { key: "audio", count: 7310, bytes: 58_114_002_610 },
        { key: "video", count: 2204, bytes: 131_009_442_118 },
        { key: "archive", count: 1188, bytes: 7_904_118_220 },
        { key: "other", count: 7186, bytes: 301_831_827 },
      ],
      by_extension: [
        { key: "jpg", count: 14210, bytes: 44_120_331_008 },
        { key: "pdf", count: 6120, bytes: 6_102_441_190 },
        { key: "flac", count: 4188, bytes: 49_310_442_007 },
        { key: "png", count: 3902, bytes: 12_008_114_664 },
        { key: "docx", count: 3311, bytes: 1_204_118_331 },
        { key: "mp3", count: 2907, bytes: 8_114_220_403 },
        { key: "mp4", count: 1840, bytes: 118_204_331_118 },
        { key: "zip", count: 1022, bytes: 7_204_118_002 },
      ],
      largest: {
        name: "archive-2025.zip",
        path: "D:\\Backups\\archive-2025.zip",
        size: 812_441_990,
        modified_ms: 1752900000000 - 7 * 86_400_000,
      },
      oldest: {
        name: "main.rs",
        path: "C:\\Users\\mike\\Projects\\sourcerer\\src\\main.rs",
        size: 14_882,
        modified_ms: 1752900000000 - 800 * 86_400_000,
      },
      newest: {
        name: "notes.txt",
        path: "C:\\Users\\mike\\Desktop\\notes.txt",
        size: 2_130,
        modified_ms: 1752900000000,
      },
      histograms: [
        {
          key: "megapixels",
          counted: 18422,
          buckets: [
            { label: "0-2", count: 2104 },
            { label: "2-5", count: 3880 },
            { label: "5-10", count: 4422 },
            { label: "10-20", count: 6210 },
            { label: "20-50", count: 1702 },
            { label: "50+", count: 104 },
          ],
        },
        {
          key: "orientation",
          counted: 18422,
          buckets: [
            { label: "landscape", count: 12880 },
            { label: "portrait", count: 4920 },
            { label: "square", count: 622 },
          ],
        },
      ],
      truncated: false,
    }),
  };

  const bridge = window.__TAURI_INTERNALS__;
  const invoke = bridge.invoke;
  bridge.invoke = (cmd, args) => (cmd in answers ? Promise.resolve(answers[cmd](args)) : invoke(cmd, args));
}

async function shoot(browser, base, theme) {
  const context = await browser.newContext({
    // Tall enough that the statistics popover (70 % of the window at
    // most) shows every section without scrolling.
    viewport: { width: 1440, height: 1280 },
    deviceScaleFactor: 2,
    colorScheme: theme,
  });
  await context.addInitScript({ path: MOCK });
  await context.addInitScript(fixtures);
  const page = await context.newPage();
  await page.goto(base);
  // The pictures are of the app, not of where the pointer was: the fleet
  // cursor's ring and dot stay out of them.
  await page.addStyleTag({ content: ".freally-cursor { display: none !important; }" });
  await page.getByTestId("search-input").waitFor();
  await page.getByText("quarterly-report.pdf").first().waitFor({ timeout: 15_000 });
  await page.evaluate((name) => document.documentElement.setAttribute("data-theme", name), theme);

  // 1. The statistics popover.
  await page.getByTestId("result-count").click();
  const stats = page.getByRole("dialog", { name: "Result statistics" });
  await stats.getByText("By extension").waitFor();
  await page.waitForTimeout(400);
  await stats.screenshot({ path: join(OUT, `statistics-${label}-${theme}.png`) });
  await page.keyboard.press("Escape");

  // 2. The audio preview: its waveform, a third of the way played.
  const pane = page.locator("aside.preview");
  if (!(await pane.isVisible())) await page.keyboard.press("Alt+p");
  await pane.waitFor();
  await page.getByText("podcast-episode-12.mp3").first().click();
  await pane.locator("audio").waitFor({ state: "attached" });
  await page.waitForFunction(() => {
    const audio = document.querySelector("aside.preview audio");
    return audio && audio.duration > 0;
  });
  // ⚠ Until the transport's own clock shows it. The first window is cold, and
  // a seek made the instant the track has a length was once undone by the
  // player settling (the dark picture stood at 0:00 while the light one was
  // right): the picture is taken of a player that shows where it is.
  for (let attempt = 0; attempt < 20; attempt++) {
    await page.evaluate(() => {
      const audio = document.querySelector("aside.preview audio");
      if (audio && audio.duration > 0) audio.currentTime = audio.duration * 0.38;
    });
    await page.waitForTimeout(300);
    const shown = await page.evaluate(() => document.querySelector("aside.preview .time")?.textContent);
    if (shown === "1:20") break;
    if (attempt === 19) throw new Error(`the player never showed 1:20 (it shows ${shown})`);
  }
  await page.waitForTimeout(300);
  // The pane runs the window's whole height and the player sits at its
  // top: frame the pane's header and the player, not the empty rest.
  const paneBox = await pane.boundingBox();
  const playerBox = await pane.locator(".player").boundingBox();
  await page.screenshot({
    path: join(OUT, `waveform-${label}-${theme}.png`),
    clip: {
      x: paneBox.x,
      y: paneBox.y,
      width: paneBox.width,
      height: playerBox.y + playerBox.height + 14 - paneBox.y,
    },
  });

  // And the whole window, so the surface is seen where it lives.
  await page.screenshot({ path: join(OUT, `window-${label}-${theme}.png`) });
  await context.close();
}

await mkdir(OUT, { recursive: true });
const server = await serveDist();
const base = `http://127.0.0.1:${server.address().port}/`;
const browser = await chromium.launch(process.env.PW_CHANNEL ? { channel: process.env.PW_CHANNEL } : {});
try {
  for (const theme of ["dark", "light"]) {
    await shoot(browser, base, theme);
    console.log(`${label} ${theme}: statistics, waveform, window`);
  }
} finally {
  await browser.close();
  server.close();
}
console.log(`pictures in ${OUT}`);
