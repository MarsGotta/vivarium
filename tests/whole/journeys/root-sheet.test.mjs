// gdd:sheet-1 — A root whose text opens with a data table shows those values in its fields, without rewriting the text, and the
// fields still empty are gathered under «Añadir un campo».
import assert from 'node:assert/strict';
import { readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { launchApp } from '../support/app.mjs';
import { ROOTS, openRoot } from '../support/roots.mjs';
import { makeSpace, removeSpace } from '../support/space.mjs';
import { eventually, openWork, page } from '../support/ui.mjs';

const LENA = `${ROOTS}/characters/lena.md`;
const SOURCE = '---\ntype: Character\ntitle: Lena\nx-vivarium-role: Quien busca\n---\n\n| Campo | Dato |\n| --- | --- |\n| Edad | 18 años, último curso |\n| Rol | Otra cosa |\n| Qué quiere | Que Nora se quede |\n\nEmpieza la temporada.\n';

test('sheet-1 · the values of the table at the top of a root fill its fields, read-only, and the text keeps its table', async () => {
  const space = makeSpace({ additions: [['roots', ROOTS]] });
  writeFileSync(path.join(space, LENA), SOURCE);
  let app;
  try {
    app = await launchApp(space);
    const { browser } = app;
    await openWork(browser);
    await page(browser, 'click', 'Raíces', 'navigator');
    await openRoot(browser, 'Lena');
    const card = await eventually(() => page(browser, 'shownText', 'editor'), (text) => text.includes('Quien busca') && text.includes('Edad'), { message: 'the filled properties' });
    assert.ok(card.includes('18 años, último curso'));
    assert.ok(card.includes('Que Nora se quede'));
    // The header's own value wins and is a property she can open; the table's value shows as text, with no detail to write in.
    const names = () => browser.execute(() => [...document.querySelectorAll('vv-property-list button.name')].map((one) => one.textContent.trim()));
    assert.ok((await names()).includes('Papel') && card.includes('Quien busca'));
    assert.ok(!(await names()).includes('Edad'), 'read from the table: nothing to open');
    // What is still empty waits under «Añadir una propiedad» (E134, E135).
    assert.ok(card.includes('Añadir una propiedad'));
    assert.ok(!(await names()).includes('Aspecto'));
    assert.equal(readFileSync(path.join(space, LENA), 'utf8'), SOURCE, 'opening writes nothing');
    // The column of connections is beside the text.
    const rail = await browser.execute(() => document.querySelector('vv-root-connections')?.innerText ?? '');
    assert.match(rail, /Conexiones/);
    assert.doesNotMatch(rail, /Fuente/, 'E133: the right column names no file');
  } finally {
    try {
      await app?.close();
    } finally {
      removeSpace(space);
    }
  }
});
