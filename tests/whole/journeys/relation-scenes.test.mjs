// gdd:relations-7 relations-8 relations-9 relations-10 relations-11 relations-12
import assert from 'node:assert/strict';
import { readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { launchApp } from '../support/app.mjs';
import { openPart } from '../support/appearance.mjs';
import { CHAPTER_5, PART_2 } from '../support/paths.mjs';
import { makeSpace, removeSpace } from '../support/space.mjs';
import { ROOTS, openRoot } from '../support/roots.mjs';
import { THEO, inRootActions } from '../support/root-actions.mjs';
import { eventually, page, openView } from '../support/ui.mjs';

const PART_1 = PART_2.replace('part-2', 'part-1');
const PART_1_BODY = [
  '---', 'type: Branch', 'x-vivarium-level: part', 'status: stable', 'x-vivarium-order: 1', '---', '',
  'Iris Calloway dejó el farol junto a la verja y Nora la esperaba en la cocina.', '',
].join('\n');

const PART_2_BODY = [
  '---', 'type: Branch', 'x-vivarium-level: part', 'status: draft', 'x-vivarium-order: 2', '---', '',
  'Iris caminaba sola por el muelle.', '', '* * *', '', 'Más tarde, Nora volvió con la radio y Iris Calloway la miró.', '',
].join('\n');

const THEO_NORA = [
  '---', 'type: Relationship', 'title: Theo y Nora', 'x-vivarium-between:', '  - ../characters/theo.md', '  - ../characters/nora-vance.md',
  'x-vivarium-label: vecinos', 'x-vivarium-alias: []', '---', '', 'Se conocen del puerto.', '',
].join('\n');

const prepare = (space) => {
  writeFileSync(path.join(space, PART_1), PART_1_BODY);
  writeFileSync(path.join(space, PART_2), PART_2_BODY);
  writeFileSync(path.join(space, ROOTS, 'relationships/theo-y-nora.md'), THEO_NORA);
};

const together = (browser) => browser.execute(() => {
  const section = document.querySelector('vv-root-together');
  // The page leads with a strip and the latest scenes; the whole list, with each scene's menu, opens from «Ver las N escenas».
  const more = section?.querySelector('.all-link');
  if (more && more.getAttribute('aria-expanded') !== 'true') more.click();
  return section && {
    text: section.textContent.replace(/\s+/g, ' ').trim(),
    // presence-1: the page also holds the AI check's button, which is not a scene or a member.
    scenes: [...section.querySelectorAll('.together-scene ki-button, .together-members ki-button')].map((button) => button.textContent.trim()),
    before: Boolean(section.compareDocumentPosition(document.querySelector('vv-root-mentions')) & Node.DOCUMENT_POSITION_FOLLOWING),
  };
});

test('relations-7 and relations-8 · a relation lists the scenes where both are named, and a scene number opens the part there', () => inRootActions(async ({ browser }) => {
  await openRoot(browser, 'Nora e Iris');
  const found = await eventually(() => together(browser), (section) => section?.scenes.length > 0, { message: 'the scenes of the relation' });
  assert.match(found.text, /Juntas a lo largo de la historia/);
  assert.match(found.text, /2 escenas en 1 capítulo/);
  assert.deepEqual(found.scenes, ['Esc. 1', 'Esc. 2'], 'part 1 is one scene; part 2 is together in its second scene only');
  assert.ok(found.before, 'above «Menciones»');
  assert.match(found.text, /Iris Calloway: nombre · Nora Vance: nombre/, 'why each of them counts, quietly');
  assert.match(await page(browser, 'shownText', 'editor'), /Menciones/);
  await browser.execute(() => [...document.querySelectorAll('vv-root-together .together-scene ki-button')].at(-1).click());
  await eventually(() => page(browser, 'editor'), (value) => value.title !== 'Nora e Iris', { message: 'the part to open at the scene' });
  assert.match(await page(browser, 'shownText', 'editor'), /Más tarde,.*volvió con la radio/);
}, { prepare }));

test('relations-9 · a pair that never coincides says so, how the check works and offers the two roots', () => inRootActions(async ({ browser }) => {
  await openRoot(browser, 'Theo y Nora');
  const found = await eventually(() => together(browser), (section) => Boolean(section?.text.includes('Aún no coinciden')), { message: 'the empty state' });
  assert.match(found.text, /el nombre o un alias de Nora Vance y de Theo aparezcan en la misma escena/);
  assert.match(found.text, /añádele ese alias/);
  assert.deepEqual(found.scenes, ['Abrir Nora Vance', 'Abrir Theo']);
  assert.ok(THEO);
}, { prepare }));

test('relations-10 · the metrics list no relation and count the pair where the two are together in scenes, though its name is never written', () => inRootActions(async ({ browser }) => {
  await openView(browser, 'Métricas');
  const rows = await eventually(() => browser.execute(() => {
    const table = document.querySelector('main [role=table][aria-label="Menciones por raíz"]');
    return table && [...table.querySelectorAll('[role=row]')].map((row) => row.innerText.trim());
  }), (found) => found?.length > 1, { message: 'the table of roots' });
  assert.ok(rows.every((row) => !row.includes('Nora e Iris')), `no relation among the roots: ${rows.join(' / ')}`);
  const options = await browser.execute(() => [...document.querySelectorAll('main ki-select ki-option')].map((option) => option.textContent.trim()));
  assert.ok(!options.some((option) => /Relaci/i.test(option)), `no relations in the filter: ${options.join(', ')}`);
  const card = await browser.execute(() => document.querySelector('main vv-metric-cards .card.pairs')?.innerText.replace(/\s+/g, ' ').trim());
  assert.match(card, /(Iris Calloway y Nora Vance|Nora Vance e Iris Calloway) · en 2 escenas/, 'two scenes together, the count the relation page gives');
}, { prepare }));

const CHAPTER = `${CHAPTER_5}/branch.md`;
const NORA_POV = 'x-vivarium-point-of-view: "/roots/characters/nora-vance.md"';
const withPointOfView = (space) => {
  const source = readFileSync(path.join(space, CHAPTER), 'utf8');
  writeFileSync(path.join(space, CHAPTER), source.replace('\n---\n', `\n${NORA_POV}\n---\n`));
  writeFileSync(path.join(space, PART_1), PART_1_BODY.replace(' y Nora la esperaba en la cocina', ' dejó la verja abierta'));
};

test('relations-11 · who narrates a chapter is present in every scene of its parts, and the page says «narra»', () => inRootActions(async ({ browser }) => {
  await openRoot(browser, 'Nora e Iris');
  const found = await eventually(() => together(browser), (section) => section?.scenes.length > 0, { message: 'the scenes of the relation' });
  assert.match(found.text, /Iris Calloway: nombre · Nora Vance: narra/, 'part 1 names only Iris; Nora narrates it');
  assert.deepEqual(found.scenes, ['Esc. 1', 'Esc. 2'], 'part 1 by the narrator; part 2 only where Iris is named');
  // Polish 5 (roots-scene-names): «Últimas escenas juntas» names a scene by its first words and says who narrates, as PropRelacion draws it.
  const latest = await browser.execute(() => [...document.querySelectorAll('vv-together-latest .pr-scene')].map((row) => row.textContent.replace(/\s+/g, ' ').trim()));
  assert.ok(latest.some((row) => /Iris Calloway dejó el farol junto a la verja.*… · narra Nora/.test(row)), `the scene by its first words: ${latest.join(' | ')}`);
  assert.ok(latest.some((row) => /Más tarde, Nora volvió con la radio y Iris Calloway la miró · narra Nora/.test(row)), `the second scene too: ${latest.join(' | ')}`);
}, { prepare: (space) => { prepare(space); withPointOfView(space); } }));

test('relations-12 · the header says who narrates a part, takes its chapter\'s, and the author sets one of its own', async (t) => {
  const space = makeSpace({ additions: [['roots', ROOTS]] });
  t.after(() => removeSpace(space));
  withPointOfView(space);
  const app = await launchApp(space);
  t.after(() => app.close());
  const { browser } = app;
  await openPart(browser);
  const control = () => browser.execute(() => document.querySelector('vv-point-of-view button')?.textContent.trim());
  assert.equal(await eventually(control, (text) => text?.startsWith('Narra'), { message: 'the chapter point of view' }), 'Narra Nora Vance');
  await browser.execute(() => document.querySelector('vv-point-of-view button').click());
  await eventually(() => page(browser, 'find', 'Quién narra', null), (hits) => hits.length > 0, { message: 'the popover' });
  await browser.execute(() => {
    const select = document.querySelector('vv-point-of-view ki-select');
    select.value = 'roots/characters/iris-calloway.md';
    select.dispatchEvent(new Event('change', { bubbles: true }));
  });
  await page(browser, 'click', 'Guardar', null);
  await eventually(control, (text) => text === 'Narra Iris Calloway', { message: 'the part\'s own point of view' });
  await eventually(() => readFileSync(path.join(space, PART_2), 'utf8'), (text) => text.includes('x-vivarium-point-of-view: "/roots/characters/iris-calloway.md"'), { message: 'the field in the part' });
  assert.match(readFileSync(path.join(space, CHAPTER), 'utf8'), /nora-vance\.md/, 'the chapter keeps its own');
});

test('relations-7 · a character\'s page lists its relations in the rail with their label and the scenes they share, counted as the relation\'s own page counts them', () => inRootActions(async ({ browser }) => {
  await openRoot(browser, 'Nora Vance');
  const rail = await eventually(() => browser.execute(() => document.querySelector('vv-root-connections')?.innerText.replace(/\s+/g, ' ') ?? ''), (text) => /Relaciones/i.test(text) && /\d+ escenas?/.test(text), { message: 'the relations of the character with their scenes' });
  assert.match(rail, /Iris Calloway/);
  assert.match(rail, /2 escenas/, 'the same two scenes the relation\'s page lists');
}, { prepare }));
