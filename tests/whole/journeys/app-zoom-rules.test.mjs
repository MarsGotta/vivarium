// How the text takes what the window's zoom leaves of the author's size (the author's decision of 29 December 2026). The zoom
// itself is Rust's rule (src-tauri/src/zoom.rs, with its own tests); this is the other half, read from the product's own module.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import '../support/ts-source.mjs';

const { sizeAt, textVariables, windowZoom } = await import('../../../ui/src/rules/text.ts');

const TEXT = { font: 'literata', width: 'medium' };

test('app-zoom · the window’s zoom and the text’s scale always multiply to the author’s size', () => {
  for (const percent of [80, 100, 130, 150, 200]) {
    const size = sizeAt(percent);
    // The zooms of windows of 960×600, 1440×900, 1728×1117 and 1000×1400 points.
    for (const zoom of [1, 1.04, size / 18, 1.5, 1.8].filter((k) => k >= 1 && k <= Math.max(1, size / 18))) {
      const variables = textVariables({ ...TEXT, size }, zoom);
      assert.ok(Math.abs(Number(variables['--vv-text-scale']) * zoom - size / 18) < 1e-9, `${percent} % at ${zoom}`);
      assert.ok(Math.abs(Number.parseFloat(variables['--vv-prose-size']) * zoom - size) < 1e-9, `the part at ${percent} % at ${zoom}`);
    }
  }
});

test('app-zoom · where the window has room, the text is drawn as at 100 %', () => {
  assert.deepEqual(textVariables({ ...TEXT, size: 27 }, 1.5), { ...textVariables({ ...TEXT, size: 18 }, 1), '--vv-window-zoom': '1.5' });
});

test('app-zoom · the page reads its zoom from its own pixels, less the screen’s, and never takes one under 1', () => {
  for (const [ratio, screen, zoom] of [[1, 1, 1], [2, 2, 1], [1.5, 1, 1.5], [3, 2, 1.5], [1.2699999809265137, 1, 1.27], [2.0799999, 2, 1.04], [1, 2, 1]]) {
    assert.equal(windowZoom(ratio, screen), zoom, `${ratio} on ${screen}`);
  }
});
