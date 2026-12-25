// gdd:spelling-6 — The spelling underline, the count in the status bar and the settings of the dictionary read as the boards
// draw them (SinIA, Chat and the «Ortografía» cell of AjustesSecciones), in light and dark. The menu over a misspelling is
// now the one menu of the text (ClicDerecho, 24 December 2026), held to its cells in text-menu.test.mjs.
import assert from 'node:assert/strict';
import { artboardRenderer } from '../support/artboard.mjs';
import { boards } from '../support/same-words.mjs';
import { WORD, openSpellingPart, openSpellingSettings, spellingApp, spellingSpace, waitForMarks, writeDictionary } from '../support/spelling.mjs';
import { closeWork } from '../support/ui.mjs';

function measureMark() {
  const mark = document.querySelector('.vv-spell');
  const css = getComputedStyle(mark);
  return [mark.textContent, css.textDecorationLine, css.textDecorationStyle, css.textDecorationColor,
    css.textDecorationThickness, css.textUnderlineOffset];
}

function measureSwitch() {
  // Ajustes puts the switch left of its label in every section (REVISION4 U34): the row is the switch with its label.
  const control = document.querySelector('ki-switch');
  const box = control.getBoundingClientRect();
  const css = getComputedStyle(control.parentElement);
  const content = control.parentElement.getBoundingClientRect().left + parseFloat(css.paddingLeft) + parseFloat(css.borderLeftWidth);
  return Math.round(box.left - content);
}

const spelling = async (appearance, work) => {
  const after = [];
  const t = { after: (hook) => after.push(hook) };
  try {
    const space = spellingSpace(t, 'Una tristesa.\n');
    writeDictionary(space, ['Calloway', 'Ris', 'porfa']);
    const app = await spellingApp(t, space, { appearance, env: { VIVARIUM_DEBUG_SPELLING: 'vio a y la dijo sí una otra tristeza tristes' } });
    await openSpellingPart(app.browser);
    await waitForMarks(app.browser, [WORD]);
    await work({ app, browser: app.browser, appearance });
  } finally {
    for (const hook of after.reverse()) await hook();
  }
};

boards('spelling-6 · the underline, the status bar and the dictionary', spelling, [
  { go: async ({ browser, appearance }) => {
    const renderer = await artboardRenderer();
    try {
      const drawn = (await renderer.render(appearance === 'dark' ? 'OscuroSinIA' : 'SinIA')).page;
      assert.deepEqual(await browser.execute(measureMark), await drawn.evaluate(measureMark));
    } finally {
      await renderer.close();
    }
  }, board: 'Chat', within: 'vv-status-bar .item', drawnWithin: 'footer', least: 1 },
  { go: async ({ browser }) => {
    await closeWork(browser);
    await openSpellingSettings(browser);
    // The switch of the section stands at the start of its row.
    assert.equal(await browser.execute(measureSwitch), 0);
  }, board: 'AjustesSecciones', cell: 'Ortografía', within: 'vv-spelling-settings', drawnWithout: '.vv-eyebrow', least: 5,
    // As in settings-and-usage-limit: the window of Ajustes sets its small text a size larger than these cells, and its
    // heading as large as Ajustes.dc.html draws it; the dark twin does not give Kimen's own face to the Kimen pieces.
    ignoring: ['size', 'family', 'surface'] },
]);
