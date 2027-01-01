// What goes out, block by block (P20; E115, E155; boards InsertarEstados and PublicarEstados), in the built app: «Solo para
// mí» and «Que salga» in the handle's menu, the line on the blocks that do something else, and what is copied.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { launchApp } from '../support/app.mjs';
import { openPart } from '../support/appearance.mjs';
import { chooseEntry, hoverBlock, menuLabels, openMenu } from '../support/blocks.mjs';
import { offered, typeKeys } from '../support/insert.mjs';
import { clipboard, saveClipboard } from '../support/pasteboard.mjs';
import { PART_2 } from '../support/paths.mjs';
import { git, makeSpace, removeSpace, text } from '../support/space.mjs';
import { eventually, page } from '../support/ui.mjs';
import { writeFileSync } from 'node:fs';
import path from 'node:path';

const ADDED = '\n| Día | Hora |\n| --- | --- |\n| Lunes | 11 |\n\n- [ ] Preguntar a Iris\n\n| Mes |\n| --- |\n| Mayo |\n';

async function start(t) {
  const space = makeSpace();
  t.after(() => removeSpace(space));
  writeFileSync(path.join(space, PART_2), `${text(space, PART_2)}${ADDED}`);
  git(space, 'add', '-A');
  git(space, 'commit', '-qm', 'Bloques');
  const app = await launchApp(space);
  t.after(() => app.close());
  await openPart(app.browser);
  return { space, browser: app.browser };
}

const saved = (space, words) => eventually(() => text(space, PART_2), (now) => now.includes(words), { timeout: 12_000, message: `${words} in the file` });

/** The index in the editor of the block that starts with `words`, and the line its card says, or null. */
const block = (browser, words) => browser.execute((words) => {
  const all = [...document.querySelector('.vv-prose').children];
  const at = all.findIndex((el) => el.textContent.trim().startsWith(words));
  return [at, all[at]?.dataset.work ?? null];
}, words);

async function menuOf(browser, words) {
  const [at] = await block(browser, words);
  // On the line above a marked block the handle is that block's. A table's header row has none of its own: its last row.
  const dy = await browser.execute((at) => {
    const el = document.querySelector('.vv-prose').children[at];
    el.scrollIntoView({ block: 'center' });
    return el.querySelector('table') ? el.getBoundingClientRect().height - 8 : 6;
  }, at);
  await hoverBlock(browser, at, Math.round(dy));
  await openMenu(browser);
}

async function copied(browser, words) {
  await page(browser, 'click', 'Más acciones del ciclo', 'titleBar');
  await eventually(() => page(browser, 'find', 'Copiar el texto para publicar', null), (hits) => hits.length > 0, { message: 'the entry that copies' });
  await page(browser, 'click', 'Copiar el texto para publicar', null);
  await eventually(() => clipboard(), (held) => held.plain?.includes(words), { message: 'the text is copied' });
  return clipboard();
}

test('E115 · E155 · «Que salga» sends out that table and no other, «Solo para mí» keeps a paragraph, and the card says which blocks differ', async (t) => {
  const { space, browser } = await start(t);
  const restore = await saveClipboard();
  t.after(restore);
  const original = text(space, PART_2);
  assert.equal((await block(browser, 'Día'))[1], 'No sale al publicar');
  assert.equal((await block(browser, 'Durante'))[1], null, 'a paragraph that goes out says nothing');

  await menuOf(browser, 'Día');
  const labels = await menuLabels(browser);
  assert.ok(labels.includes('Que salga'), JSON.stringify([labels, await block(browser, 'Día')]));
  await chooseEntry(browser, 'Que salga');
  assert.equal((await block(browser, 'Día'))[1], 'Sale al publicar');
  assert.equal((await block(browser, 'Mes'))[1], 'No sale al publicar');
  await saved(space, '<!-- vivarium: goes-out -->\n| Día | Hora |');

  await menuOf(browser, 'Durante');
  await chooseEntry(browser, 'Solo para mí');
  assert.equal((await block(browser, 'Durante'))[1], 'Solo para mí · no sale al publicar');
  const file = await saved(space, '<!-- vivarium: only-me -->\nDurante');
  assert.equal(file.replaceAll(/<!-- vivarium: [a-z-]+ -->\n/g, ''), original, 'nothing else of the file changes');

  const { plain, html } = await copied(browser, 'Lunes');
  assert.ok(plain.includes('Lunes\t11') && html.includes('<td>Lunes</td>'), plain);
  for (const kept of ['Durante', 'Preguntar', 'Mayo', 'vivarium:']) assert.ok(!plain.includes(kept) && !html.includes(kept), kept);

  await menuOf(browser, 'Durante');
  await chooseEntry(browser, 'Que salga');
  assert.equal((await block(browser, 'Durante'))[1], null);
  await eventually(() => text(space, PART_2), (now) => !now.includes('only-me'), { timeout: 12_000, message: 'the mark leaves the file' });
});

test('E115 · E158 · a stanza cut in two is «Solo para mí» in both halves: neither goes out', async (t) => {
  const { space, browser } = await start(t);
  const restore = await saveClipboard();
  t.after(restore);
  await page(browser, 'caret', (await block(browser, 'Durante'))[0], 'end');
  await browser.keys('Enter');
  await typeKeys(browser, '/verso');
  await offered(browser);
  await browser.keys('Enter');
  await typeKeys(browser, 'La lonja cerrada');
  await browser.keys('Enter');
  await typeKeys(browser, 'y las llaves dentro');
  await menuOf(browser, 'La lonja');
  await chooseEntry(browser, 'Solo para mí');
  await saved(space, '<!-- vivarium: only-me -->\nLa lonja');

  // At the end of the stanza, an empty line ends it and the next one begins; and the new one is cut in two with ⇧Intro.
  await page(browser, 'caret', (await block(browser, 'La lonja'))[0], 'end');
  await browser.keys('Enter');
  await browser.keys('Enter');
  await typeKeys(browser, 'La marea de anoche');
  await browser.keys(['Shift', 'Enter']);
  await typeKeys(browser, 'dejó algas en el muelle');
  await saved(space, 'dejó algas');

  const { plain } = await copied(browser, 'Durante');
  for (const kept of ['lonja', 'llaves', 'marea', 'algas']) assert.ok(!plain.includes(kept), `«${kept}» stays with her: ${plain}`);
});
