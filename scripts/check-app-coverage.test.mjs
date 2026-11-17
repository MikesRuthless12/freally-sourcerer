/**
 * The app leg's coverage check (`scripts/check-app-coverage.mjs`), its own
 * test. Run with `node --test`.
 *
 * Build 4 closeout's code review: a feature was credited by any passed test
 * whose tag merely began with its id (`@view-details` passed `view`), and a
 * spec's comment (a JSDoc ` @see`) was read as a tag naming no feature.
 */

import assert from 'node:assert/strict';
import { describe, it } from 'node:test';

import { tagsInSpec, titleTags } from './check-app-coverage.mjs';

describe('the app leg coverage check', () => {
  it('credits a feature only by its whole tag', () => {
    assert.deepEqual([...titleTags('opens the details @view-details')], ['view-details']);
    assert.deepEqual([...titleTags('the view @view')], ['view']);
    assert.deepEqual([...titleTags('two at once @search-name @search')].sort(), ['search', 'search-name']);
  });

  it("reads a spec's tags from its test titles, never from a comment", () => {
    const spec = [
      '/** The view, as the docs say. @see docs/view.md */',
      '// a note to self @todo',
      'test("opens the details @view-details", async () => {});',
      'test(',
      '  "the view @view",',
      '  async () => {}',
      ');',
    ].join('\n');
    assert.deepEqual([...tagsInSpec(spec)].sort(), ['view', 'view-details']);
  });
});
