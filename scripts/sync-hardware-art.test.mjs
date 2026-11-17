/**
 * ⛔ The hardware art's own test (`scripts/sync-hardware-art.mjs`, Build 5.9, TASK-026): the
 * pieces this app draws, copied from the Freally playbook byte for byte. Run with `node --test`.
 */

import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { cpSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { describe, it } from 'node:test';

import { ROOT } from './lib/common.mjs';
import { DEST, PIECES, piecesFiles, problems, VARIANTS } from './sync-hardware-art.mjs';

const manifest = () => JSON.parse(readFileSync(join(DEST, 'manifest.json'), 'utf8'));

/** A scratch copy of the committed art, handed to `body`, removed after. */
function scratch(body) {
  const dir = mkdtempSync(join(tmpdir(), 'sourcerer-hardware-'));
  try {
    cpSync(DEST, dir, { recursive: true });
    body(dir);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}

describe('the hardware art', () => {
  it('is exactly its manifest, in both variants', () => {
    assert.deepEqual(problems(manifest()), []);
    for (const variant of VARIANTS)
      assert.ok(manifest().files.some((file) => file.path === `${variant}/button_atlas.webp`), variant);
  });

  it('holds only the pieces this app draws, and every state of each', () => {
    assert.deepEqual(PIECES, ['button', 'slider', 'lamp', 'switch']);
    for (const variant of VARIANTS) {
      const anchors = JSON.parse(readFileSync(join(DEST, variant, 'hardware.json'), 'utf8'));
      const want = piecesFiles(anchors).map((name) => `${variant}/${name}`);
      const have = manifest().files.map((file) => file.path).filter((path) => path.startsWith(`${variant}/`));
      assert.deepEqual(have, want);
      // the lamp's four states, the key's atlas and the thumb
      for (const name of ['lamp_off.webp', 'lamp_on.webp', 'lamp_warn.webp', 'lamp_stop.webp', 'button_atlas.webp', 'slider_thumb.webp', 'switch_track_on.webp', 'switch_track_off.webp', 'switch_knob.webp', 'switch_knob_shadow.webp'])
        assert.ok(want.includes(`${variant}/${name}`), `${variant}/${name}`);
      assert.ok(!want.some((path) => /knob_atlas|knob_pointer|fader|toggle|meter/.test(path)), 'a piece this app does not draw');
    }
  });

  it('names a piece the set does not have', () => {
    assert.throws(() => piecesFiles({ button: {} }, ['button', 'harp']), /the set has no harp/);
  });

  it('names a changed byte, a missing file and a stray, inside a variant or beside one', () => {
    scratch((dir) => {
      const lamp = join(dir, 'dark', 'lamp_on.webp');
      writeFileSync(lamp, Buffer.concat([readFileSync(lamp), Buffer.from([0])]));
      rmSync(join(dir, 'light', 'slider_thumb.webp'));
      writeFileSync(join(dir, 'dark', 'old.png'), 'not part of the set');
      writeFileSync(join(dir, 'notes.txt'), 'nor this');
      assert.deepEqual(problems(manifest(), dir).sort(), [
        'dark/lamp_on.webp is not the set\'s (edited?)',
        'dark/old.png is not in the set',
        'light/slider_thumb.webp is missing',
        'notes.txt is not in the set',
      ]);
    });
  });

  it('git keeps every byte as the playbook wrote it', () => {
    const inGit = spawnSync('git', ['rev-parse', '--is-inside-work-tree'], { cwd: ROOT, encoding: 'utf8' }).stdout.trim() === 'true';
    if (!inGit) return; // the Linux leg copies the tree without `.git`
    const paths = [...manifest().files.map((file) => file.path), 'manifest.json'].map((p) => `apps/freally-ui/public/ui/hardware/${p}`);
    const out = spawnSync('git', ['check-attr', '--stdin', 'text'], { cwd: ROOT, encoding: 'utf8', input: `${paths.join('\n')}\n` }).stdout;
    for (const path of paths) assert.match(out, new RegExp(`${path.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')}: text: unset`), path);
  });
});
