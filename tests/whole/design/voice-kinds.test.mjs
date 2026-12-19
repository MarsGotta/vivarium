// gdd:voice-2 — With more than one kind of writing «Tu voz» names each kind above its columns, as VozVarias (and its dark twin)
// draw it: a heading in the prose face, 16 above its columns and 24 below the kind before.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { artboardRenderer } from '../support/artboard.mjs';
import { settled, sizeViewport } from '../support/design-page.mjs';
import { git, makeSpace, removeSpace } from '../support/space.mjs';
import { PART_2 } from '../support/paths.mjs';
import { eventually } from '../support/ui.mjs';
import { launchVoice, openVoice, writeVoice } from '../support/voice.mjs';

// The heading of each kind, read the same way on the drawing and on the app.
function kinds(selector) {
  const root = selector ? document.querySelector(selector) : document.body;
  const norm = (text) => text.replace(/\s+/g, ' ').trim();
  const headings = [...root.querySelectorAll('h2')].filter((heading) => parseFloat(getComputedStyle(heading).fontSize) === 20);
  const style = (element) => {
    const css = getComputedStyle(element);
    return [css.fontFamily.split(',')[0].replace(/["']/g, ''), css.fontSize, css.lineHeight, css.fontWeight, css.color, css.marginTop, css.marginBottom].join('|');
  };
  return headings.map((heading, i) => {
    const block = heading.parentElement;
    const columns = heading.nextElementSibling;
    const next = headings[i + 1];
    return {
      text: norm(heading.textContent),
      style: style(heading),
      height: Math.round(heading.getBoundingClientRect().height),
      toColumns: Math.round(columns.getBoundingClientRect().top - heading.getBoundingClientRect().bottom),
      toNext: next ? Math.round(next.getBoundingClientRect().top - block.getBoundingClientRect().bottom) : null,
      columns: [...columns.querySelectorAll('h2')].map((column) => norm(column.textContent)),
    };
  });
}

for (const [appearance, drawing] of [['light', 'VozVarias'], ['dark', 'OscuroVozVarias']]) {
  test(`voice-2 · with several kinds of writing each kind has its heading, as ${drawing} draws it in ${appearance}`, async () => {
    const space = makeSpace({ additions: [['mark-published/part-2.md', PART_2], ['space-additions/orillas', 'orillas']], gitRepo: false });
    writeVoice(space);
    git(space, 'init', '-q', '-b', 'main');
    git(space, 'config', 'user.name', 'Lía Montero');
    git(space, 'config', 'user.email', 'lia@example.invalid');
    git(space, 'add', '-A');
    git(space, 'commit', '-q', '-m', 'Prepared space');
    const renderer = await artboardRenderer();
    let app;
    try {
      const board = (await renderer.render(drawing)).page;
      const drawn = await board.evaluate(kinds, null);
      app = await launchVoice(space, { appearance });
      const { browser } = app;
      await sizeViewport(browser, 1440, 900);
      await openVoice(browser);
      await eventually(() => browser.execute(() => document.querySelectorAll('vv-voice .kind-name').length), (count) => count === 2, { message: 'two kinds of writing' });
      await eventually(() => browser.execute(() => document.fonts.check('500 20px Literata')), Boolean, { message: 'Literata reaching the voice screen' });
      const shown = await settled(browser, () => browser.execute(`return (${kinds.toString()})('vv-voice')`));
      assert.deepEqual(drawn.map((kind) => kind.text), ['Ficción por entregas', 'Poesía'], 'the drawing names the two kinds');
      assert.deepEqual(shown.map((kind) => kind.text), drawn.map((kind) => kind.text));
      assert.deepEqual(shown.map(({ text, ...look }) => look), drawn.map(({ text, ...look }) => look), `the headings of the kinds in ${appearance}`);
    } finally {
      await app?.close();
      await renderer.close();
      removeSpace(space);
    }
  });
}
