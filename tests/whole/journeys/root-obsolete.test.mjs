// gdd:obsolete-1 obsolete-2 obsolete-3 obsolete-4
import assert from 'node:assert/strict';
import { chmodSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { launchApp } from '../support/app.mjs';
import { marks, mentionSpace, openMentionBranch } from '../support/mentions.mjs';
import { openRoot } from '../support/roots.mjs';
import { IRIS, THEO, THEO_SOURCE, chooseFromRootMenu, inRootActions, pick } from '../support/root-actions.mjs';
import { git, removeSpace, text } from '../support/space.mjs';
import { eventually, openWork, page, openView } from '../support/ui.mjs';

const confirm = (browser) => page(browser, 'click', 'Marcar como obsoleta', 'dialog');
const asRelative = (id) => id.replace('tidewater/', '');

test('obsolete-1 · marking a root obsolete keeps its text, says so on the card and strikes the name through', () => inRootActions(async ({ browser, space }) => {
  await openRoot(browser, 'Theo');
  await chooseFromRootMenu(browser, 'Theo', 'Marcar como obsoleta…');
  await eventually(() => page(browser, 'find', 'Marcar «Theo» como obsoleta', 'dialog'), (hits) => hits.length > 0, { message: 'the dialog' });
  await confirm(browser);
  await eventually(() => page(browser, 'shownText', 'editor'), (shown) => shown.includes('Obsoleta') && shown.includes('Volver a activar'), { message: 'the badge and the way back' });
  assert.equal(text(space, THEO), THEO_SOURCE
    .replace('status: draft', 'status: deprecated')
    .replace('x-vivarium-alias: []', 'x-vivarium-alias: []\nx-vivarium-previous-status: draft'));
  assert.match(await page(browser, 'shownText', null), /«Theo» está marcada como obsoleta\./);
  const decoration = await browser.execute(() => getComputedStyle([...document.querySelectorAll('.root-row-name')].find((name) => name.textContent.trim() === 'Theo')).textDecorationLine);
  assert.equal(decoration, 'line-through');
}));

test('obsolete-3 · «Deshacer» and «Volver a activar» return the file to the bytes it had', () => inRootActions(async ({ browser, space }) => {
  await openRoot(browser, 'Theo');
  await chooseFromRootMenu(browser, 'Theo', 'Marcar como obsoleta…');
  await confirm(browser);
  await eventually(() => page(browser, 'find', 'Deshacer', null), (hits) => hits.length > 0, { message: 'the notice with its way back' });
  await page(browser, 'click', 'Deshacer', null);
  await eventually(() => text(space, THEO), (source) => source === THEO_SOURCE, { message: 'the file as it was' });
  // Marking a root closes its card, and the lateral follows the author back to the branches: the roots are one click away.
  await page(browser, 'click', 'Raíces', 'navigator');
  await chooseFromRootMenu(browser, 'Theo', 'Marcar como obsoleta…');
  await confirm(browser);
  await eventually(() => page(browser, 'find', 'Volver a activar', 'editor'), (hits) => hits.length > 0);
  await page(browser, 'click', 'Volver a activar', 'editor');
  await eventually(() => text(space, THEO), (source) => source === THEO_SOURCE, { message: 'the file as it was, from the card' });
  assert.equal(git(space, 'status', '--porcelain', '--', THEO.replace('tidewater/', '')).trim(), '');
}));

test('obsolete-notice-1 · a «Deshacer» that cannot bring the root back says so', () => inRootActions(async ({ browser, space }) => {
  await openRoot(browser, 'Theo');
  await chooseFromRootMenu(browser, 'Theo', 'Marcar como obsoleta…');
  await confirm(browser);
  await eventually(() => page(browser, 'find', 'Deshacer', null), (hits) => hits.length > 0, { message: 'the notice with its way back' });
  const folder = path.dirname(path.join(space, THEO));
  chmodSync(folder, 0o555);
  try {
    await page(browser, 'click', 'Deshacer', null);
    await eventually(() => browser.execute(() => document.querySelector('vv-notices ki-toast')?.textContent ?? ''), (said) => said.includes('No se ha podido deshacer.'), { message: 'that it could not' });
    assert.match(text(space, THEO), /^status: deprecated$/m);
  } finally {
    chmodSync(folder, 0o755);
  }
}));

test('obsolete-4 · a replacement is written as superseded_by and the old root opens as it', () => inRootActions(async ({ browser, space }) => {
  await chooseFromRootMenu(browser, 'Theo', 'Marcar como obsoleta…');
  await eventually(() => page(browser, 'find', 'Marcar como obsoleta', 'dialog'), (hits) => hits.length > 0);
  await pick(browser, 'La sustituye', asRelative(IRIS));
  await confirm(browser);
  await eventually(() => text(space, THEO), (source) => source.includes('superseded_by: "/roots/characters/iris-calloway.md"'), { message: 'the replacement recorded' });
  assert.match(text(space, THEO), /^x-vivarium-previous-status: draft$/m);
}));

test('obsolete-2 · an obsolete root leaves the map and is no longer a mention', async () => {
  const space = mentionSpace();
  let app;
  try {
    app = await launchApp(space);
    const { browser } = app;
    await openWork(browser);
    await openMentionBranch(browser);
    await eventually(() => marks(browser), (items) => items.some((item) => item.startsWith('Nora')), { message: 'Nora underlined while she is live' });
    await page(browser, 'click', 'Raíces', 'navigator');
    await openRoot(browser, 'Nora Vance');
    await chooseFromRootMenu(browser, 'Nora Vance', 'Marcar como obsoleta…');
    await confirm(browser);
    await eventually(() => page(browser, 'shownText', 'editor'), (shown) => shown.includes('Obsoleta'));
    await openMentionBranch(browser);
    await eventually(() => marks(browser), (items) => items.length > 0 && !items.some((item) => item.startsWith('Nora')), { message: 'Nora no longer underlined' });
    await openView(browser, 'Mapa');
    const names = await eventually(() => browser.execute(() => [...document.querySelectorAll('vv-map .vv-node button')].map((node) => node.textContent.trim())), (found) => found.length > 0);
    assert.ok(!names.includes('Nora Vance'));
  } finally {
    try {
      await app?.close();
    } finally {
      removeSpace(space);
    }
  }
});
