// Round 6 (backlog rows copy-check-log-notice and deleted-in-versions-panel): the two small lines match EstadosAvisosPequenos.dc.html and its
// dark twin. The artboard is rendered in WebKit at 1440×760, the app is opened in the same appearance in the state each line belongs to, and
// what the drawing decides of the line (type, colour, spacing and its button) is read from both.
import assert from 'node:assert/strict';
import { chmodSync, cpSync, mkdirSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { launchApp } from '../support/app.mjs';
import { artboardRenderer } from '../support/artboard.mjs';
import { openPart2 as openDesignPart2, sizeViewport } from '../support/design-page.mjs';
import { makeNormSpace, openPart2, pressReview, waitForLine } from '../support/norm.mjs';
import { FIXTURES } from '../support/paths.mjs';
import { NORA, ROOTS } from '../support/roots.mjs';
import { git, removeSpace } from '../support/space.mjs';
import { eventually, page } from '../support/ui.mjs';
import { chooseVersionsTab } from '../support/versions.mjs';

/** What the drawing decides of a line and of the button inside it, read in the app's page or the artboard's. */
const MEASURE = `(function (selector) {
  const line = document.querySelector(selector);
  if (!line) return null;
  const look = (el) => {
    const css = getComputedStyle(el);
    return { color: css.color, size: css.fontSize, weight: css.fontWeight, family: css.fontFamily.split(',')[0], lh: css.lineHeight, ml: css.marginLeft, mt: css.marginTop, mb: css.marginBottom, pl: css.paddingLeft, pt: css.paddingTop, h: Math.round(el.getBoundingClientRect().height * 10) / 10 };
  };
  const button = line.querySelector('ki-button');
  return { line: look(line), button: button ? { h: Math.round(button.getBoundingClientRect().height * 10) / 10, w: Math.round(button.getBoundingClientRect().width * 10) / 10 } : null };
})`;

async function drawn(board, selector) {
  const renderer = await artboardRenderer();
  try {
    const { page: artboard } = await renderer.render(board, { width: 1440, height: 760 });
    return await artboard.evaluate(`(${MEASURE})(${JSON.stringify(selector)})`);
  } finally {
    await renderer.close();
  }
}

// The line says «revisión» since «Comprobar» became «Revisar» (24 December 2026); the board still draws it by its old word.
const UNRECORDED = 'La revisión se ve aquí, pero no se ha podido anotar en el registro';

for (const [appearance, board] of [['Light', 'EstadosAvisosPequenos'], ['Dark', 'OscuroEstadosAvisosPequenos']]) {
  test(`in the ${appearance.toLowerCase()} appearance the check's «not noted» line matches ${board}.dc.html`, async () => {
    const expected = await drawn(board, '.unrecorded');
    assert.ok(expected, 'the artboard draws the line');
    const space = makeNormSpace();
    mkdirSync(path.join(space, 'tidewater/.vivarium'), { recursive: true });
    const log = path.join(space, 'tidewater/.vivarium/decisions.jsonl');
    writeFileSync(log, '{"kind":"review","date":"2026-12-08","decision":"accepted"}\n');
    chmodSync(log, 0o444);
    const app = await launchApp(space, { appearance: appearance.toLowerCase() });
    try {
      await sizeViewport(app.browser, 1440, 900);
      await openPart2(app.browser);
      await pressReview(app.browser);
      await waitForLine(app.browser, UNRECORDED);
      const made = await eventually(() => app.browser.execute(`return (${MEASURE})('.unrecorded')`), Boolean, { message: UNRECORDED });
      // Where the line stands belonged to the check panel the board draws; «Revisar» sets it under its own rows (Revisar),
      // so its type, its ink and its height are held and not its margins.
      const placed = ({ line: { ml, mt, mb, ...line }, button }) => ({ line, button });
      assert.deepEqual(placed(made), placed(expected), `the line: ${JSON.stringify({ made, expected })}`);
    } finally {
      await app.close();
      removeSpace(space);
    }
  });

  test(`in the ${appearance.toLowerCase()} appearance the line of Versiones about deleted files matches ${board}.dc.html`, async () => {
    const expected = await drawn(board, '.deleted-line');
    assert.ok(expected, 'the artboard draws the line');
    const opened = await openDesignPart2(appearance, {
      prepare: (space) => {
        const commit = (message) => git(space, '-c', 'user.name=A', '-c', 'user.email=a@example.invalid', 'commit', '-q', '-m', message);
        cpSync(path.join(FIXTURES, 'roots'), path.join(space, ROOTS), { recursive: true });
        git(space, 'add', '-A');
        commit('Added the roots');
        git(space, 'rm', '-q', NORA);
        commit('Deleted a root');
      },
    });
    try {
      await chooseVersionsTab(opened.browser);
      const made = await eventually(() => opened.browser.execute(`return (${MEASURE})('.deleted-line')`), Boolean, { message: 'the line in the versions panel' });
      assert.deepEqual(made, expected, `the line: ${JSON.stringify({ made, expected })}`);
      assert.deepEqual(await page(opened.browser, 'find', 'Ver Borrados', 'panel').then((hits) => hits.length > 0), true);
    } finally {
      await opened.close();
    }
  });
}
