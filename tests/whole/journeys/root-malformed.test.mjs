// gdd:malformed-1 malformed-2 malformed-3
import assert from 'node:assert/strict';
import { realpathSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { openerRequests } from '../support/opener.mjs';
import { MALFORMED, openRoot } from '../support/roots.mjs';
import { MOTHER, MOTHER_SOURCE, inRootActions } from '../support/root-actions.mjs';
import { snapshot, text } from '../support/space.mjs';
import { eventually, page } from '../support/ui.mjs';

test('malformed-1 · a root without a type takes the one the author picks and keeps every other byte', () => inRootActions(async ({ browser, space }) => {
  await openRoot(browser, 'La madre de Theo');
  const card = await page(browser, 'shownText', 'editor');
  assert.match(card, /No sabemos qué tipo de raíz es/);
  assert.match(card, /Falta el campo type/);
  await page(browser, 'click', 'Elegir el tipo', 'editor');
  await eventually(() => browser.execute(() => {
    const menu = document.querySelector('vv-root-malformed ki-menu');
    if (!menu?.open) return false;
    [...menu.querySelectorAll('ki-menu-item')].find((item) => item.value === 'Character').shadowRoot.querySelector('[part~=item]').click();
    return true;
  }), Boolean, { message: 'the menu of types' });
  await eventually(() => text(space, MOTHER), (source) => source.includes('type: "Character"'), { message: 'the type in the header' });
  assert.equal(text(space, MOTHER), MOTHER_SOURCE.replace('x-vivarium-alias: []\n', 'x-vivarium-alias: []\ntype: "Character"\n'));
  await eventually(() => page(browser, 'shownText', 'editor'), (shown) => shown.includes('Raíz · Personaje') && !shown.includes('No sabemos'), { message: 'the card of a Character' });
}));

test('malformed-2 · «Abrir el archivo» asks the Mac to open the file and writes nothing', () => inRootActions(async ({ browser, space, env }) => {
  await openRoot(browser, 'La madre de Theo');
  const before = snapshot(space);
  await page(browser, 'click', 'Abrir el archivo', 'editor');
  const requests = await eventually(() => openerRequests(env), (list) => list.length > 0, { message: 'the request to the Mac' });
  assert.deepEqual(requests, [{ kind: 'open', target: realpathSync(path.join(space, MOTHER)) }]);
  assert.deepEqual(snapshot(space), before);
}));

test('malformed-3 · a header that cannot be read only offers the editor', () => inRootActions(async ({ browser, space }) => {
  const before = text(space, MALFORMED);
  await openRoot(browser, 'unreadable');
  const card = await page(browser, 'shownText', 'editor');
  assert.match(card, /La cabecera del archivo no se puede leer/);
  assert.match(card, /Abrir el archivo/);
  assert.doesNotMatch(card, /Elegir el tipo/);
  assert.equal(text(space, MALFORMED), before);
}));
