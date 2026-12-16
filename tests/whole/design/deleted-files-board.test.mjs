// gdd:deleted-in-the-app — The foot of the tree's «Borrados» row matches EstadosBorrados.dc.html and its dark twin: the quiet head with
// its chevron, a row of a deleted file with its kind and day under the name, and «Recuperar» beside it.
//
// Each test renders the artboard in WebKit at 1440×900, opens the work in the app in the same appearance with a part that was
// deleted in an earlier version, opens the row, and compares what the drawing decides in both: type, colors and spacing.
import assert from 'node:assert/strict';
import { cpSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { artboardRenderer } from '../support/artboard.mjs';
import { openPart2 } from '../support/design-page.mjs';
import { FIXTURES } from '../support/paths.mjs';
import { NORA, ROOTS } from '../support/roots.mjs';
import { git } from '../support/space.mjs';
import { eventually, page } from '../support/ui.mjs';

const DELETED = NORA;

/** What the drawing decides of the row, read inside the app's page or the artboard's. */
const MEASURE = `(function (head, row) {
  const look = (el) => {
    const css = getComputedStyle(el);
    return { color: css.color, size: css.fontSize, weight: css.fontWeight, family: css.fontFamily.split(',')[0], pl: css.paddingLeft, pr: css.paddingRight, h: Math.round(el.getBoundingClientRect().height * 10) / 10 };
  };
  return {
    head: look(head),
    chevron: head.querySelector('ki-icon').getBoundingClientRect().width,
    row: look(row),
    label: look(row.querySelector('.deleted-label')),
    sub: look(row.querySelector('.vv-row-sub')),
    restore: look(row.querySelector('.deleted-restore')),
  };
})`;

for (const [appearance, board] of [['Light', 'EstadosBorrados'], ['Dark', 'OscuroEstadosBorrados']]) {
  test(`deleted-files-1 · in the ${appearance.toLowerCase()} appearance the «Borrados» row matches ${board}.dc.html`, async () => {
    const renderer = await artboardRenderer();
    let drawn;
    try {
      const { page: artboard } = await renderer.render(board, { width: 1440, height: 1100 });
      drawn = await artboard.evaluate(`(function () {
        const open = document.querySelectorAll('.deleted')[1];
        return (${MEASURE})(open.querySelector('.deleted-head'), open.querySelector('.deleted-row'));
      })()`);
    } finally {
      await renderer.close();
    }
    const opened = await openPart2(appearance, {
      prepare: (space) => {
        const commit = (message) => git(space, '-c', 'user.name=A', '-c', 'user.email=a@example.invalid', 'commit', '-q', '-m', message);
        cpSync(path.join(FIXTURES, 'roots'), path.join(space, ROOTS), { recursive: true });
        git(space, 'add', '-A');
        commit('Added the roots');
        git(space, 'rm', '-q', DELETED);
        commit('Deleted a root');
      },
    });
    try {
      await eventually(() => page(opened.browser, 'shownWords', null), (words) => words.includes('Borrados'), { message: 'the row at the foot of the tree' });
      await page(opened.browser, 'click', 'Borrados', 'navigator');
      const made = await eventually(
        () => opened.browser.execute(`const head = document.querySelector('.deleted-head'); const row = document.querySelector('.deleted-row'); return head && row ? (${MEASURE})(head, row) : null;`),
        Boolean,
        { message: 'the row of the deleted file' },
      );
      assert.deepEqual(made, drawn, `the row: ${JSON.stringify({ made, drawn })}`);
    } finally {
      await opened.close();
    }
  });
}
