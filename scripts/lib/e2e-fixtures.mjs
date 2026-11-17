/**
 * The app leg's own files (`scripts/e2e-app.mjs`; Build 4, TASK-005): the one
 * folder the scratch app is told to index, written fresh each run. Every name
 * is one no real disk would have, so a search that finds it found the leg's.
 *
 * Real files, small: text, two pictures (the property lens: `width:`,
 * `orientation:`), two sounds (the audio lens: `length:`, the waveform), a
 * video (`duration`), and a folder inside a folder.
 */

import { mkdirSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';

/** Every fixture, by what the specs call it: its path under the folder. */
export const FIXTURE = {
  notes: 'srcfx-notes-alpha.txt',
  report: 'srcfx-quarterly-report-2026.md',
  wide: 'srcfx-wide-photo.png',
  tall: 'srcfx-tall-photo.png',
  tone: 'srcfx-tone-3s.wav',
  longTone: 'srcfx-tone-long.wav',
  clip: 'srcfx-clip.mp4',
  nested: join('srcfx-sub', 'srcfx-deep', 'srcfx-nested-file.txt'),
  // A Han name: Search › Match CJK Phonetics finds it by its pinyin, `wenjian`.
  cjk: 'srcfx-文件.txt',
};

/** A PNG header: the signature, IHDR, and an IDAT (no pixels are needed). */
function png(w, h) {
  const v = [];
  const u32 = (n) => [(n >>> 24) & 255, (n >>> 16) & 255, (n >>> 8) & 255, n & 255];
  v.push(0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a);
  v.push(...u32(13), ...Buffer.from('IHDR'), ...u32(w), ...u32(h), 8, 2, 0, 0, 0, 0, 0, 0, 0);
  v.push(...u32(4), ...Buffer.from('IDAT'), 0, 0, 0, 0, 0, 0, 0, 0);
  return Buffer.from(v);
}

/** A PCM WAV of `seconds` of a 440 Hz tone, mono, at `rate` and `bits`. */
function wav(seconds, rate, bits) {
  const frames = Math.round(seconds * rate);
  const bytes = bits / 8;
  const data = Buffer.alloc(frames * bytes);
  for (let i = 0; i < frames; i += 1) {
    const s = Math.sin((2 * Math.PI * 440 * i) / rate) * 0.5;
    if (bits === 16) data.writeInt16LE(Math.round(s * 32767), i * 2);
    else data.writeUInt8(Math.round(128 + s * 127), i);
  }
  const head = Buffer.alloc(44);
  head.write('RIFF', 0);
  head.writeUInt32LE(36 + data.length, 4);
  head.write('WAVE', 8);
  head.write('fmt ', 12);
  head.writeUInt32LE(16, 16);
  head.writeUInt16LE(1, 20); // PCM
  head.writeUInt16LE(1, 22); // mono
  head.writeUInt32LE(rate, 24);
  head.writeUInt32LE(rate * bytes, 28);
  head.writeUInt16LE(bytes, 32);
  head.writeUInt16LE(bits, 34);
  head.write('data', 36);
  head.writeUInt32LE(data.length, 40);
  return Buffer.concat([head, data]);
}

/** An MP4 with just enough `moov`/`mvhd` for its duration. */
function mp4(seconds) {
  const box = (kind, payload) => {
    const head = Buffer.alloc(8);
    head.writeUInt32BE(payload.length + 8, 0);
    head.write(kind, 4);
    return Buffer.concat([head, payload]);
  };
  const mvhd = Buffer.alloc(100);
  mvhd.writeUInt32BE(1000, 12); // timescale
  mvhd.writeUInt32BE(seconds * 1000, 16);
  const ftyp = Buffer.concat([Buffer.from('isom'), Buffer.alloc(4), Buffer.from('isommp42')]);
  return Buffer.concat([box('ftyp', ftyp), box('moov', box('mvhd', mvhd))]);
}

/** Writes every fixture under `dir` (made fresh by the caller); answers `dir`. */
export function writeFixtures(dir) {
  const files = {
    [FIXTURE.notes]: 'The app leg wrote this file. alpha bravo charlie.\n',
    [FIXTURE.report]: '# Quarterly report 2026\n\nWritten by the app leg.\n',
    [FIXTURE.wide]: png(1920, 1080),
    [FIXTURE.tall]: png(1080, 1920),
    [FIXTURE.tone]: wav(3, 44_100, 16),
    [FIXTURE.longTone]: wav(200, 8_000, 8),
    [FIXTURE.clip]: mp4(12),
    [FIXTURE.nested]: 'Two folders down.\n',
    [FIXTURE.cjk]: 'A Han name.\n',
  };
  for (const [name, body] of Object.entries(files)) {
    const path = join(dir, name);
    mkdirSync(join(path, '..'), { recursive: true });
    writeFileSync(path, body);
  }
  return dir;
}
