// ⇧⌘F in Material, on the built app (29 December 2026): a word that is only in a transcript, or only in a document, is found
// under its group and opens the thing at its line. The search changes no file.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { WORK, inSearch, marked, row, searchFor, shown, strip, until } from '../support/search.mjs';
import { snapshot } from '../support/space.mjs';
import { eventually } from '../support/ui.mjs';

const thing = (kind, title, more, body) => `---\ntype: Material\ntitle: ${title}\nx-vivarium-kind: ${kind}\n${more}---\n\n# ${title}\n\n${body}\n`;
const filler = Array.from({ length: 60 }, (_, at) => `Nada que anotar en el turno ${at + 1}. ^l${String(at + 1).padStart(4, '0')}`).join('\n\n');
const FILES = {
  [`${WORK}/material/2026-12-01-1.md`]: thing('interview', 'Charla con Lena', '', `${filler}\n\n[12:05] **Lena**: El fanal quedó encendido toda la noche. ^l0061`),
  [`${WORK}/material/2026-12-02-1.md`]: thing('document', 'Guía del puerto', 'x-vivarium-pages: 2\n', '## Página 1 ^s001\n\nHorarios. ^l0001\n\n## Página 2 ^s002\n\nEl cabrestante se revisa en mayo. ^l0002'),
};

// A line is drawn when it comes on screen, so its words may arrive a moment after its place.
const inView = (browser, line) => browser.execute((line) => {
  const element = document.querySelector(`vv-canon #canon-${line}`);
  if (!element?.getClientRects().length) return null;
  const box = element.getBoundingClientRect();
  return { seen: box.top >= 0 && box.bottom <= window.innerHeight, text: element.innerText.replace(/\s+/g, ' ').trim() };
}, line);

async function opens(browser, words, title, line) {
  await searchFor(browser, words);
  const now = await until(browser, (page) => page.rows.length === 1 && page.rows[0].includes(title), `${title} alone`);
  const heading = await browser.execute(() => document.querySelector('vv-search-results section[data-area="material"] h2')?.innerText.replace(/\s+/g, ' ').trim());
  const chip = now.chips.at(-1);
  assert.match(heading, /^(Material|Canon) ?1$/);
  assert.match(chip, /^(Material|Canon) · 1$/);
  await row(browser, title, 'dblclick');
  const at = await eventually(() => inView(browser, line), (found) => found?.seen === true && found.text !== '', { message: `the line of ${title} on screen` });
  assert.match(at.text, new RegExp(words));
  await eventually(() => marked(browser), (found) => found.join() === words, { message: `«${words}» marked` });
  await eventually(() => strip(browser), (text) => text.includes(words), { message: 'the strip' });
}

test('a word that is only in a transcript, or only in a document, is found under Material and opens its line', async () => {
  await inSearch(async ({ browser, space }) => {
    const before = snapshot(space);
    await opens(browser, 'fanal', 'Charla con Lena', 'l0061');
    await opens(browser, 'cabrestante', 'Guía del puerto', 'l0002');
    const own = (files) => Object.fromEntries(Object.entries(files).filter(([name]) => !name.includes('.vivarium/')));
    assert.deepEqual(own(snapshot(space)), own(before));
    assert.equal(await shown(browser), null, 'the search is left behind');
  }, { files: FILES });
});
