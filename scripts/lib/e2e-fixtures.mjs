/**
 * The app leg's own files (`scripts/e2e-app.mjs`; Build 4, TASK-005): the one
 * folder the scratch app is told to index, written fresh each run. Every name
 * is one no real disk would have, so a search that finds it found the leg's.
 *
 * Real files, small: text, two pictures (the property lens: `width:`,
 * `orientation:`), two sounds (the audio lens: `length:`, the waveform), a
 * video (`duration`), a PDF and a Word file (`author:`, `page-count:`), and a
 * folder inside a folder.
 */

import { mkdirSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { crc32, deflateSync } from 'node:zlib';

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
  // The property lens's documents (Build 5, TASK-013): `author:lovelace`.
  pdf: 'srcfx-engine-notes.pdf',
  docx: 'srcfx-engine-notes.docx',
  // Programs (Build 5, TASK-014): `binary-type:`, `signature:`. Headers
  // only, unsigned: nothing in them runs.
  armExe: 'srcfx-arm-tool.exe',
  x64Exe: 'srcfx-x64-tool.exe',
  // Archives and shortcuts (Build 5, TASK-015): `entry-count:`, `broken-link:`.
  archive: 'srcfx-bundle.zip',
  launcher: 'srcfx-old-launcher.desktop',
  // Mail (Build 5, TASK-016): `from:`, `attachment-count:`.
  mail: 'srcfx-engine-letter.eml',
  // Music (Build 6, TASK-034): an MP3's ID3 tag, `artist:` and the rest.
  song: 'srcfx-note-g.mp3',
  // A sample pack's pad (Build 6, TASK-036B): `loop:`, `root-note:`, `tempo:`.
  pad: 'srcfx-pad-loop.wav',
  // A sampler's AIFF (2026-11-18): the hover preview plays any sound, this one decoded to a WAV.
  kick: 'srcfx-kick-hit.aiff',
};

/** A message with one attachment, its bytes never decoded to answer. */
const EML = [
  'From: Ada Lovelace <ada@example.com>',
  'To: Charles Babbage <charles@example.com>',
  'Subject: Notes on the engine',
  'Date: Tue, 17 Nov 2026 09:00:00 +0000',
  'MIME-Version: 1.0',
  'Content-Type: multipart/mixed; boundary="srcfx"',
  '',
  '--srcfx',
  'Content-Type: text/plain',
  '',
  'The notes are attached.',
  '--srcfx',
  'Content-Type: application/octet-stream; name="table.bin"',
  'Content-Disposition: attachment; filename="table.bin"',
  'Content-Transfer-Encoding: base64',
  '',
  'AAECAwQFBgcICQ==',
  '--srcfx--',
  '',
].join('\r\n');

/** A Windows program's headers for `machine` (no code, no sections, no certificate). */
function pe(machine) {
  const v = Buffer.alloc(0x80 + 24 + 240);
  v.write('MZ', 0, 'latin1');
  v.writeUInt32LE(0x80, 0x3c);
  v.write('PE\0\0', 0x80, 'latin1');
  v.writeUInt16LE(machine, 0x84);
  v.writeUInt16LE(0, 0x86); // sections
  v.writeUInt16LE(240, 0x94); // optional header size
  v.writeUInt16LE(0x20b, 0x98); // PE32+
  return v;
}

/** A two-page PDF whose `/Info` names its author, title and the program that wrote it. */
function pdf() {
  const objects = [
    '<< /Type /Catalog /Pages 2 0 R >>',
    '<< /Type /Pages /Kids [3 0 R 4 0 R] /Count 2 >>',
    '<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] >>',
    '<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] >>',
    '<< /Title (Notes on the Analytical Engine) /Author (Ada Lovelace) /Creator (srcfx writer) >>',
  ];
  let body = '%PDF-1.5\n';
  const offsets = objects.map((object, i) => {
    const at = Buffer.byteLength(body);
    body += `${i + 1} 0 obj\n${object}\nendobj\n`;
    return at;
  });
  const xref = Buffer.byteLength(body);
  body += `xref\n0 ${objects.length + 1}\n0000000000 65535 f \n`;
  for (const at of offsets) body += `${String(at).padStart(10, '0')} 00000 n \n`;
  body += `trailer\n<< /Size ${objects.length + 1} /Root 1 0 R /Info 5 0 R >>\nstartxref\n${xref}\n%%EOF\n`;
  return Buffer.from(body, 'latin1');
}

/** A zip of `entries` (name → text), stored: what an Office file is, and all the lens opens. */
function zip(entries) {
  const locals = [];
  const centrals = [];
  let offset = 0;
  for (const [name, text] of Object.entries(entries)) {
    const data = Buffer.from(text, 'utf8');
    const file = Buffer.from(name, 'utf8');
    const crc = crc32(data);
    const local = Buffer.alloc(30);
    local.writeUInt32LE(0x04034b50, 0);
    local.writeUInt16LE(20, 4);
    local.writeUInt32LE(crc, 14);
    local.writeUInt32LE(data.length, 18);
    local.writeUInt32LE(data.length, 22);
    local.writeUInt16LE(file.length, 26);
    const central = Buffer.alloc(46);
    central.writeUInt32LE(0x02014b50, 0);
    central.writeUInt16LE(20, 4);
    central.writeUInt16LE(20, 6);
    central.writeUInt32LE(crc, 16);
    central.writeUInt32LE(data.length, 20);
    central.writeUInt32LE(data.length, 24);
    central.writeUInt16LE(file.length, 28);
    central.writeUInt32LE(offset, 42);
    locals.push(local, file, data);
    centrals.push(central, file);
    offset += local.length + file.length + data.length;
  }
  const directory = Buffer.concat(centrals);
  const end = Buffer.alloc(22);
  end.writeUInt32LE(0x06054b50, 0);
  end.writeUInt16LE(Object.keys(entries).length, 8);
  end.writeUInt16LE(Object.keys(entries).length, 10);
  end.writeUInt32LE(directory.length, 12);
  end.writeUInt32LE(offset, 16);
  return Buffer.concat([...locals, directory, end]);
}

/** A Word file: its two metadata parts, as Word writes them. */
function docx() {
  return zip({
    '[Content_Types].xml':
      '<?xml version="1.0"?><Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"/>',
    'docProps/core.xml':
      '<?xml version="1.0"?><cp:coreProperties xmlns:cp="http://schemas.openxmlformats.org/package/2006/metadata/core-properties" xmlns:dc="http://purl.org/dc/elements/1.1/"><dc:title>Engine notes</dc:title><dc:creator>Ada Lovelace</dc:creator></cp:coreProperties>',
    'docProps/app.xml':
      '<?xml version="1.0"?><Properties xmlns="http://schemas.openxmlformats.org/officeDocument/2006/extended-properties"><Application>srcfx writer</Application><Pages>5</Pages><Words>1843</Words></Properties>',
  });
}

/** A real PNG, `w` × `h`: a gradient from the dark ground to Freally green, drawn by any viewer
 *  (the owner, 2026-11-18, watching the hover preview: the old header-only one, with no pixels, drew
 *  as a broken picture). Every row the same, so it squeezes to a few kilobytes. */
function png(w, h) {
  const chunk = (type, data) => {
    const out = Buffer.alloc(12 + data.length);
    out.writeUInt32BE(data.length, 0);
    out.write(type, 4, 'latin1');
    data.copy(out, 8);
    out.writeUInt32BE(crc32(out.subarray(4, 8 + data.length)), 8 + data.length);
    return out;
  };
  const header = Buffer.alloc(13);
  header.writeUInt32BE(w, 0);
  header.writeUInt32BE(h, 4);
  header[8] = 8; // 8 bits a channel
  header[9] = 2; // RGB
  const row = Buffer.alloc(1 + w * 3); // filter 0, then the pixels
  for (let x = 0; x < w; x++) {
    const f = x / Math.max(1, w - 1);
    row.set([0x10 + f * (0x79 - 0x10), 0x14 + f * (0xd9 - 0x14), 0x10 + f * (0x20 - 0x10)].map(Math.round), 1 + x * 3);
  }
  return Buffer.concat([
    Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]),
    chunk('IHDR', header),
    chunk('IDAT', deflateSync(Buffer.concat(Array.from({ length: h }, () => row)))),
    chunk('IEND', Buffer.alloc(0)),
  ]);
}

/** A PCM WAV of `seconds` of a 440 Hz tone, mono, at `rate` and `bits`. */
/** A WAV with `chunks` after its audio, where samplers write `smpl`:
 *  `smpl` (one loop, middle C) and `acid` (128 BPM over 8 beats). */
function samplePad() {
  const smpl = Buffer.alloc(36 + 24);
  smpl.writeUInt32LE(22_675, 8);
  smpl.writeUInt32LE(60, 12);
  smpl.writeUInt32LE(1, 28);
  const acid = Buffer.alloc(24);
  acid.writeUInt32LE(0x02, 0);
  acid.writeUInt16LE(60, 4);
  acid.writeUInt32LE(8, 12);
  acid.writeUInt16LE(4, 16);
  acid.writeUInt16LE(4, 18);
  acid.writeFloatLE(128, 20);
  const chunk = (id, body) => {
    const head = Buffer.alloc(8);
    head.write(id, 0, 'latin1');
    head.writeUInt32LE(body.length, 4);
    return Buffer.concat([head, body]);
  };
  const out = Buffer.concat([wav(1, 44_100, 16), chunk('smpl', smpl), chunk('acid', acid)]);
  out.writeUInt32LE(out.length - 8, 4);
  return out;
}

/** A 16-bit mono AIFF of `seconds` of a decaying 60 Hz thump, big-endian, as a sampler writes one. */
function aiff(seconds, rate) {
  const frames = Math.round(seconds * rate);
  const data = Buffer.alloc(8 + frames * 2); // SSND's offset and block size, then the samples
  for (let i = 0; i < frames; i += 1) {
    const t = i / rate;
    data.writeInt16BE(Math.round(Math.sin(2 * Math.PI * 60 * t) * Math.exp(-3 * t) * 0.8 * 32767), 8 + i * 2);
  }
  // The rate as an 80-bit extended float: exponent, then the mantissa with its leading one.
  const exp = 31 - Math.clz32(rate);
  const rate80 = Buffer.alloc(10);
  rate80.writeUInt16BE(16383 + exp, 0);
  rate80.writeBigUInt64BE(BigInt(rate) << BigInt(63 - exp), 2);
  const comm = Buffer.alloc(18);
  comm.writeUInt16BE(1, 0); // mono
  comm.writeUInt32BE(frames, 2);
  comm.writeUInt16BE(16, 6);
  rate80.copy(comm, 8);
  const chunk = (id, body) => {
    const head = Buffer.alloc(8);
    head.write(id, 0, 'latin1');
    head.writeUInt32BE(body.length, 4);
    return Buffer.concat([head, body]);
  };
  const form = Buffer.concat([Buffer.from('AIFF'), chunk('COMM', comm), chunk('SSND', data)]);
  return chunk('FORM', form);
}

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

/** An MP3: an ID3v2.3 tag of text frames, then four silent MPEG-1 Layer III
 *  frames (128 kb/s, 44.1 kHz, 417 bytes each). Nothing in it plays. */
function mp3(frames) {
  const tag = Buffer.concat(
    Object.entries(frames).map(([id, text]) => {
      const body = Buffer.concat([Buffer.from([0]), Buffer.from(text, 'latin1')]);
      const head = Buffer.alloc(10);
      head.write(id, 0, 'latin1');
      head.writeUInt32BE(body.length, 4);
      return Buffer.concat([head, body]);
    })
  );
  const n = tag.length;
  const size = Buffer.from([(n >> 21) & 0x7f, (n >> 14) & 0x7f, (n >> 7) & 0x7f, n & 0x7f]);
  const frame = Buffer.alloc(417);
  frame.set([0xff, 0xfb, 0x90, 0x00]);
  return Buffer.concat([Buffer.from('ID3\x03\x00\x00', 'latin1'), size, tag, frame, frame, frame, frame]);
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
    [FIXTURE.pdf]: pdf(),
    [FIXTURE.docx]: docx(),
    [FIXTURE.armExe]: pe(0xaa64),
    [FIXTURE.x64Exe]: pe(0x8664),
    [FIXTURE.archive]: zip({ 'one.txt': 'alpha\n', 'two.txt': 'bravo\n', 'three.txt': 'charlie\n' }),
    [FIXTURE.mail]: EML,
    [FIXTURE.pad]: samplePad(),
    [FIXTURE.kick]: aiff(2, 44_100),
    [FIXTURE.song]: mp3({
      TPE1: 'Ada Lovelace',
      TALB: 'Analytical',
      TIT2: 'Note G',
      TCON: '(17)',
      TYER: '1843',
      TRCK: '7/12',
      TCOM: 'Charles Babbage',
    }),
    // A launcher whose program is gone: a local path, so it is checked.
    // Quoted, as the format asks of a path with spaces (the leg's folder
    // has them: unquoted, Exec stopped at the first, and a file of that
    // name on the owner's Desktop made the launcher look whole).
    [FIXTURE.launcher]: `[Desktop Entry]\nType=Application\nName=Old tool\nExec="${join(dir, 'srcfx-gone', 'tool.exe').replaceAll('\\', '/')}"\n`,
  };
  for (const [name, body] of Object.entries(files)) {
    const path = join(dir, name);
    mkdirSync(join(path, '..'), { recursive: true });
    writeFileSync(path, body);
  }
  return dir;
}
