// gdd:notebook-1 notebook-2 notebook-3 notebook-4 notebook-5 notebook-date-1 (the pages of Decisiones and Revisiones, the filter by state, «Por llevar al texto» and «Nueva entrada» in the bar: the design round of 13 December)
import assert from 'node:assert/strict';
import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { waitForResult, pressComprobar } from '../support/norm.mjs';
import { authorFiles, choose, pressWhenReady, startEntry, DECISION, inNotebook, LEGACY, mainText, notebookSpace, openEntry, openNotebook, pageTitle, WORK } from '../support/notebook.mjs';
import { launchApp } from '../support/app.mjs';
import { editInput, unfoldRootTypes } from '../support/roots.mjs';
import { git, removeSpace, snapshotDiff, text } from '../support/space.mjs';
import { eventually, openBranch, openWork, page, openView } from '../support/ui.mjs';

test('notebook-1 · the Cuaderno mode of the lateral opens the pages of decisions and revisions, and browsing writes nothing', () => inNotebook(async ({ browser, space }) => {
  const before = authorFiles(space);
  await page(browser, 'click', 'Cuaderno', 'navigator');
  const rows = await browser.execute(() => [...document.querySelectorAll('nav[aria-label="Navegador del árbol"] [data-document]')].map((row) => row.getAttribute('data-document')));
  assert.ok(rows.includes('notebook') && rows.includes('reviews'), 'the Cuaderno mode of the lateral has a row for each page');
  const decisions = await openNotebook(browser, 'Decisiones');
  for (const entry of ['Nora ya no cuenta barcas', 'El faro se apaga']) assert.ok(decisions.includes(entry), entry);
  const revisions = await openNotebook(browser, 'Revisiones');
  assert.ok(revisions.includes('Parte (I) rehecha por densidad'));
  // Who knows what moved to Raíces, computed from the secrets: the notebook no longer lists it.
  assert.ok(!decisions.includes('Quién sabe qué') && !revisions.includes('Quién sabe qué'), 'no section of who knows what in the notebook');
  await openNotebook(browser, 'Decisiones');
  await openEntry(browser, 'Nora ya no cuenta barcas');
  const decision = await mainText(browser);
  for (const label of ['Lo que vale ahora', 'Lo que sustituyó', 'Frases retiradas', 'Fecha', 'Estado']) assert.ok(decision.includes(label), label);
  const chips = await browser.execute(() => [...document.querySelectorAll('vv-notebook-entry [data-phrase]')].map((chip) => chip.textContent.trim()));
  assert.deepEqual(chips, ['contaba las barcas amarradas']);
  const values = await browser.execute(() => [...document.querySelectorAll('vv-notebook-entry input, vv-notebook-entry textarea')].map((field) => field.value));
  assert.ok(values.includes('Nora mira el mar.') && values.includes('Nora contaba las barcas.'));
  // The date is said in short Spanish on a button, with its weekday, and edited in a Kimen date field that keeps `2026-12-11`, the format of the file.
  assert.equal(await browser.execute(() => document.querySelector('vv-notebook-entry .date-button')?.textContent.trim()), 'vie 11 dic', 'the date says «vie 11 dic», with no line of its own under it');
  await browser.execute(() => document.querySelector('vv-notebook-entry .date-button').click());
  const date = await eventually(() => browser.execute(() => document.querySelector('vv-notebook-entry ki-date-picker')?.value ?? null), Boolean, { message: 'the date field' });
  assert.equal(date, '2026-12-11');
  await eventually(() => mainText(browser), (words) => words.includes('Dónde sigue contándose lo anterior') && /5 \(II\)/.test(words), { message: 'where the phrase is still told' });
  assert.equal(snapshotDiff(before, authorFiles(space)), '');
}));

test('notebook-2 · a new revision linked to a part is a file under notebook/revisions and opens the part', () => inNotebook(async ({ browser, space }) => {
  await openNotebook(browser, 'Revisiones');
  await startEntry(browser);
  await eventually(() => page(browser, 'find', 'Título de la entrada', 'editor'), (hits) => hits.length > 0, { message: 'the new entry form' });
  await editInput(browser, 'vv-notebook-new-entry input', '7 (II) rehecha por densidad');
  await choose(browser, 'Parte a la que se refiere', 'branches/ep3-harvest-festival/ch-05-iris/part-2.md');
  await pressWhenReady(browser, 'Crear');
  const file = `${WORK}/notebook/revisions/7-ii-rehecha-por-densidad.md`;
  const source = await eventually(() => (existsSync(path.join(space, file)) ? text(space, file) : ''), Boolean, { message: 'the revision to be written' });
  assert.match(source, /^type: "?Revision"?$/m);
  assert.match(source, /x-vivarium-about: "branches\/ep3-harvest-festival\/ch-05-iris\/part-2\.md"/);
  assert.match(source, /x-vivarium-date: "\d{4}-\d{2}-\d{2}"/);
  await eventually(() => page(browser, 'find', 'Abrir la parte', 'editor'), (hits) => hits.length > 0, { message: 'the link to the part' });
  await page(browser, 'click', 'Abrir la parte', 'editor');
  await eventually(() => page(browser, 'shownText', 'editor'), (shown) => shown.includes('El muelle olía a sal'), { message: 'part 2 open' });
}));

test('notebook-3 · decisions are not roots: the list of Raíces and the table of metrics leave them out', () => inNotebook(async ({ browser }) => {
  await page(browser, 'click', 'Raíces', 'navigator');
  await eventually(() => page(browser, 'shownWords', 'navigator'), (list) => list.includes('Nora'), { message: 'the roots' });
  // Corrected for S37 of the second review: the lateral opens with the people and their ties; every type is opened to read them all.
  await unfoldRootTypes(browser);
  const words = await page(browser, 'shownWords', 'navigator');
  for (const decision of ['Nora ya no cuenta barcas', 'El faro se apaga', 'Decisiones', 'Decisión']) assert.ok(!words.some((word) => word.includes(decision)), decision);
  assert.ok(words.some((word) => word.includes('Las cartas')), 'a secret is still a root');
  await openView(browser, 'Métricas');
  const metrics = await eventually(() => browser.execute(() => document.querySelector('vv-metrics-pane')?.innerText ?? ''), (shown) => shown.includes('Menciones por nombre y alias') && shown.includes('Nora'), { message: 'the metrics with the roots' });
  assert.ok(!metrics.includes('El faro se apaga') && !metrics.includes('Decisión'));
  assert.ok(metrics.includes('Nora'));
}));

test('notebook-4 · Comprobar warns about a retired phrase of a notebook decision and of a decision kept as a root, and changes nothing', () => inNotebook(async ({ browser, space }) => {
  const before = authorFiles(space);
  await page(browser, 'click', 'Ramas', 'navigator');
  await openBranch(browser, 'Parte (II)');
  await eventually(() => page(browser, 'shownText', 'editor'), (shown) => shown.includes('El muelle olía a sal'), { message: 'part 2' });
  await pressComprobar(browser);
  await waitForResult(browser);
  const cards = await eventually(() => browser.execute(() => [...document.querySelectorAll('vv-retired-cards .card')].map((card) => card.innerText.replace(/\s+/g, ' ').trim())), (list) => list.length === 1, { message: 'the card of the notebook decision' });
  assert.match(cards[0], /Nora ya no cuenta barcas/);
  assert.match(cards[0], /Ahora: Nora mira el mar\./);
  assert.equal(snapshotDiff(before, authorFiles(space)), '');
  await page(browser, 'click', 'Ver la decisión', null);
  await eventually(() => mainText(browser), (shown) => shown.includes('Lo que vale ahora'), { message: 'its entry in the Cuaderno' });
  const values = await browser.execute(() => [...document.querySelectorAll('vv-notebook-entry textarea')].map((field) => field.value));
  assert.ok(values.includes('Nora mira el mar.'));
  assert.ok(existsSync(path.join(space, LEGACY)), 'the decision kept as a root has not moved');
}));

test('notebook-5 · editing a decision saves it in its own file and keeps what the author did not touch', () => inNotebook(async ({ browser, space }) => {
  await openNotebook(browser);
  await openEntry(browser, 'Nora ya no cuenta barcas');
  await editInput(browser, 'vv-notebook-phrases input', 'cuenta las barcas');
  await browser.execute(() => document.querySelector('vv-notebook-phrases form').requestSubmit());
  await eventually(() => browser.execute(() => document.querySelectorAll('vv-notebook-entry [data-phrase]').length), (count) => count === 2, { message: 'the second chip' });
  await pressWhenReady(browser, 'Guardar');
  const source = await eventually(() => text(space, DECISION), (saved) => saved.includes('cuenta las barcas'), { message: 'the phrase saved' });
  assert.match(source, /  - "?contaba las barcas amarradas"?/);
  assert.match(source, /x-vivarium-state: decidida/);
  assert.equal(readFileSync(path.join(space, DECISION), 'utf8'), source);
}));

test('notebook-date-1 · the date of an entry is said «dom 13 dic» and chosen in a date field, and the file keeps 2026-12-13', () => inNotebook(async ({ browser, space }) => {
  await openNotebook(browser);
  await openEntry(browser, 'Nora ya no cuenta barcas');
  const said = () => browser.execute(() => document.querySelector('vv-notebook-entry .date-button')?.textContent.trim() ?? null);
  assert.equal(await said(), 'vie 11 dic');
  await browser.execute(() => document.querySelector('vv-notebook-entry .date-button').click());
  await eventually(() => browser.execute(() => Boolean(document.querySelector('vv-notebook-entry ki-date-picker'))), Boolean, { message: 'the calendar field' });
  // The day the author picks in the calendar arrives as the field's own event, with the day in the form the file keeps.
  await browser.execute(() => {
    const field = document.querySelector('vv-notebook-entry ki-date-picker');
    field.value = '2026-12-13';
    field.dispatchEvent(new CustomEvent('ki-change', { detail: { value: '2026-12-13' }, bubbles: true, composed: true }));
  });
  await eventually(said, (words) => words === 'dom 13 dic', { message: 'the button saying the new day' });
  await pressWhenReady(browser, 'Guardar');
  const source = await eventually(() => text(space, DECISION), (saved) => saved.includes('2026-12-13'), { message: 'the day saved' });
  assert.match(source, /x-vivarium-decided-on: "2026-12-13"/);
  assert.ok(!source.includes('2026-12-11') && !source.includes('dic 2026'), 'the file keeps the ISO day and nothing said in words');
  assert.match(source, /x-vivarium-state: decidida/);
}));

test('notebook-6 · a closed entry shows a whole short title, no source path, no repeated title and no placeholder for a missing day', () => inNotebook(async ({ browser, space }) => {
  const reason = 'Los interludios pasan a ser partes numeradas: ahora es 12 (IV), contada por Anya (Rio, 13 de diciembre de 2026).';
  const folder = path.join(space, WORK, 'notebook', 'decisions');
  mkdirSync(folder, { recursive: true });
  const old = reason.slice(0, 80);
  const entry = (title, lines, body) => `---\ntype: Decision\ntitle: ${JSON.stringify(title)}\n${lines}x-vivarium-state: decidida\n---\n\n${body}\n`;
  // What an earlier bring-in wrote: a title cut at 80 characters, the reason as text, the path in the text.
  writeFileSync(path.join(folder, 'old-cut.md'), entry(old, 'x-vivarium-decided-on: "2026-12-13"\n', `${reason}\n\nTraída de la lista de frases retiradas «fanfic/.continuidad/retirado.yml».`));
  // What the bring-in writes now: a short title, the origin as a field and no day because the list had none.
  writeFileSync(path.join(folder, 'new-whole.md'), entry('Elise ya no pide cambiar de pareja', 'x-vivarium-origin: "fanfic/.continuidad/retirado.yml"\n', ''));
  const cards = async () => browser.execute(() => Object.fromEntries([...document.querySelectorAll('vv-notebook-entry')].map((card) => [card.querySelector('.entry-title')?.value ?? card.querySelector('.entry-title')?.textContent?.trim(), card.innerText.replace(/\s+/g, ' ').trim()])));
  await openNotebook(browser);
  const shown = await eventually(cards, (found) => Object.keys(found).some((title) => title.startsWith('Los interludios')) && 'Elise ya no pide cambiar de pareja' in found, { message: 'the two entries' });
  // The design reviews of December (R42, S9; PropCuaderno): a title an older bring-in cut is the first clause of the text,
  // whole, and the description goes on from there without saying the title again or starting with an ellipsis.
  const tidied = Object.keys(shown).find((title) => title.startsWith('Los interludios'));
  assert.equal(tidied, 'Los interludios pasan a ser partes numeradas', 'a title cut mid-word becomes the first clause of its text');
  assert.ok(!shown[tidied].includes('retirado.yml') && !shown[tidied].includes('Traída'), shown[tidied]);
  assert.match(shown[tidied], /13 dic/, 'the day is short and in Spanish');
  assert.ok(shown[tidied].includes('Ahora es 12 (IV), contada por Anya'), `the description goes on where the title stops: ${shown[tidied]}`);
  assert.equal(shown[tidied].split('Los interludios pasan a ser partes numeradas').length, 2, `the title is not said twice: ${shown[tidied]}`);
  assert.ok(!/(^|\s)…/.test(shown[tidied]), `no line starts with an ellipsis: ${shown[tidied]}`);
  const fresh = shown['Elise ya no pide cambiar de pareja'];
  assert.ok(!fresh.includes('retirado.yml'), fresh);
  assert.ok(!/Sin fecha|undefined|null|—|\d{4}-\d{2}-\d{2}/.test(fresh), `an undated entry shows no day: ${fresh}`);
  assert.equal(fresh.split('Elise ya no pide cambiar de pareja').length, 2, 'the title is not said twice');
  // Where it came from is told in Spanish once the entry is open, never as a path.
  await browser.execute(() => [...document.querySelectorAll('vv-notebook-entry .entry-open')].find((open) => open.textContent.includes('Elise ya no pide cambiar de pareja')).click());
  const open = await eventually(cards, (found) => /De tu lista de frases retiradas/.test(found['Elise ya no pide cambiar de pareja'] ?? ''), { message: 'the origin of the open entry' });
  assert.ok(!open['Elise ya no pide cambiar de pareja'].includes('retirado.yml'), open['Elise ya no pide cambiar de pareja']);
}));

/** The filters of the decisions as the page shows them: their words and which one is pressed. */
const filters = (browser) => browser.execute(() => [...document.querySelectorAll('main [data-filter]')].map((chip) => `${chip.textContent.trim()}${chip.getAttribute('aria-pressed') === 'true' ? ' ✓' : ''}`));
const titles = (browser) => browser.execute(() => [...document.querySelectorAll('vv-notebook-entry .entry-title')].map((title) => title.textContent.trim()));

test('notebook-7 · the page of the decisions says where each stands, searches the whole work for what was retired and filters by state', () => inNotebook(async ({ browser, space }) => {
  const before = authorFiles(space);
  const shown = await openNotebook(browser);
  assert.ok(shown.includes('Lo que decidiste y la versión que sustituyó. Vivarium busca en toda la obra las frases que retiraste.'), 'the intro is the drawing\'s');
  assert.ok(!shown.includes('Revisiones') && !shown.includes('Quién sabe qué'), 'the page is about decisions alone');
  await eventually(() => filters(browser), (chips) => chips.join('|') === 'Todas · 2 ✓|Por llevar al texto · 1|Decididas · 1|Retiradas · 0', { message: 'the filters, once the work was searched' });
  const pending = await eventually(() => browser.execute(() => document.querySelector('vv-notebook-entry [data-standing="pending"]')?.closest('li')?.innerText.replace(/\s+/g, ' ').trim() ?? ''), Boolean, { message: 'the decision that waits for the text' });
  assert.match(pending, /^Nora ya no cuenta barcas Por llevar al texto/);
  assert.match(pending, /Lo anterior sigue en 5 \(II\), párrafo \d+/, 'it says where, naming the part in short as PropCuaderno does («8 (I)»)');
  assert.match(pending, /afecta a 5 \(II\) · Ir a la frase · Ya no aplica/, 'the meta line names the part in short and ends with the two links (PropCuaderno)');
  assert.match(pending, /Ir a la frase/);
  assert.match(pending, /Ya no aplica/);
  assert.match(await browser.execute(() => document.querySelector('vv-notebook-entry [data-standing="decided"]')?.textContent.trim() ?? ''), /^Decidida$/, 'the other one is decided');
  await page(browser, 'click', 'Por llevar al texto · 1', 'editor');
  assert.deepEqual(await eventually(() => titles(browser), (list) => list.length === 1, { message: 'only what waits' }), ['Nora ya no cuenta barcas']);
  await page(browser, 'click', 'Decididas · 1', 'editor');
  assert.deepEqual(await eventually(() => titles(browser), (list) => list.length === 1 && list[0] === 'El faro se apaga', { message: 'only what is decided' }), ['El faro se apaga']);
  await page(browser, 'click', 'Retiradas · 0', 'editor');
  await eventually(() => mainText(browser), (text) => text.includes('Ninguna decisión está en este estado.'), { message: 'the calm empty filter' });
  assert.equal(snapshotDiff(before, authorFiles(space)), '', 'looking and filtering write nothing');
}));

test('notebook-8 · «Ir a la frase» opens the part that still tells the old version, and «Ya no aplica» retires the decision and nothing else', () => inNotebook(async ({ browser, space }) => {
  await openNotebook(browser);
  await eventually(() => page(browser, 'find', 'Ir a la frase', 'editor'), (hits) => hits.length > 0, { message: 'the link to the sentence' });
  await page(browser, 'click', 'Ir a la frase', 'editor');
  await eventually(() => page(browser, 'shownText', 'editor'), (words) => words.includes('El muelle olía a sal'), { message: 'part 2 open' });
  await openNotebook(browser);
  await eventually(() => page(browser, 'find', 'Ya no aplica', 'editor'), (hits) => hits.length > 0, { message: 'the second link' });
  const before = authorFiles(space);
  await page(browser, 'click', 'Ya no aplica', 'editor');
  const source = await eventually(() => text(space, DECISION), (saved) => /x-vivarium-state: "?retirada"?/.test(saved), { message: 'the decision retired' });
  assert.match(source, /  - "?contaba las barcas amarradas"?/, 'its phrases stay');
  const after = authorFiles(space);
  const changed = Object.keys(after).filter((name) => after[name] !== before[name]);
  assert.deepEqual(changed, [DECISION], 'only the decision changed');
  await eventually(() => filters(browser), (chips) => chips.join('|') === 'Todas · 2 ✓|Por llevar al texto · 0|Decididas · 1|Retiradas · 1', { message: 'the filters after it' });
  const row = await browser.execute(() => document.querySelector('vv-notebook-entry [data-standing="retired"]')?.textContent.trim() ?? '');
  assert.equal(row, 'Retirada');
}));

// A phrase can be still told in the notes beside an episode's branches: «Ir a la frase» opens them as a document, at that
// paragraph, named after the episode and never by their path (backlog notebook-notes-in-window).
test('notebook-8 · a phrase still told only in an episode\'s notes offers «Ir a la frase», which opens the notes at that paragraph', async () => {
  const NOTES = `${WORK}/branches/ep3-harvest-festival/notes.md`;
  await inNotebook(async ({ browser, space }) => {
    writeFileSync(path.join(space, NOTES), 'Notas del episodio.\n\n> **Cambiado en el repaso:** Iris guardaba [la marea de los martes](https://example.com/mareas) en un cuaderno.\n');
    writeFileSync(path.join(space, WORK, 'notebook/decisions/la-marea.md'), '---\ntype: Decision\ntitle: La marea ya no se apunta\nx-vivarium-decided-on: "2026-12-12"\nx-vivarium-retired-phrases:\n  - la marea de los martes\nx-vivarium-state: decidida\n---\n\nIris ya no apunta las mareas.\n');
    const before = authorFiles(space);
    await openNotebook(browser);
    const row = () => browser.execute(() => [...document.querySelectorAll('vv-notebook-entry')].find((entry) => entry.textContent.includes('La marea ya no se apunta'))?.innerText.replace(/\s+/g, ' ').trim() ?? '');
    const shown = await eventually(row, (text) => text.includes('Ir a la frase'), { message: 'the pending decision told in the notes' });
    assert.match(shown, /Por llevar al texto/);
    assert.match(shown, /las notas de/, `the notes are named by their episode: ${shown}`);
    assert.ok(!shown.includes('Mostrar en el Finder'), shown);
    // Opened, the entry keeps its title and its own section lists the same place, from the same search (verification review V5).
    await browser.execute(() => [...document.querySelectorAll('vv-notebook-entry')].find((entry) => entry.textContent.includes('La marea ya no se apunta')).querySelector('.entry-open').click());
    const section = await eventually(() => browser.execute(() => {
      const card = [...document.querySelectorAll('vv-notebook-entry')].find((entry) => entry.querySelector('.entry-title')?.value === 'La marea ya no se apunta');
      return card?.querySelector('vv-root-decision')?.innerText.replace(/\s+/g, ' ').trim() ?? '';
    }), (text) => text.includes('la marea de los martes'), { message: 'the section of the open entry lists the notes' });
    assert.match(section, /Las notas de/, section);
    assert.ok(!/[>*\]]|\]\(|https?:/.test(section.replace(/Ir a la frase/g, '')), `the quote is plain words, no Markdown: ${section}`);
    assert.match(section, /«Cambiado en el repaso: Iris guardaba la marea de los martes»/, section);
    assert.match(section, /Ir a la frase/, section);
    assert.ok(!section.includes('ya no se cuenta en ningún sitio'), section);
    await browser.execute(() => [...document.querySelectorAll('vv-notebook-entry')].find((entry) => entry.querySelector('.entry-title')?.value === 'La marea ya no se apunta').querySelector('.entry-head ki-icon-button').click());
    await eventually(() => browser.execute(() => Boolean([...document.querySelectorAll('vv-notebook-entry')].find((entry) => entry.querySelector('.entry-meta .link')))), Boolean, { message: 'the entry closed again' });
    await browser.execute(() => [...document.querySelectorAll('vv-notebook-entry')].find((entry) => entry.textContent.includes('La marea ya no se apunta'))
      .querySelector('.entry-meta .link').click());
    const words = await eventually(() => page(browser, 'shownText', 'editor'), (text) => text.includes('la marea de los martes'), { message: 'the notes open at that paragraph' });
    assert.ok(!words.includes('branches/'), `no path on the screen: ${words}`);
    // The notes are not a part: none of the state, check, point of view or publication that belong to a part is drawn (backlog notes-open-as-document-chrome).
    const chrome = await browser.execute(() => [document.querySelector('vv-title-bar')?.innerText ?? '', document.querySelector('vv-part-meta')?.innerText ?? ''].join(' | '));
    assert.ok(!/Borrador|Comprobar|Revisar|Punto de vista|Marcar como publicada|Programada|Aprobada/.test(chrome), `the notes carry no chrome of a part: ${chrome}`);
    assert.equal(snapshotDiff(before, authorFiles(space)), '', 'opening the notes writes nothing');
  });
});

test('notebook-9 · the page of the revisions has its own lateral row, its own bar with «Nueva entrada» and none of the decisions', () => inNotebook(async ({ browser }) => {
  const shown = await openNotebook(browser, 'Revisiones');
  assert.ok(shown.includes('Una nota con fecha sobre una parte: qué rehiciste y por qué.'));
  assert.ok(shown.includes('Parte (I) rehecha por densidad'));
  assert.ok(!shown.includes('Nora ya no cuenta barcas') && !shown.includes('Por llevar al texto'), 'no decisions here');
  assert.equal((await browser.execute(() => document.querySelectorAll('main [data-filter]').length)), 0, 'no filter by state on the revisions');
  assert.equal((await page(browser, 'find', 'Nueva entrada', 'titleBar')).length, 1, 'the bar offers «Nueva entrada»');
  const marked = await browser.execute(() => [...document.querySelectorAll('nav[aria-label="Navegador del árbol"] [aria-current="page"]')].map((row) => row.textContent.trim()));
  assert.ok(marked.includes('Revisiones') && !marked.includes('Decisiones'), `the lateral marks Revisiones: ${marked}`);
  const trail = await browser.execute(() => [...document.querySelectorAll('header .trail .level')].map((level) => level.textContent.trim()));
  assert.deepEqual(trail.slice(-2), ['Cuaderno', 'Revisiones'], 'the trail names the Cuaderno and the page');
  assert.equal(await pageTitle(browser), 'Revisiones');
  await page(browser, 'click', 'Decisiones', 'navigator');
  await eventually(() => pageTitle(browser), (title) => title === 'Decisiones', { message: 'the other page' });
  assert.equal((await page(browser, 'find', 'Nueva entrada', 'titleBar')).length, 1);
}));

// Bug review item 5: opening or closing an entry keeps the keyboard with it.
test('notebook-10 · opening an entry puts the keyboard on its title and closing it puts it back on its heading', () => inNotebook(async ({ browser }) => {
  await openNotebook(browser, 'Decisiones');
  await browser.execute(() => [...document.querySelectorAll('vv-notebook-entry .entry-open')].find((button) => button.textContent.includes('Nora ya no cuenta barcas')).click());
  await eventually(() => browser.execute(() => document.activeElement?.classList.contains('entry-title-field') ?? false), Boolean, { message: 'the focus on the title of the open entry' });
  await browser.execute(() => document.querySelector('vv-notebook-entry .entry-head ki-icon-button').click());
  await eventually(() => browser.execute(() => document.activeElement?.classList.contains('entry-open') ?? false), Boolean, { message: 'the focus on the heading of the closed entry' });
}));

// Bug review item 6: a notebook entry in the places of a decision opens as the entry, and a refusal is never swallowed.
test('notebook-11 · a notebook entry listed under «Dónde sigue contándose lo anterior» opens when pressed', async () => {
  const space = notebookSpace();
  const file = path.join(space, 'tidewater/notebook/revisions/ensayo.md');
  mkdirSync(path.dirname(file), { recursive: true });
  writeFileSync(file, '---\ntype: Revision\ntitle: Ensayo del muelle\nx-vivarium-date: "2026-12-09"\n---\n\nNora contaba las barcas amarradas en el muelle.\n');
  git(space, 'add', '-A');
  git(space, 'commit', '-q', '-m', 'An entry that still tells the old phrase');
  let app;
  try {
    app = await launchApp(space);
    const { browser } = app;
    await openWork(browser);
    await openNotebook(browser, 'Decisiones');
    await openEntry(browser, 'Nora ya no cuenta barcas');
    await eventually(() => browser.execute(() => [...document.querySelectorAll('vv-decision-places .place-name')].map((item) => item.textContent.trim())),
      (names) => names.some((name) => /Ensayo/i.test(name)), { message: 'the entry among the places', timeout: 20_000 });
    await browser.execute(() => [...document.querySelectorAll('vv-decision-places .place-name')].find((item) => /Ensayo/i.test(item.textContent)).click());
    await eventually(() => browser.execute(() => [...document.querySelectorAll('vv-notebook-entry .entry-head')].map((head) => head.getAttribute('data-entry'))),
      (ids) => ids.some((id) => /ensayo/.test(id ?? '')), { message: 'the entry opened' });
  } finally {
    await app?.close();
    removeSpace(space);
  }
});

// Bug review item 14: the date button of an entry with no day has one name, not «Cambiar el día, Elegir el día».
test('notebook-12 · the date button of an entry with no day is named «Elegir el día»', () => inNotebook(async ({ browser, space }) => {
  const folder = path.join(space, WORK, 'notebook', 'decisions');
  mkdirSync(folder, { recursive: true });
  writeFileSync(path.join(folder, 'sin-dia.md'), '---\ntype: Decision\ntitle: "Elise ya no pide cambiar de pareja"\nx-vivarium-state: decidida\n---\n\nSin día.\n');
  await openNotebook(browser, 'Decisiones');
  await openEntry(browser, 'Elise ya no pide cambiar de pareja');
  const name = await eventually(() => browser.execute(() => document.querySelector('vv-notebook-date-field .date-button')?.getAttribute('aria-label') ?? ''), Boolean, { message: 'the date button' });
  assert.equal(name, 'Elegir el día');
}));
