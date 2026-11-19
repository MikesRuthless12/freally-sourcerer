import { spawn, spawnSync } from 'node:child_process';
import { existsSync, mkdirSync, readdirSync, writeFileSync } from 'node:fs';
import { homedir } from 'node:os';
import { join } from 'node:path';
import {
  type Browser,
  type CDPSession,
  type Locator,
  type Page,
  chromium,
  expect,
} from '@playwright/test';

/**
 * The feature videos' camera and hand: the real app over CDP, a drawn cursor,
 * eased moves, typing at a person's pace, and the window's own frames cut into a
 * looping WebM. ▶ Freally MIDI Master's `showcase/director.ts` (the owner, 2026-10-05), taken as it
 * is by Freally Sourcerer (Build 5.9, TASK-031); only the app's opening is Sourcerer's.
 *
 * ⛔ **The cursor is drawn into the page because a recording has no pointer.**
 * Playwright's mouse is CDP input, not the OS cursor — the owner's own mouse is never
 * moved, and nothing would show where a click lands. So the page gets an arrow
 * that follows every `mousemove`, a ring on every press, and a badge for the
 * keys a tour presses.
 *
 * ⚠ **Built with the CSSOM and the Web Animations API, never a `<style>` tag or
 * a `style=""` attribute**: the editor's Content-Security-Policy refuses inline
 * styles, and both of those are inline styles. Setting `element.style` from a
 * script is not.
 */

/**
 * The box every video's frames are scaled into, in pixels. The page itself is
 * the maximized window's, whatever size that is on the machine filming it.
 */
const VIDEO = { width: 1920, height: 1080 } as const;
const FPS = 30;

type Point = { x: number; y: number };

const sleep = (ms: number) => new Promise((resolve) => setTimeout(resolve, ms));

// ── the app ────────────────────────────────────────────────────────────────

/**
 * The real app's page, past its first run, its index ready (Freally Sourcerer, Build 5.9,
 * TASK-031: `npm run showcase`, the app leg's launcher in its `--showcase` mode).
 *
 * ⚠ **Dark, because the site is**: a fresh profile follows the system theme, which would make the
 * colour of a video depend on the machine it was filmed on.
 */
export async function openApp(): Promise<{ browser: Browser; page: Page; director: Director }> {
  const endpoint = process.env.SHOWCASE_CDP;
  if (!endpoint)
    throw new Error('SHOWCASE_CDP is not set: run `npm run showcase`, which starts the app');
  const browser = await chromium.connectOverCDP(endpoint);
  let page: Page | null = null;
  const deadline = Date.now() + 30_000;
  while (!page && Date.now() < deadline) {
    // the app's page, never the Freally intro's own window (`splash.html`)
    page =
      browser
        .contexts()
        .flatMap((context) => context.pages())
        .find((p) => /tauri\.localhost|index\.html/.test(p.url()) && !/splash\.html/.test(p.url())) ?? null;
    if (!page) await sleep(500);
  }
  if (!page) throw new Error('no WebView2 page served the app');
  await page.waitForLoadState('domcontentloaded');

  const cdp = await page.context().newCDPSession(page);
  await cdp.send('Emulation.setEmulatedMedia', {
    features: [{ name: 'prefers-color-scheme', value: 'dark' }],
  });

  await pastFirstRun(page);
  console.log('[showcase] past the first run');
  await expect(page.getByTestId('search-input')).toBeVisible({ timeout: 60_000 });

  const director = new Director(page);
  await director.ready();
  return { browser, page, director };
}

/**
 * A fresh profile's first launch, off camera: the agreement, scrolled to its end as a reader must
 * (I Agree waits for it), then the wizard given the showcase's own folder (`SRC_FIXTURES`, the
 * app leg's fixtures: files the app generates, never a person's), English and the dark theme.
 * The scratch profile's, never the owner's.
 */
async function pastFirstRun(page: Page): Promise<void> {
  const search = page.getByTestId('search-input');
  const eula = page.getByTestId('eula');
  const wizard = page.getByRole('dialog', { name: 'First-run wizard' });
  const deadline = Date.now() + 90_000;
  while (Date.now() < deadline) {
    if (await eula.isVisible().catch(() => false)) {
      await eula.getByTestId('eula-text').evaluate((el) => {
        el.scrollTop = el.scrollHeight;
        el.dispatchEvent(new Event('scroll'));
      });
      const agree = eula.getByTestId('eula-agree');
      await expect(agree).toBeEnabled({ timeout: 10_000 });
      await agree.click();
      await eula.waitFor({ state: 'hidden', timeout: 15_000 });
      console.log('[showcase] agreement accepted (scratch profile)');
      continue;
    }
    if (await wizard.isVisible().catch(() => false)) {
      const fixtures = process.env.SRC_FIXTURES ?? '';
      if (fixtures) {
        await wizard.getByPlaceholder('…or paste a path').fill(fixtures);
        await wizard.getByRole('button', { name: 'Add', exact: true }).click();
      }
      await wizard.getByRole('button', { name: 'Next' }).click();
      await wizard.getByRole('combobox').selectOption('en');
      await wizard.getByRole('button', { name: 'Next' }).click();
      await wizard.getByRole('radio', { name: 'Dark', exact: true }).click();
      await wizard.getByRole('button', { name: 'Finish' }).click();
      await wizard.waitFor({ state: 'hidden', timeout: 15_000 });
      console.log('[showcase] first run answered (scratch profile)');
      continue;
    }
    if (await search.isVisible().catch(() => false)) return;
    await sleep(500);
  }
  throw new Error('the app never came past its first run');
}

// ── the hand ───────────────────────────────────────────────────────────────

/** Runs in the page: the arrow, the press ring and the key badge. */
function installCursor(accentFallback: string) {
  const id = 'showcase-cursor';
  if (document.getElementById(id)) return;
  const accent =
    getComputedStyle(document.documentElement).getPropertyValue('--color-primary').trim() ||
    accentFallback;
  const top = '2147483647';

  // ⛔⛔ **EVERYTHING DRAWN GOES IN A LAYER THAT CANCELS THE PAGE'S ZOOM.**
  // the owner, 2026-10-12, of the maximized promos: *"it's not clicking the
  // button's in the right spot … it's clicking below them"*. WindowFit zooms
  // the root (`root.style.zoom`), so a fixed box at `left: x` inside it is
  // drawn at `x · zoom`: the arrow and its ring landed below and right of the
  // real press (the clicks themselves were right — the app still answered).
  // A layer at `zoom: 1 / root` puts its children back in the window's own
  // pixels, and it follows the root whenever WindowFit changes it.
  const layer = document.createElement('div');
  layer.id = 'showcase-layer';
  Object.assign(layer.style, {
    position: 'fixed',
    left: '0',
    top: '0',
    width: '0',
    height: '0',
    pointerEvents: 'none',
    zIndex: top,
  });
  const unzoom = () => {
    const root = Number.parseFloat(getComputedStyle(document.documentElement).zoom) || 1;
    layer.style.zoom = String(1 / root);
  };
  unzoom();
  new MutationObserver(unzoom).observe(document.documentElement, {
    attributes: true,
    attributeFilter: ['style'],
  });
  document.body.appendChild(layer);

  // ⛔ **The app's own cursor is filmed where it shows** (the fleet cursor,
  // `src/cursor-kit`; owner, 2026-10-23): the drawn arrow steps aside wherever
  // the ring is on screen, and stands in only where the ring hands the pointer
  // to the system's cursor (a resize edge, a text field), which no recording
  // can see.
  const aside = document.createElement('style');
  aside.textContent =
    'html:has(.freally-cursor[data-shown]:not([data-native])) #showcase-cursor { visibility: hidden; }';
  document.head.appendChild(aside);

  const cursor = document.createElement('div');
  cursor.id = id;
  Object.assign(cursor.style, {
    position: 'fixed',
    left: '0',
    top: '0',
    width: '28px',
    height: '28px',
    pointerEvents: 'none',
    zIndex: top,
    filter: 'drop-shadow(0 2px 3px rgba(0,0,0,0.55))',
    transformOrigin: '3px 2px',
    willChange: 'transform',
  });
  const svg = document.createElementNS('http://www.w3.org/2000/svg', 'svg');
  svg.setAttribute('viewBox', '0 0 24 24');
  svg.setAttribute('width', '28');
  svg.setAttribute('height', '28');
  const path = document.createElementNS('http://www.w3.org/2000/svg', 'path');
  path.setAttribute(
    'd',
    'M3 2 L3 19.6 L7.7 15.5 L10.7 22.2 L13.8 20.8 L10.9 14.3 L17.2 14.3 Z',
  );
  path.setAttribute('fill', '#ffffff');
  path.setAttribute('stroke', '#0b0e0b');
  path.setAttribute('stroke-width', '1.4');
  path.setAttribute('stroke-linejoin', 'round');
  svg.appendChild(path);
  // Over a text field the app hands the pointer to the system's I-beam (the owner, 2026-11-17:
  // "it only needs to make the I beam over the search textbox"): the stand-in is that I-beam,
  // never an arrow (found 2026-11-18 in the first clips: an arrow drawn over the search box).
  const beam = document.createElementNS('http://www.w3.org/2000/svg', 'path');
  beam.setAttribute('d', 'M8.5 3 H11 Q12 3 12 4 Q12 3 13 3 H15.5 M12 4 V20 M8.5 21 H11 Q12 21 12 20 Q12 21 13 21 H15.5');
  beam.setAttribute('fill', 'none');
  beam.setAttribute('stroke', '#ffffff');
  beam.setAttribute('stroke-width', '1.6');
  beam.setAttribute('stroke-linecap', 'round');
  beam.style.display = 'none';
  const beamEdge = beam.cloneNode() as SVGPathElement;
  beamEdge.setAttribute('stroke', '#0b0e0b');
  beamEdge.setAttribute('stroke-width', '3.4');
  // The dark edge under the white stroke, as the arrow's outline is.
  svg.appendChild(beamEdge);
  svg.appendChild(beam);
  cursor.appendChild(svg);
  layer.appendChild(cursor);

  let x = 0;
  let y = 0;
  let text = false;
  const place = () => {
    // The arrow's tip is its hotspot; the I-beam's middle is.
    cursor.style.transform = text ? `translate(${x - 14}px, ${y - 14}px)` : `translate(${x - 3}px, ${y - 2}px)`;
  };
  document.addEventListener(
    'mousemove',
    (event) => {
      x = event.clientX;
      y = event.clientY;
      // The cursor kit's own rule (`cursorKind`): `auto` over a field typing goes into is the
      // system's I-beam, as is an asked-for `text`.
      const el = event.target instanceof Element ? event.target : null;
      const asked = el ? getComputedStyle(el).cursor : '';
      const typing =
        !!el &&
        ((el as HTMLElement).isContentEditable ||
          el.localName === 'textarea' ||
          (el.localName === 'input' &&
            !['button', 'checkbox', 'radio', 'range', 'color', 'file', 'submit', 'reset', 'image', 'hidden'].includes(
              (el as HTMLInputElement).type,
            )));
      const nowText = asked === 'text' || asked === 'vertical-text' || (asked === 'auto' && typing);
      if (nowText !== text) {
        text = nowText;
        path.style.display = text ? 'none' : '';
        beam.style.display = beamEdge.style.display = text ? '' : 'none';
      }
      place();
    },
    { capture: true, passive: true },
  );
  document.addEventListener(
    'mousedown',
    (event) => {
      const ring = document.createElement('div');
      Object.assign(ring.style, {
        position: 'fixed',
        left: `${event.clientX - 20}px`,
        top: `${event.clientY - 20}px`,
        width: '40px',
        height: '40px',
        borderRadius: '50%',
        border: `3px solid ${accent}`,
        boxShadow: `0 0 12px ${accent}`,
        pointerEvents: 'none',
        zIndex: top,
      });
      layer.appendChild(ring);
      ring
        .animate(
          [
            { transform: 'scale(0.3)', opacity: 1 },
            { transform: 'scale(1.35)', opacity: 0 },
          ],
          { duration: 520, easing: 'cubic-bezier(0.16, 1, 0.3, 1)' },
        )
        .finished.then(() => ring.remove());
      cursor.animate(
        [
          { transform: `translate(${x - 3}px, ${y - 2}px) scale(1)` },
          { transform: `translate(${x - 3}px, ${y - 2}px) scale(0.82)` },
          { transform: `translate(${x - 3}px, ${y - 2}px) scale(1)` },
        ],
        { duration: 220, easing: 'ease-out' },
      );
    },
    { capture: true, passive: true },
  );

  const badge = document.createElement('div');
  badge.id = `${id}-keys`;
  Object.assign(badge.style, {
    position: 'fixed',
    // ⚠ Mid-screen, not at the foot: the foot is where the keyboard is, and a
    // badge over the keys hides what the keys just did.
    left: '50%',
    top: '42%',
    transform: 'translate(-50%, -50%)',
    padding: '10px 18px',
    borderRadius: '12px',
    background: 'rgba(9, 12, 9, 0.9)',
    border: `1px solid ${accent}`,
    boxShadow: '0 10px 30px rgba(0,0,0,0.5)',
    color: '#eef4ea',
    font: '600 20px/1.2 "Inter Variable", Inter, "Segoe UI", system-ui, sans-serif',
    letterSpacing: '0.02em',
    pointerEvents: 'none',
    zIndex: top,
    opacity: '0',
  });
  layer.appendChild(badge);
}

/** Runs in the page: show `label` in the key badge for `ms`. */
function flashKeys({ label, ms }: { label: string; ms: number }) {
  const badge = document.getElementById('showcase-cursor-keys');
  if (!badge) return;
  badge.textContent = label;
  badge.animate(
    [
      { opacity: 0 },
      { opacity: 1, offset: 0.12 },
      { opacity: 1, offset: 0.82 },
      { opacity: 0 },
    ],
    {
      duration: ms,
      easing: 'ease-out',
    },
  );
}

/**
 * Runs in the page: the promos' caption across the foot of the frame and their
 * full-frame title card (the owner, 2026-10-12: *"a promo story or 2 … that
 * showcases my product and what you can do with it"*). Built like the cursor:
 * the CSSOM and the Web Animations API, never inline style tags.
 */
function installCaptions(accentFallback: string) {
  if (document.getElementById('showcase-caption')) return;
  const accent =
    getComputedStyle(document.documentElement).getPropertyValue('--color-primary').trim() ||
    accentFallback;
  const top = '2147483646';
  const font = '"Inter Variable", Inter, "Segoe UI", system-ui, sans-serif';

  const caption = document.createElement('div');
  caption.id = 'showcase-caption';
  Object.assign(caption.style, {
    position: 'fixed',
    left: '50%',
    bottom: '26px',
    transform: 'translateX(-50%)',
    maxWidth: '80%',
    padding: '14px 28px 16px',
    borderRadius: '14px',
    background: 'rgba(6, 9, 6, 0.92)',
    borderLeft: `4px solid ${accent}`,
    boxShadow: '0 14px 40px rgba(0,0,0,0.6)',
    color: '#f1f6ee',
    textAlign: 'center',
    pointerEvents: 'none',
    zIndex: top,
    opacity: '0',
  });
  const line = document.createElement('div');
  Object.assign(line.style, { font: `800 30px/1.15 ${font}`, letterSpacing: '0.01em' });
  const sub = document.createElement('div');
  Object.assign(sub.style, {
    font: `600 17px/1.3 ${font}`,
    color: accent,
    marginTop: '6px',
    letterSpacing: '0.04em',
    textTransform: 'uppercase',
  });
  caption.append(line, sub);
  const layer = document.getElementById('showcase-layer') ?? document.body;
  layer.appendChild(caption);

  const card = document.createElement('div');
  card.id = 'showcase-card';
  Object.assign(card.style, {
    position: 'fixed',
    inset: '0',
    display: 'flex',
    flexDirection: 'column',
    alignItems: 'center',
    justifyContent: 'center',
    gap: '18px',
    background:
      'radial-gradient(ellipse at center, rgba(14,22,12,0.94) 0%, rgba(3,5,3,0.98) 70%)',
    pointerEvents: 'none',
    // ⚠ The cursor's own index, and added after it, so a card covers the hand:
    // a title card is a cut away from the app, not a page the hand is on.
    zIndex: '2147483647',
    opacity: '0',
  });
  const kicker = document.createElement('div');
  Object.assign(kicker.style, {
    font: `700 20px/1 ${font}`,
    color: accent,
    letterSpacing: '0.42em',
    textTransform: 'uppercase',
  });
  const title = document.createElement('div');
  Object.assign(title.style, {
    font: `900 76px/1.05 ${font}`,
    color: '#f4f8f1',
    letterSpacing: '-0.01em',
    textAlign: 'center',
    textShadow: `0 0 36px ${accent}55`,
  });
  const rule = document.createElement('div');
  Object.assign(rule.style, {
    width: '120px',
    height: '4px',
    borderRadius: '2px',
    background: accent,
    boxShadow: `0 0 18px ${accent}`,
  });
  const tag = document.createElement('div');
  Object.assign(tag.style, {
    font: `600 26px/1.3 ${font}`,
    color: '#cfd8ca',
    textAlign: 'center',
  });
  card.append(kicker, title, rule, tag);
  layer.appendChild(card);
}

/** Runs in the page: `title` (and `sub` under it) across the foot for `ms`. */
function showCaption({ title, sub, ms }: { title: string; sub: string; ms: number }) {
  const caption = document.getElementById('showcase-caption');
  if (!caption) return;
  const [line, under] = Array.from(caption.children) as HTMLElement[];
  line.textContent = title;
  under.textContent = sub;
  under.style.display = sub ? 'block' : 'none';
  for (const running of caption.getAnimations()) running.cancel();
  caption.animate(
    [
      { opacity: 0, transform: 'translate(-50%, 18px)' },
      { opacity: 1, transform: 'translate(-50%, 0)', offset: 0.1 },
      { opacity: 1, transform: 'translate(-50%, 0)', offset: 0.9 },
      { opacity: 0, transform: 'translate(-50%, 8px)' },
    ],
    { duration: ms, easing: 'ease-out' },
  );
}

/** Runs in the page: the title card over the whole frame for `ms`. */
function showCard({
  kicker,
  title,
  tag,
  ms,
}: {
  kicker: string;
  title: string;
  tag: string;
  ms: number;
}) {
  const card = document.getElementById('showcase-card');
  if (!card) return;
  const [k, t, , g] = Array.from(card.children) as HTMLElement[];
  k.textContent = kicker;
  t.textContent = title;
  g.textContent = tag;
  card.animate(
    [
      { opacity: 0, transform: 'scale(1.04)' },
      { opacity: 1, transform: 'scale(1)', offset: 0.14 },
      { opacity: 1, transform: 'scale(1)', offset: 0.86 },
      { opacity: 0, transform: 'scale(0.99)' },
    ],
    { duration: ms, easing: 'ease-out' },
  );
}

const easeInOut = (t: number) => (t < 0.5 ? 4 * t * t * t : 1 - (-2 * t + 2) ** 3 / 2);

/**
 * The hand that moves through a tour. Every gesture is paced for a person
 * watching: moves glide on a slight arc and take longer the further they go, a
 * click lands, pauses, then presses, and text is typed a key at a time.
 */
export class Director {
  private at: Point = { x: 0, y: 0 };

  constructor(readonly page: Page) {}

  async ready(): Promise<void> {
    const { width, height } = await this.page.evaluate(() => ({
      width: innerWidth,
      height: innerHeight,
    }));
    this.at = { x: width * 0.6, y: height * 0.55 };
    await this.page.evaluate(installCursor, '#79d920');
    await this.page.evaluate(installCaptions, '#79d920');
    await this.page.mouse.move(this.at.x, this.at.y);
  }

  /** Where a locator's centre is, on screen. */
  async centre(target: Locator): Promise<Point> {
    await target.scrollIntoViewIfNeeded();
    const box = await target.boundingBox();
    if (!box) throw new Error(`nothing to point at: ${target}`);
    return { x: box.x + box.width / 2, y: box.y + box.height / 2 };
  }

  /**
   * Glide to `target`: an eased path with a slight bow, like a hand. `straight`: no bow, for a
   * path that must stay on one row (into a submenu, whose parent menu closes it the moment the
   * hand crosses another of its rows).
   */
  async moveTo(target: Locator | Point, ms?: number, { straight = false } = {}): Promise<void> {
    const to = 'x' in target ? target : await this.centre(target);
    const from = this.at;
    const dx = to.x - from.x;
    const dy = to.y - from.y;
    const distance = Math.hypot(dx, dy);
    if (distance < 1) return;
    const duration = ms ?? Math.min(1100, Math.max(380, 260 + distance * 0.6));
    const bow = straight ? 0 : Math.min(60, distance * 0.08);
    const nx = -dy / distance;
    const ny = dx / distance;
    const start = Date.now();
    for (;;) {
      const t = Math.min(1, (Date.now() - start) / duration);
      const e = easeInOut(t);
      const arc = Math.sin(Math.PI * e) * bow;
      await this.page.mouse.move(from.x + dx * e + nx * arc, from.y + dy * e + ny * arc);
      if (t >= 1) break;
      await sleep(10);
    }
    this.at = to;
  }

  /** Point, settle, press — held for `hold` ms, as a played key is. */
  async click(target: Locator | Point, hold = 90): Promise<void> {
    await this.moveTo(target);
    await sleep(160);
    await this.page.mouse.down();
    await sleep(hold);
    await this.page.mouse.up();
    await sleep(320);
  }

  /**
   * Choose `value` in a native `<select>`, saying so in the badge.
   *
   * ⚠ **Never clicked open**: WebView2 draws a native select's list in a window
   * of its own, which the screencast cannot see — and which would sit open on
   * the real screen. So the hand points at it and the value is set as the
   * keyboard would set it; the badge says what was chosen.
   */
  async choose(select: Locator, value: string, label: string): Promise<void> {
    await this.moveTo(select);
    await sleep(250);
    await this.page.evaluate(flashKeys, { label, ms: 1500 });
    await select.selectOption(value);
    await sleep(1100);
  }

  /** Point at something and rest there, so a viewer can find it. */
  async point(target: Locator | Point, rest = 700): Promise<void> {
    await this.moveTo(target);
    await sleep(rest);
  }

  /** Type into whatever has focus, a key at a time, at a person's uneven pace. */
  async type(text: string): Promise<void> {
    for (const ch of text) {
      await this.page.keyboard.type(ch);
      await sleep(60 + Math.random() * 70);
    }
  }

  /** Press a shortcut and show it in the badge (`label` defaults to the keys). */
  async press(keys: string, label = keys.replace(/\+/g, ' + ')): Promise<void> {
    await this.page.evaluate(flashKeys, { label, ms: 1400 });
    await sleep(250);
    await this.page.keyboard.press(keys);
    await sleep(900);
  }

  /** A caption across the foot for `ms`; the hand carries on under it. */
  async caption(title: string, sub = '', ms = 2800): Promise<void> {
    await this.page.evaluate(showCaption, { title, sub, ms });
  }

  /** A full-frame title card, held for `ms` before the hand moves again. */
  async card(kicker: string, title: string, tag: string, ms: number): Promise<void> {
    await this.page.evaluate(showCard, { kicker, title, tag, ms });
    await sleep(ms);
  }

  /** Press on `target`, move by (`dx`, `dy`) at a hand's pace, let go: a knob turned. */
  async drag(target: Locator | Point, dx: number, dy: number, ms = 900): Promise<void> {
    await this.moveTo(target);
    await sleep(160);
    await this.page.mouse.down();
    const from = this.at;
    const start = Date.now();
    for (;;) {
      const t = Math.min(1, (Date.now() - start) / ms);
      const e = easeInOut(t);
      await this.page.mouse.move(from.x + dx * e, from.y + dy * e);
      if (t >= 1) break;
      await sleep(16);
    }
    this.at = { x: from.x + dx, y: from.y + dy };
    await sleep(120);
    await this.page.mouse.up();
    await sleep(300);
  }

  async hold(ms: number): Promise<void> {
    await sleep(ms);
  }

  /**
   * A still for the site, at the screen's own pixels: the cursor and the badge
   * out of the picture, the turning wordmark caught facing front (it holds
   * there for the first second of every seven).
   *
   * ⚠ **No device-scale override.** Re-laying the live window at scale 2 for
   * the shot visibly re-drew the whole UI mid-take (the owner, 2026-10-12: *"did
   * something weird to the video and the UI"*); a maximized window on his
   * screen is ~2560 px across, which is plenty for the site.
   */
  async still(file: string): Promise<void> {
    const cdp = await this.page.context().newCDPSession(this.page);
    // ⚠ The wait comes BEFORE the hand is hidden: it can take seven seconds,
    // and a hand gone that long reads as one that went off the screen.
    await this.page.waitForFunction(
      () => {
        const turn = document.querySelector('.wordmark__spin')?.getAnimations()[0];
        return !turn || Number(turn.currentTime) % 7000 < 300;
      },
      null,
      { timeout: 15_000, polling: 16 },
    );
    // The fleet cursor's ring too (`src/cursor-kit`): a still shows the app, not
    // where the last click left the pointer.
    const SHOWN = '#showcase-cursor, #showcase-cursor-keys, .freally-cursor';
    await this.page.evaluate((shown) => {
      for (const el of document.querySelectorAll<HTMLElement>(shown))
        el.style.visibility = 'hidden';
    }, SHOWN);
    const shot = await cdp.send('Page.captureScreenshot', {
      format: 'png',
      captureBeyondViewport: false,
    });
    writeFileSync(file, Buffer.from(shot.data, 'base64'));
    // Cleared rather than set visible, so each goes back to what its own
    // stylesheet says (the ring hidden where the system's cursor stands).
    await this.page.evaluate((shown) => {
      for (const el of document.querySelectorAll<HTMLElement>(shown)) el.style.visibility = '';
    }, SHOWN);
    await cdp.detach();
  }
}

// ── the camera ─────────────────────────────────────────────────────────────

type Frame = { jpeg: Buffer; at: number };

/**
 * The window's own frames, as the compositor paints them (CDP
 * `Page.startScreencast`), cut into a constant-rate WebM.
 *
 * ⚠ **A screencast sends a frame only when something changed**, so each frame
 * is held until the next one's timestamp — a still screen is still in the video
 * for exactly as long as it was on screen.
 */
export class Camera {
  private frames: Frame[] = [];
  private session: CDPSession | null = null;
  private lastWall = 0;
  private posterAt: number | null = null;
  private marks: Record<string, number> = {};

  constructor(readonly page: Page) {}

  async roll(): Promise<void> {
    this.session = await this.page.context().newCDPSession(this.page);
    this.session.on('Page.screencastFrame', (frame) => {
      this.frames.push({
        jpeg: Buffer.from(frame.data, 'base64'),
        at: frame.metadata.timestamp ?? Date.now() / 1000,
      });
      this.lastWall = Date.now() / 1000;
      void this.session
        ?.send('Page.screencastFrameAck', { sessionId: frame.sessionId })
        .catch(() => {});
    });
    await this.session.send('Page.startScreencast', {
      format: 'jpeg',
      quality: 92,
      maxWidth: VIDEO.width,
      maxHeight: VIDEO.height,
      everyNthFrame: 1,
    });
  }

  /**
   * This moment, in seconds from the video's first frame, written to
   * `<name>.json` beside it: a promo's beat drops on one.
   */
  mark(name: string): void {
    const first = this.frames[0]?.at;
    if (first === undefined) throw new Error(`mark ${name}: the camera has no frame yet`);
    this.marks[name] = Date.now() / 1000 - first;
  }

  /** The frame on screen now becomes the video's poster (default: the last). */
  poster(): void {
    this.posterAt = this.frames.length - 1;
  }

  /** Stop, and write `<name>.webm` and `<name>.jpg` to `SHOWCASE_OUT`. */
  async cut(name: string): Promise<string> {
    if (!this.session) throw new Error('the camera never rolled');
    const stopWall = Date.now() / 1000;
    await this.session.send('Page.stopScreencast');
    const frames = this.frames;
    if (frames.length === 0) throw new Error(`${name}: the screencast sent no frames`);
    const out = process.env.SHOWCASE_OUT ?? join(process.cwd(), 'target', 'showcase', 'videos');
    const end = frames[frames.length - 1].at + (stopWall - this.lastWall);
    // `SHOWCASE_PEEK=1`: a frame every two seconds beside the video, to check a
    // take (where the hand landed) without playing it.
    if (process.env.SHOWCASE_PEEK) {
      const peek = join(out, `${name}-peek`);
      mkdirSync(peek, { recursive: true });
      for (let t = 0, i = 0; t < end - frames[0].at; t += 2) {
        while (i + 1 < frames.length && frames[i + 1].at - frames[0].at <= t) i += 1;
        writeFileSync(join(peek, `${String(t).padStart(3, '0')}s.jpg`), frames[i].jpeg);
      }
    }
    const poster = frames[this.posterAt ?? frames.length - 1];
    writeFileSync(join(out, `${name}.jpg`), poster.jpeg);
    const file = join(out, `${name}.webm`);
    await encode(frames, end, file);
    if (Object.keys(this.marks).length > 0) {
      writeFileSync(
        join(out, `${name}.json`),
        `${JSON.stringify({ seconds: end - frames[0].at, marks: this.marks }, null, 2)}\n`,
      );
    }
    return file;
  }
}

/**
 * Playwright's own ffmpeg (mjpeg in, VP8 WebM out), from its browser cache.
 *
 * ⚠ **One that encodes VP8, asked, never the newest there.** The cache is shared
 * by every repo's Playwright: a sibling's install (2026-10-12) added
 * `ffmpeg-1013`, which encodes VP9 only, and every take died "Encoder not
 * found". Picking the revision our Playwright names missed it again here
 * (2026-11-17): under pnpm, `playwright-core` is not in this app's own
 * `node_modules`, so the newest was taken. Each one is asked for its encoders.
 */
function ffmpegPath(): string {
  if (process.env.SHOWCASE_FFMPEG) return process.env.SHOWCASE_FFMPEG;
  const cache =
    process.env.PLAYWRIGHT_BROWSERS_PATH ??
    join(process.env.LOCALAPPDATA ?? join(homedir(), 'AppData', 'Local'), 'ms-playwright');
  const found = existsSync(cache)
    ? readdirSync(cache)
        .filter((name) => name.startsWith('ffmpeg-'))
        .map((name) => join(cache, name, 'ffmpeg-win64.exe'))
        .filter((path) => existsSync(path))
    : [];
  const vp8 = (path: string) =>
    /\slibvpx\s/.test(spawnSync(path, ['-hide_banner', '-encoders'], { encoding: 'utf8', windowsHide: true }).stdout ?? '');
  const path = found.find(vp8);
  if (!path)
    throw new Error(
      `no ffmpeg that encodes VP8 among ${found.length}: run \`npx playwright install ffmpeg\`, or set SHOWCASE_FFMPEG`,
    );
  return path;
}

async function encode(frames: Frame[], end: number, file: string): Promise<void> {
  const ffmpeg = spawn(
    ffmpegPath(),
    [
      '-loglevel',
      'error',
      '-y',
      '-f',
      'image2pipe',
      '-c:v',
      'mjpeg',
      '-framerate',
      String(FPS),
      '-i',
      'pipe:0',
      '-an',
      // ⚠ Even sides, which 4:2:0 needs: a maximized window is whatever size it is.
      '-vf',
      'scale=trunc(iw/2)*2:trunc(ih/2)*2',
      '-c:v',
      'libvpx',
      '-pix_fmt',
      'yuv420p',
      // ⚠ A user interface is flat colour and sharp text: VP8 holds it at a
      // modest rate, and every video is on a site that ships all of them.
      '-b:v',
      '2500k',
      '-crf',
      '10',
      '-qmin',
      '0',
      '-qmax',
      '40',
      '-deadline',
      'good',
      '-cpu-used',
      '1',
      '-g',
      String(FPS * 2),
      file,
    ],
    { stdio: ['pipe', 'inherit', 'inherit'], windowsHide: true },
  );
  const done = new Promise<void>((resolve, reject) => {
    ffmpeg.on('error', reject);
    ffmpeg.on('close', (code) =>
      code === 0 ? resolve() : reject(new Error(`ffmpeg exited ${code}`)),
    );
  });
  let index = 0;
  for (let t = frames[0].at; t < end; t += 1 / FPS) {
    while (index + 1 < frames.length && frames[index + 1].at <= t) index += 1;
    if (!ffmpeg.stdin.write(frames[index].jpeg)) {
      await new Promise((resolve) => ffmpeg.stdin.once('drain', resolve));
    }
  }
  ffmpeg.stdin.end();
  await done;
}
