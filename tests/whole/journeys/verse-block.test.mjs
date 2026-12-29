// The block of verse (P20; E158; board InsertarBloques «Verso»), in the built app: each line a verse, a blank line between
// stanzas, a verse too wide folding with an indent, and the breaks kept in the file and in what is copied.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { launchApp } from '../support/app.mjs';
import { openPart } from '../support/appearance.mjs';
import { hoverBlock } from '../support/blocks.mjs';
import { offered, typeKeys } from '../support/insert.mjs';
import { clipboard, saveClipboard } from '../support/pasteboard.mjs';
import { PART_2 } from '../support/paths.mjs';
import { makeSpace, removeSpace, text } from '../support/space.mjs';
import { eventually, page } from '../support/ui.mjs';

async function start(t) {
  const space = makeSpace();
  t.after(() => removeSpace(space));
  const app = await launchApp(space);
  t.after(() => app.close());
  await openPart(app.browser);
  await page(app.browser, 'caret', -1, 'end');
  await app.browser.keys('Enter');
  return { space, browser: app.browser };
}

const saved = (space, words) => eventually(() => text(space, PART_2), (now) => now.includes(words), { timeout: 12_000, message: `${words} in the file` });
const stanzas = (browser) => browser.execute(() => [...document.querySelectorAll('.vv-prose p.vv-stanza')].map((stanza) => stanza.textContent));

test('E158 · «/verso» and «+» write verses: a line each, a blank line between stanzas, a long one folding, and the breaks kept', async (t) => {
  const { space, browser } = await start(t);
  const restore = await saveClipboard();
  t.after(restore);
  const original = text(space, PART_2);
  await typeKeys(browser, '/verso');
  assert.deepEqual(await offered(browser), ['Verso']);
  await browser.keys('Enter');
  await typeKeys(browser, 'Nora cierra la lonja');
  await browser.keys('Enter');
  await typeKeys(browser, 'y guarda las llaves');
  await browser.keys('Enter');
  await browser.keys('Enter');
  await typeKeys(browser, 'Iris no pregunta nada');
  await browser.keys('Enter');
  await typeKeys(browser, 'ni Theo');
  assert.deepEqual(await stanzas(browser), ['Nora cierra la lonja\ny guarda las llaves', 'Iris no pregunta nada\nni Theo']);
  const file = await saved(space, 'ni Theo');
  assert.equal(file, `${original.trimEnd()}\n\nNora cierra la lonja\\\ny guarda las llaves\n\nIris no pregunta nada\\\nni Theo\n`);
  const fold = await browser.execute(() => getComputedStyle(document.querySelector('.vv-prose p.vv-stanza')).textIndent);
  assert.match(fold, /hanging/, 'what does not fit folds further in');
  assert.match(fold, /each-line/, 'and every verse starts at the left again');

  await page(browser, 'click', 'Más acciones del ciclo', 'titleBar');
  await eventually(() => page(browser, 'find', 'Copiar el texto para publicar', null), (hits) => hits.length > 0, { message: 'the entry that copies' });
  await page(browser, 'click', 'Copiar el texto para publicar', null);
  await eventually(() => clipboard(), (held) => held.plain?.includes('ni Theo'), { message: 'the text is copied' });
  const { plain, html } = clipboard();
  assert.ok(plain.includes('Nora cierra la lonja\ny guarda las llaves\n\nIris no pregunta nada\nni Theo'), plain);
  assert.ok(html.includes('Nora cierra la lonja<br>y guarda las llaves'), html);

  await hoverBlock(browser, 0);
  await page(browser, 'click', 'Insertar un bloque debajo', null);
  await typeKeys(browser, 'verso');
  assert.deepEqual(await offered(browser), ['Verso']);
});
