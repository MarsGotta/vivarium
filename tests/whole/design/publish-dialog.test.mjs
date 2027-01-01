// gdd:publish-12 — The publish dialog looks as Publicar.dc.html (and its Oscuro twin) draws it over the editor, with this part's own
// reading time and open comments, and close-24's line about the cycle close. One line is not the board's: the author decided on 25
// December that no publishing platform is named, so «Hazlo en Wattpad» is «Hazlo donde sueles publicar» (owner-decisions.md).
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { launchApp } from '../support/app.mjs';
import { commentsOf, makePublishSpace, openDialogFromTitleBar, openPart2, publishEnv } from '../support/publish.mjs';
import { boards } from '../support/same-words.mjs';
import { removeSpace } from '../support/space.mjs';

const inPart = async (appearance, work) => {
  const space = makePublishSpace({ comments: commentsOf(2) });
  const app = await launchApp(space, { appearance, env: publishEnv() });
  try {
    await openPart2(app.browser);
    await work({ app, browser: app.browser, space });
  } finally {
    await app.close();
    removeSpace(space);
  }
};

boards('publish-12 · E106 · the publish dialog', inPart, [
  {
    go: ({ browser }) => openDialogFromTitleBar(browser), board: 'Publicar', within: 'ki-dialog', drawnWithin: '[role="dialog"]', least: 6,
    must: ['¿Marcar la parte (II) como publicada?', 'Unos 2 minutos de lectura', 'Cancelar', 'Marcar como publicada',
      'Vivarium no publica por ti. Hazlo donde sueles publicar y vuelve aquí para marcarla.'],
  },
]);

test('publish-12 · the publish dialog is as wide as the board draws it: 540 of content inside 24 of padding', () =>
  inPart('light', async ({ browser }) => {
    await openDialogFromTitleBar(browser);
    const width = await browser.execute(() => {
      const dialog = document.querySelector('vv-publish-dialog ki-dialog');
      return Math.round(dialog.querySelector('.content').getBoundingClientRect().width);
    });
    assert.equal(width, 540);
  }));

test('publish-12 · Publicar parts every row of the dialog by 16', () =>
  inPart('light', async ({ browser }) => {
    await openDialogFromTitleBar(browser);
    const spaces = await browser.execute(() => {
      const rows = [...document.querySelector('vv-publish-dialog ki-dialog .content').children].filter((row) => row.getBoundingClientRect().height > 0);
      // The box of the files holds its row inside: what stands under the row is measured from the row itself.
      return rows.slice(1).map((row, at) => Math.round(row.getBoundingClientRect().top - (rows[at].querySelector('vv-outputs-save .row') ?? rows[at]).getBoundingClientRect().bottom));
    });
    assert.ok(spaces.length >= 4, `the rows of the dialog: ${spaces}`);
    assert.deepEqual(spaces, spaces.map(() => 16));
  }));
