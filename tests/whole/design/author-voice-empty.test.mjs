// gdd:voice-9 — The empty states of "Tu voz" sit inside their columns, in the canvas's ink, in light and dark.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { sizeViewport } from '../support/design-page.mjs';
import { removeSpace } from '../support/space.mjs';
import { launchVoice, makeVoiceSpace, openVoice } from '../support/voice.mjs';

function emptyStates() {
  const root = document.querySelector('vv-voice');
  const sections = [...root.querySelectorAll('section')];
  const channel = (color) => color.match(/[\d.]+/g).slice(0, 3).map(Number);
  return {
    background: getComputedStyle(root.querySelector('main')).backgroundColor,
    notes: [...root.querySelectorAll('.empty')].map((note) => {
      const box = note.getBoundingClientRect();
      const column = note.closest('section').getBoundingClientRect();
      const style = getComputedStyle(note);
      return {
        column: sections.indexOf(note.closest('section')), size: style.fontSize, color: channel(style.color),
        inside: box.left >= column.left - 0.5 && box.right <= column.right + 0.5 && box.height > 0,
        heading: getComputedStyle(note.closest('section').querySelector('h2')).fontSize,
      };
    }),
    counters: /\d+\s*(palabras|rachas|%)/i.test(root.innerText),
  };
}

for (const appearance of ['light', 'dark']) {
  test(`voice-9 · the ${appearance} empty voice screen keeps its notes calm and inside their columns`, async () => {
    const space = makeVoiceSpace({ voice: false });
    let app;
    try {
      app = await launchVoice(space, { appearance });
      await sizeViewport(app.browser, 1440, 900);
      await openVoice(app.browser);
      const shown = await app.browser.execute(`return (${emptyStates.toString()})();`);
      assert.deepEqual(shown.notes.map((note) => note.column), [0, 1, 2]);
      for (const note of shown.notes) {
        assert.ok(note.inside, `the note of column ${note.column} is inside it`);
        assert.equal(note.size, '13px');
        assert.equal(note.heading, '15px');
      }
      assert.equal(shown.counters, false);
      const [red, green, blue] = shown.notes[0].color;
      const [bg] = shown.background.match(/[\d.]+/g).map(Number);
      // Secondary ink: dark on paper in light, light on paper in dark.
      assert.ok(appearance === 'light' ? Math.max(red, green, blue) < 160 && bg > 200 : Math.min(red, green, blue) > 100 && bg < 90, `${appearance} ink ${shown.notes[0].color} on ${shown.background}`);
    } finally {
      await app?.close();
      removeSpace(space);
    }
  });
}
