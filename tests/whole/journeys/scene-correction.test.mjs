// gdd:map-edit-6
import assert from 'node:assert/strict';
import { readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { PART_2 } from '../support/paths.mjs';
import { ROOTS, openRoot, showAllScenes } from '../support/roots.mjs';
import { inRootActions } from '../support/root-actions.mjs';
import { eventually } from '../support/ui.mjs';

const IRIS = 'roots/characters/iris-calloway.md';
const PART_2_BODY = [
  '---', 'type: Branch', 'x-vivarium-level: part', 'status: draft', 'x-vivarium-order: 2', '---', '',
  'Iris caminaba sola por el muelle.', '', '* * *', '', 'Más tarde, Nora volvió con la radio y Iris Calloway la miró.', '',
].join('\n');
const PART_1_BODY = [
  '---', 'type: Branch', 'x-vivarium-level: part', 'status: draft', 'x-vivarium-order: 1', '---', '',
  'Iris Calloway dejó el farol junto a la verja y Nora la esperaba en la cocina.', '',
].join('\n');
const prepare = (space) => {
  writeFileSync(path.join(space, PART_2.replace('part-2', 'part-1')), PART_1_BODY);
  writeFileSync(path.join(space, PART_2), PART_2_BODY);
  writeFileSync(path.join(space, ROOTS, 'relationships/theo-y-nora.md'), '---\ntype: Relationship\ntitle: Theo y Nora\nx-vivarium-between:\n  - ../characters/theo.md\n  - ../characters/nora-vance.md\nx-vivarium-label: vecinos\nx-vivarium-alias: []\n---\n\nSe conocen del puerto.\n');
};

const together = (browser) => browser.execute(() => {
  const section = document.querySelector('vv-root-together');
  const more = section?.querySelector('.all-link');
  if (more && more.getAttribute('aria-expanded') !== 'true') more.click();
  return section && {
    text: section.textContent.replace(/\s+/g, ' ').trim(),
    scenes: [...section.querySelectorAll('.together-scene ki-button')].map((button) => button.textContent.trim()),
    // The scenes of the latest rows lead to the same detail.
    latest: [...section.querySelectorAll('vv-together-latest .pr-scene')].length,
  };
});

/** Opens the detail of the last scene of the full list (polish 5: the correction lives in the scene's own detail) and presses the button with these words. */
async function choose(browser, words) {
  await showAllScenes(browser);
  await browser.execute(() => {
    const toggle = [...document.querySelectorAll('vv-together-list .scene-detail-toggle')].at(-1);
    if (toggle.getAttribute('aria-expanded') !== 'true') toggle.click();
  });
  await eventually(() => browser.execute((words) => {
    const button = [...document.querySelectorAll('vv-together-list vv-scene-detail ki-button')].find((found) => found.getAttribute('aria-label') === words);
    button?.click();
    return Boolean(button);
  }, words), Boolean, { message: `the button «${words}» of the scene's detail` });
}

test('map-edit-6 · correcting one scene for one character is written in its marker, the counts follow and it can be taken back', () => inRootActions(async ({ browser, space }) => {
  await openRoot(browser, 'Nora e Iris');
  const both = await eventually(() => together(browser), (section) => section?.scenes.length === 2, { message: 'the two scenes' });
  assert.match(both.text, /2 escenas en 1 capítulo/);
  assert.equal(both.latest, 2, 'the latest scenes list both');
  // The detail opens from a row of the latest scenes too, and says what names the scene, where it is and who is in it.
  await browser.execute(() => document.querySelector('vv-together-latest .scene-detail-toggle').click());
  const detail = await eventually(() => browser.execute(() => document.querySelector('vv-together-latest vv-scene-detail')?.textContent.replace(/\s+/g, ' ').trim() ?? ''), Boolean, { message: 'the detail of the first latest row' });
  assert.match(detail, /Nora Vance/);
  assert.match(detail, /Iris Calloway/);
  assert.match(detail, /No está/);
  assert.match(detail, /se nombra/);
  assert.equal(await browser.execute(() => [...document.querySelectorAll('vv-together-latest vv-scene-detail ki-button')].some((button) => button.getAttribute('aria-label') === 'Iris Calloway: no está en esta escena')), true, 'the button says whom it is about to assistive technology');
  assert.match(detail, /Abrir la escena/);
  await choose(browser, 'Iris Calloway: no está en esta escena');
  const one = await eventually(() => together(browser), (section) => section?.text.includes('1 escena en 1 capítulo'), { message: 'the count to follow' });
  assert.match(one.text, /no cuenta: Iris Calloway no está/);
  assert.match(one.text, /Iris Calloway: no está \(tú\)/);
  assert.equal(one.scenes.length, 2, 'the scene stays on the list so that she can take it back');
  const marked = readFileSync(path.join(space, PART_2), 'utf8');
  assert.match(marked, /<!-- scene: [a-z0-9]+\npresent-not: Iris Calloway\n-->/);
  assert.ok(marked.includes('Más tarde, Nora volvió con la radio y Iris Calloway la miró.'), 'the prose is untouched');
  await choose(browser, 'Iris Calloway: sí está en la escena');
  await eventually(() => together(browser), (section) => section?.text.includes('2 escenas en 1 capítulo') && !section.text.includes('no cuenta'), { message: 'the scene to count again' });
  const confirmed = readFileSync(path.join(space, PART_2), 'utf8');
  assert.match(confirmed, /present-yes: Iris Calloway/);
  assert.ok(!confirmed.includes('present-not'));
  assert.ok(IRIS);
}, { prepare }));
