// gdd:notebook-1 notebook-2 notebook-3 notebook-4 notebook-5 notebook-date-1 (the pages of Decisiones and Revisiones, the filter by state, «Por llevar al texto» and «Nueva entrada» in the bar: the design round of 13 December)
import assert from 'node:assert/strict';
import { chmodSync, existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { waitForResult, pressReview } from '../support/norm.mjs';
import { slow } from '../support/waits.mjs';
import { authorFiles, detail, pressWhenReady, writeDecision, DECISION, inNotebook, LEGACY, mainText, notebookSpace, openEntry, openNotebook, openRow, pageTitle, rows as pageRows, startEntry, WORK } from '../support/notebook.mjs';
import { launchApp } from '../support/app.mjs';
import { editInput, unfoldRootTypes } from '../support/roots.mjs';
import { git, removeSpace, snapshotDiff, text } from '../support/space.mjs';
import { eventually, openBranch, openWork, page, openView } from '../support/ui.mjs';
import { caretInNote, noteFiles, noteText, openNotes, press, seen, writeNote } from '../support/notes.mjs';

test('notebook-1 · the Cuaderno mode of the lateral opens the pages of decisions and revisions, and browsing writes nothing', () => inNotebook(async ({ browser, space }) => {
  const before = authorFiles(space);
  await page(browser, 'click', 'Cuaderno', 'navigator');
  const rows = await browser.execute(() => [...document.querySelectorAll('nav[aria-label="Navegador del árbol"] [data-document]')].map((row) => row.getAttribute('data-document')));
  assert.deepEqual(rows.filter((row) => ['notebook', 'reviews', 'notes'].includes(row)), ['notebook', 'reviews', 'notes'], 'the Cuaderno mode of the lateral has a row for each page');
  const decisions = await openNotebook(browser, 'Decisiones');
  for (const entry of ['Nora ya no cuenta barcas', 'El faro se apaga']) assert.ok(decisions.includes(entry), entry);
  const revisions = await openNotebook(browser, 'Revisiones');
  assert.ok(revisions.includes('Parte (I) rehecha por densidad'));
  // Who knows what moved to Raíces, computed from the secrets: the notebook no longer lists it.
  assert.ok(!decisions.includes('Descubrimientos') && !revisions.includes('Descubrimientos'), 'no section of who knows what in the notebook');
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

// P16, board Revisiones: a revision notes itself when a published passage is redone, so the page has no «Nueva entrada».
test('E73 · a revision shows before and after, takes its reason where it is, and «Deshacer» puts back the same bytes', () => inNotebook(async ({ browser, space }) => {
  const folder = path.join(space, WORK, 'notebook', 'revisions');
  const file = path.join(folder, 'la-espera.md');
  writeFileSync(file, '---\ntype: Revision\ntitle: "5 (II): la espera"\nx-vivarium-date: "2026-12-12"\nx-vivarium-about: "branches/ep3-harvest-festival/ch-05-iris/part-2.md"\nx-vivarium-before: "Iris *esperaba*."\nx-vivarium-after: "El muelle olía a sal."\n---\n\n');
  await openNotebook(browser, 'Revisiones');
  assert.equal((await page(browser, 'find', 'Nueva entrada', 'titleBar')).length, 0, 'revisions are noted by themselves');
  await openRow(browser, '5 (II): la espera');
  // Corrected for E114: the revision is read in the detail at the right, no longer inside its row.
  const shown = await eventually(() => detail(browser), (words) => words.includes('El muelle olía a sal'), { message: 'the two versions' });
  assert.match(shown, /Sin motivo/);
  assert.ok(shown.includes('Iris esperaba.') && !shown.includes('*'), `the Markdown is read, never shown: ${shown}`);
  const original = readFileSync(file);
  await page(browser, 'click', 'Escribir por qué', 'editor');
  await editInput(browser, 'vv-revision-body textarea', 'Sobraba la explicación.');
  await page(browser, 'click', 'Listo', 'editor');
  await eventually(() => readFileSync(file, 'utf8'), (source) => source.includes('Sobraba la explicación.'), { message: 'the reason saved' });
  await eventually(() => page(browser, 'find', 'Deshacer', null), (hits) => hits.length > 0, { message: 'the way back' });
  await page(browser, 'click', 'Deshacer', null);
  await eventually(() => readFileSync(file).equals(original), Boolean, { message: 'the same bytes as before' });
  await eventually(() => detail(browser), (words) => words.includes('Sin motivo'), { message: 'the reason gone from the screen' });
  await page(browser, 'click', 'Convertir en decisión', 'editor');
  await eventually(() => pageTitle(browser), (title) => title === 'Decisiones', { message: 'the page of the decisions' });
  await eventually(() => browser.execute(() => document.querySelector('vv-decision-new textarea')?.value ?? ''), (value) => value === '5 (II): la espera', { message: 'written, waiting for «Guardar»' });
}));

test('E73 · «Convertir en decisión» adds to a decision she had half written, and takes none of it away', () => inNotebook(async ({ browser, space }) => {
  writeFileSync(path.join(space, WORK, 'notebook/revisions/la-espera.md'), '---\ntype: Revision\ntitle: "5 (II): la espera"\nx-vivarium-date: "2026-12-12"\nx-vivarium-about: "branches/ep3-harvest-festival/ch-05-iris/part-2.md"\nx-vivarium-before: "Iris esperaba."\nx-vivarium-after: "El muelle olía a sal."\n---\n\n');
  await openNotebook(browser, 'Decisiones');
  await writeDecision(browser, 'La barca se hunde en febrero.', false);
  await openNotebook(browser, 'Revisiones');
  await openRow(browser, '5 (II): la espera');
  await page(browser, 'click', 'Convertir en decisión', 'editor');
  await eventually(() => pageTitle(browser), (title) => title === 'Decisiones', { message: 'the page of the decisions' });
  await eventually(() => browser.execute(() => document.querySelector('vv-decision-new textarea')?.value ?? ''), (value) => value === 'La barca se hunde en febrero.\n5 (II): la espera', { message: 'both, waiting for «Guardar»' });
}));

test('E73 · «Ver las dos versiones» goes to the part with its versions in the panel, which opens for them when it was folded', () => inNotebook(async ({ browser, space }) => {
  writeFileSync(path.join(space, WORK, 'notebook/revisions/la-espera.md'), '---\ntype: Revision\ntitle: "5 (II): la espera"\nx-vivarium-date: "2026-12-12"\nx-vivarium-about: "branches/ep3-harvest-festival/ch-05-iris/part-2.md"\nx-vivarium-before: "Iris esperaba."\nx-vivarium-after: "El muelle olía a sal."\n---\n\n');
  await openBranch(browser, 'Parte (II)');
  await page(browser, 'click', 'Ocultar el panel (⌥⌘0)', 'titleBar');
  await openNotebook(browser, 'Revisiones');
  await openRow(browser, '5 (II): la espera');
  await eventually(() => detail(browser), (words) => words.includes('El muelle olía a sal'), { message: 'the revision at the right' });
  await page(browser, 'click', 'Ver las dos versiones', 'editor');
  await eventually(() => page(browser, 'find', 'Versiones de esta rama', 'panel'), (hits) => hits.length > 0, { message: 'the versions in the panel' });
}));

test('E73 · a decision written at the top is a file of the notebook; «Deshacer» takes it back', () => inNotebook(async ({ browser, space }) => {
  const before = authorFiles(space);
  await openNotebook(browser);
  await writeDecision(browser, 'La barca se hunde en febrero.');
  const made = () => Object.keys(authorFiles(space)).filter((name) => !(name in before) && name.endsWith('.md'));
  const [file] = await eventually(made, (files) => files.length === 1, { message: 'the file of the decision' });
  assert.match(file, /notebook\/decisions\//);
  assert.match(text(space, file), /^type: "?Decision"?$/m);
  await eventually(() => pageRows(browser), (list) => list.some((row) => row.startsWith('La barca se hunde')), { message: 'its row' });
  await page(browser, 'click', 'Deshacer', null);
  await eventually(made, (files) => files.length === 0, { message: 'the file gone again' });
  // The file taken back has a hidden name of its own for an instant before it is gone.
  const left = () => snapshotDiff(before, authorFiles(space)).replace(/^added .*\/$/gm, '').trim();
  await eventually(left, (diff) => diff === '', { message: 'nothing left of it' });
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
  const metrics = await eventually(() => browser.execute(() => document.querySelector('vv-metrics-pane')?.innerText ?? ''), (shown) => shown.includes('Quién sale y cuándo') && shown.includes('Nora'), { message: 'the metrics with the roots' });
  assert.ok(!metrics.includes('El faro se apaga') && !metrics.includes('Decisión'));
  assert.ok(metrics.includes('Nora'));
}));

test('notebook-4 · Comprobar warns about a retired phrase of a notebook decision and of a decision kept as a root, and changes nothing', () => inNotebook(async ({ browser, space }) => {
  const before = authorFiles(space);
  await page(browser, 'click', 'Ramas', 'navigator');
  await openBranch(browser, 'Parte (II)');
  await eventually(() => page(browser, 'shownText', 'editor'), (shown) => shown.includes('El muelle olía a sal'), { message: 'part 2' });
  await pressReview(browser);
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
  const reason = 'Las vísperas pasan a ser capítulos numerados: ahora es 12 (IV), contada por Aida (Ria, 13 de diciembre de 2026).';
  const folder = path.join(space, WORK, 'notebook', 'decisions');
  mkdirSync(folder, { recursive: true });
  const old = reason.slice(0, 80);
  const entry = (title, lines, body) => `---\ntype: Decision\ntitle: ${JSON.stringify(title)}\n${lines}x-vivarium-state: decidida\n---\n\n${body}\n`;
  // What an earlier bring-in wrote: a title cut at 80 characters, the reason as text, the path in the text.
  writeFileSync(path.join(folder, 'old-cut.md'), entry(old, 'x-vivarium-decided-on: "2026-12-13"\n', `${reason}\n\nTraída de la lista de frases retiradas «fanfic/.continuidad/retirado.yml».`));
  // What the bring-in writes now: a short title, the origin as a field and no day because the list had none.
  writeFileSync(path.join(folder, 'new-whole.md'), entry('Edith ya no pide cambiar de barca', 'x-vivarium-origin: "fanfic/.continuidad/retirado.yml"\n', ''));
  await openNotebook(browser);
  const titles = () => browser.execute(() => [...document.querySelectorAll('main .row .head b')].map((title) => title.textContent.trim()));
  const found = await eventually(titles, (list) => list.some((title) => title.startsWith('Las vísperas')) && list.includes('Edith ya no pide cambiar de barca'), { message: 'the two entries' });
  // The design reviews of December (R42, S9): a title an older bring-in cut is the first clause of the text, whole, and the
  // description goes on from there without saying the title again or starting with an ellipsis.
  const tidied = found.find((title) => title.startsWith('Las vísperas'));
  assert.equal(tidied, 'Las vísperas pasan a ser capítulos numerados', 'a title cut mid-word becomes the first clause of its text');
  await openRow(browser, tidied);
  // Corrected for E114: the description is in the detail at the right.
  const shown = await eventually(() => detail(browser), (words) => words.includes('Ahora es 12 (IV)'), { message: 'its description' });
  assert.ok(!shown.includes('retirado.yml') && !shown.includes('Traída'), shown);
  assert.match(shown, /13 dic/, 'the day is short and in Spanish');
  assert.equal(shown.split(tidied).length, 2, `the title is not said twice: ${shown}`);
  assert.ok(!/(^|\s)…/.test(shown), `no line starts with an ellipsis: ${shown}`);
  await openRow(browser, 'Edith ya no pide cambiar de barca');
  const fresh = await eventually(() => detail(browser), (words) => words.includes('Edith'), { message: 'the other row' });
  assert.ok(!fresh.includes('retirado.yml') && !/Sin fecha|undefined|null|\d{4}-\d{2}-\d{2}/.test(fresh), `an undated entry shows no day: ${fresh}`);
  // Where it came from is told in Spanish in its form, never as a path.
  await openEntry(browser, 'Edith ya no pide cambiar de barca');
  const form = await eventually(() => browser.execute(() => document.querySelector('vv-notebook-entry')?.innerText ?? ''), (words) => /De tu lista de frases retiradas/.test(words), { message: 'the origin of the open entry' });
  assert.ok(!form.includes('retirado.yml'), form);
}));

/** The filters of the page as it shows them: their words and which one is pressed. */
const filters = (browser) => browser.execute(() => [...document.querySelectorAll('main [data-filter]')].map((chip) => `${chip.textContent.trim()}${chip.getAttribute('aria-pressed') === 'true' ? ' ✓' : ''}`));
const titles = (browser) => browser.execute(() => [...document.querySelectorAll('main .row .head b')].map((title) => title.textContent.trim()));
const rowOf = async (browser, title) => (await pageRows(browser)).find((row) => row.startsWith(title)) ?? '';

test('notebook-7 · E73 · the page of the decisions says where each stands, searches the whole work for what was retired and filters by state', () => inNotebook(async ({ browser, space }) => {
  const before = authorFiles(space);
  const shown = await openNotebook(browser);
  assert.ok(shown.includes('Lo que ya está decidido, para no volver a discutirlo. La IA también lo respeta.'), 'the intro is the board\'s');
  await eventually(() => filters(browser), (chips) => chips.join('|') === 'Todas · 2 ✓|Por llevar al texto · 1|Retiradas · 0', { message: 'the filters, once the work was searched' });
  const pending = await eventually(() => rowOf(browser, 'Nora ya no cuenta barcas'), (row) => row.includes('Falta llevarla al texto'), { message: 'the decision that waits for the text' });
  assert.match(pending, /afecta a 5 \(II\)/);
  assert.match(await rowOf(browser, 'El faro se apaga'), /Al día/);
  await openRow(browser, 'Nora ya no cuenta barcas');
  // Corrected for E114: the actions are in the detail at the right.
  const open = await detail(browser);
  for (const words of ['Ir a la frase', 'Ya está en el texto', 'Editar', 'Ya no vale']) assert.ok(open.includes(words), `${words}: ${open}`);
  await page(browser, 'click', 'Por llevar al texto · 1', 'editor');
  assert.deepEqual(await eventually(() => titles(browser), (list) => list.length === 1, { message: 'only what waits' }), ['Nora ya no cuenta barcas']);
  await page(browser, 'click', 'Retiradas · 0', 'editor');
  await eventually(() => mainText(browser), (words) => words.includes('No hay nada en este filtro.'), { message: 'the calm empty filter' });
  assert.equal(snapshotDiff(before, authorFiles(space)), '', 'looking and filtering write nothing');
}));

test('notebook-8 · E73 · «Ir a la frase» opens the part, and «Ya está en el texto» and «Ya no vale» write the decision alone and can be taken back', () => inNotebook(async ({ browser, space }) => {
  await openNotebook(browser);
  await openRow(browser, 'Nora ya no cuenta barcas');
  await eventually(() => page(browser, 'find', 'Ir a la frase', 'editor'), (hits) => hits.length > 0, { message: 'the link to the sentence' });
  await page(browser, 'click', 'Ir a la frase', 'editor');
  await eventually(() => page(browser, 'shownText', 'editor'), (words) => words.includes('El muelle olía a sal'), { message: 'part 2 open' });
  await openNotebook(browser);
  const original = readFileSync(path.join(space, DECISION));
  const before = authorFiles(space);
  for (const [button, written, state] of [['Ya está en el texto', /x-vivarium-kept:/, 'Al día'], ['Ya no vale', /x-vivarium-state: "?retirada"?/, 'Retirada']]) {
    await openRow(browser, 'Nora ya no cuenta barcas');
    await eventually(() => page(browser, 'find', button, 'editor'), (hits) => hits.length > 0, { message: button });
    await page(browser, 'click', button, 'editor');
    const source = await eventually(() => text(space, DECISION), (saved) => written.test(saved), { message: `${button}, written` });
    assert.match(source, /  - "?contaba las barcas amarradas"?/, 'its phrases stay');
    const after = authorFiles(space);
    assert.deepEqual(Object.keys(after).filter((name) => after[name] !== before[name]), [DECISION], 'only the decision changed');
    await eventually(() => rowOf(browser, 'Nora ya no cuenta barcas'), (row) => row.includes(state), { message: `the row says ${state}` });
    await page(browser, 'click', 'Deshacer', null);
    await eventually(() => readFileSync(path.join(space, DECISION)).equals(original), Boolean, { message: 'the same bytes as before' });
    await eventually(() => rowOf(browser, 'Nora ya no cuenta barcas'), (row) => row.includes('Falta llevarla al texto'), { message: 'pending again' });
  }
}));

// A phrase can be still told in the notes beside an episode's branches: «Ir a la frase» opens them as a document, at that
// paragraph (backlog notebook-notes-in-window).
test('notebook-8 · a phrase still told only in an episode\'s notes offers «Ir a la frase», which opens the notes at that paragraph', async () => {
  const NOTES = `${WORK}/branches/ep3-harvest-festival/notes.md`;
  await inNotebook(async ({ browser, space }) => {
    writeFileSync(path.join(space, NOTES), 'Notas del episodio.\n\n> **Cambiado en el repaso:** Iris guardaba [la marea de los martes](https://example.com/mareas) en un cuaderno.\n');
    writeFileSync(path.join(space, WORK, 'notebook/decisions/la-marea.md'), '---\ntype: Decision\ntitle: La marea ya no se apunta\nx-vivarium-decided-on: "2026-12-12"\nx-vivarium-retired-phrases:\n  - la marea de los martes\nx-vivarium-state: decidida\n---\n\nIris ya no apunta las mareas.\n');
    const before = authorFiles(space);
    await openNotebook(browser);
    await openRow(browser, 'La marea ya no se apunta');
    // Corrected for E114: what the row's detail says is at the right.
    const shown = await eventually(() => detail(browser), (words) => words.includes('Ir a la frase'), { message: 'the pending decision told in the notes' });
    assert.match(shown, /Falta llevarla al texto/);
    assert.match(shown, /las notas de/, `the notes are named by their episode: ${shown}`);
    await openEntry(browser, 'La marea ya no se apunta');
    const section = await eventually(() => browser.execute(() => document.querySelector('vv-notebook-entry vv-root-decision')?.innerText.replace(/\s+/g, ' ').trim() ?? ''),
      (words) => words.includes('la marea de los martes'), { message: 'the section of the open entry lists the notes' });
    assert.match(section, /Las notas de/, section);
    assert.ok(!/[>*\]]|\]\(|https?:/.test(section.replace(/Ir a la frase/g, '')), `the quote is plain words, no Markdown: ${section}`);
    assert.match(section, /«Cambiado en el repaso: Iris guardaba la marea de los martes»/, section);
    await browser.execute(() => document.querySelector('vv-notebook-entry .entry-head ki-icon-button').click());
    await eventually(() => page(browser, 'find', 'Ir a la frase', 'editor'), (hits) => hits.length > 0, { message: 'the row closed again' });
    await page(browser, 'click', 'Ir a la frase', 'editor');
    const words = await eventually(() => page(browser, 'shownText', 'editor'), (content) => content.includes('la marea de los martes'), { message: 'the notes open at that paragraph' });
    assert.ok(!words.includes('branches/'), `no path on the screen: ${words}`);
    const chrome = await browser.execute(() => [document.querySelector('vv-title-bar')?.innerText ?? '', document.querySelector('vv-part-meta')?.innerText ?? ''].join(' | '));
    assert.ok(!/Borrador|Comprobar|Revisar|Punto de vista|Marcar como publicada|Aprobada/.test(chrome), `the notes carry no chrome of a part: ${chrome}`);
    assert.equal(snapshotDiff(before, authorFiles(space)), '', 'opening the notes writes nothing');
  });
});

test('notebook-9 · the page of the revisions has its own lateral row and filters, and none of the decisions', () => inNotebook(async ({ browser }) => {
  const shown = await openNotebook(browser, 'Revisiones');
  assert.ok(shown.includes('Qué rehiciste y por qué. El cambio se apunta solo; el motivo lo pones tú.'));
  assert.ok(shown.includes('Parte (I) rehecha por densidad'));
  assert.ok(!shown.includes('Nora ya no cuenta barcas') && !shown.includes('Por llevar al texto'), 'no decisions here');
  assert.deepEqual((await filters(browser)).map((chip) => chip.replace(/ · .*/, '')), ['Todas', 'En partes publicadas', 'Sin motivo']);
  const marked = await browser.execute(() => [...document.querySelectorAll('nav[aria-label="Navegador del árbol"] [aria-current="page"]')].map((row) => (row.querySelector('span:not(.vv-count)') ?? row).textContent.trim()));
  assert.ok(marked.includes('Revisiones') && !marked.includes('Decisiones'), `the lateral marks Revisiones: ${marked}`);
  const trail = await browser.execute(() => [...document.querySelectorAll('header .trail .level')].map((level) => level.textContent.trim()));
  assert.deepEqual(trail.slice(-2), ['Cuaderno', 'Revisiones'], 'the trail names the Cuaderno and the page');
  await page(browser, 'click', 'Decisiones', 'navigator');
  await eventually(() => pageTitle(browser), (title) => title === 'Decisiones', { message: 'the other page' });
}));

// Bug review item 5: opening or closing an entry's form keeps the keyboard with it.
test('notebook-10 · closing the form of a decision puts the keyboard back on the page', () => inNotebook(async ({ browser }) => {
  await openNotebook(browser, 'Decisiones');
  await openEntry(browser, 'Nora ya no cuenta barcas');
  await browser.execute(() => document.querySelector('vv-notebook-entry .entry-head ki-icon-button').click());
  await eventually(() => browser.execute(() => Boolean(document.activeElement?.closest('main .rows'))), Boolean, { message: 'the focus on the row of the closed entry' });
}));

// Bug review item 6: a notebook entry in the places of a decision opens as the entry, and a refusal is never swallowed.
// E114: it is read at the right of the page of its kind, with its row marked, also when it is one of the older ones.
test('notebook-11 · a notebook entry listed under «Dónde sigue contándose lo anterior» opens when pressed', async () => {
  const space = notebookSpace();
  const file = path.join(space, 'tidewater/notebook/revisions/ensayo.md');
  mkdirSync(path.dirname(file), { recursive: true });
  writeFileSync(file, '---\ntype: Revision\ntitle: Ensayo del muelle\nx-vivarium-date: "2026-12-09"\n---\n\nNora contaba las barcas amarradas en el muelle.\n');
  // As many newer ones as the page draws before it offers the older, so that this one is among those it keeps back.
  for (let day = 10; day < 30; day += 1) {
    writeFileSync(path.join(path.dirname(file), `marea-${day}.md`), `---\ntype: Revision\ntitle: Marea del ${day}\nx-vivarium-date: "2026-12-${day}"\n---\n\nOtra pleamar.\n`);
  }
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
    await eventually(() => pageTitle(browser), (title) => title === 'Revisiones', { message: 'the page of its kind' });
    await eventually(() => detail(browser), (said) => said.includes('Ensayo del muelle'), { message: 'the entry read at the right' });
    const marked = () => browser.execute(() => [...document.querySelectorAll('main .rows .head[aria-current="true"] b')].map((title) => title.textContent.trim()));
    await eventually(marked, (titles) => titles.join() === 'Ensayo del muelle', { message: 'its row marked in the list' });
    assert.equal(await browser.execute(() => Boolean(document.querySelector('main vv-notebook-entry'))), false, 'read, not in its form');
  } finally {
    await app?.close();
    removeSpace(space);
  }
});

// Bug review item 14: the date button of an entry with no day has one name, not «Cambiar el día, Elegir el día».
test('notebook-12 · the date button of an entry with no day is named «Elegir el día»', () => inNotebook(async ({ browser, space }) => {
  const folder = path.join(space, WORK, 'notebook', 'decisions');
  mkdirSync(folder, { recursive: true });
  writeFileSync(path.join(folder, 'sin-dia.md'), '---\ntype: Decision\ntitle: "Edith ya no pide cambiar de barca"\nx-vivarium-state: decidida\n---\n\nSin día.\n');
  await openNotebook(browser, 'Decisiones');
  await openEntry(browser, 'Edith ya no pide cambiar de barca');
  const name = await eventually(() => browser.execute(() => document.querySelector('vv-notebook-date-field .date-button')?.getAttribute('aria-label') ?? ''), Boolean, { message: 'the date button' });
  assert.equal(name, 'Elegir el día');
}));

// E99 and E103 of P16 take the place of the form that asked for a name first: a note is written on its page.
test('notebook-13 · a loose note is written where it is read and goes only after she says so, with a copy in the versions', () => inNotebook(async ({ browser, space }) => {
  await openNotes(browser);
  await press(browser, 'Escribe una nota…');
  await seen(browser, ({ head }) => head === 'Nota nueva', 'the new note');
  await caretInNote(browser);
  await writeNote(browser, 'Suena dos veces y nadie la oye.');
  const [name] = await eventually(() => noteFiles(space), (names) => names.length === 1, { message: 'the file of the note' });
  await eventually(() => noteText(space, name), (source) => source.includes('Suena dos veces y nadie la oye.'), { message: 'the note saved' });
  await press(browser, 'Quitar', 'vv-note-view');
  await press(browser, 'Cancelar', 'vv-note-question');
  assert.equal(noteFiles(space).length, 1);
  await press(browser, 'Quitar', 'vv-note-view');
  await press(browser, 'Quitar', 'vv-note-question');
  await eventually(() => noteFiles(space), (names) => names.length === 0, { message: 'the note gone' });
  await seen(browser, ({ text }) => text.includes('Todavía no hay notas'), 'the page without it');
  assert.match(git(space, 'log', '--name-only', '--format='), new RegExp(`notebook/notes/${name.replaceAll('.', '\\.')}`), 'a copy stays in the versions');
}));

/** Where every row of the list stands, and what has the keyboard. */
const places = (browser) => browser.execute(() => [...document.querySelectorAll('main .rows > .row')].map((row) => {
  const { left, top, width, height } = row.getBoundingClientRect();
  return [left, top, width, height].map(Math.round).join(' ');
}));
const focused = (browser) => browser.execute(() => document.activeElement?.querySelector('b')?.textContent.trim() ?? null);
const pressKey = (browser, key) => browser.execute((key) => document.activeElement.dispatchEvent(new KeyboardEvent('keydown', { key, bubbles: true })), key);
const closeDetail = (browser) => browser.execute(() => document.querySelector('main .vv-side ki-icon-button').click());

test('E114 · a press shows the decision at the right without moving the list, another changes it, the cross closes it and the keyboard goes back to its row', () => inNotebook(async ({ browser, space }) => {
  const before = authorFiles(space);
  await openNotebook(browser);
  await eventually(() => rowOf(browser, 'Nora ya no cuenta barcas'), (row) => row.includes('Falta llevarla al texto'), { message: 'the work searched' });
  await openRow(browser, 'El faro se apaga');
  const still = await places(browser);
  assert.match(await detail(browser), /El faro se apaga/);
  await openRow(browser, 'Nora ya no cuenta barcas');
  const other = await eventually(() => detail(browser), (words) => words.includes('Nora ya no cuenta barcas'), { message: 'the other detail' });
  assert.ok(!other.includes('El faro se apaga'), other);
  assert.deepEqual(await places(browser), still, 'no row moved');
  await closeDetail(browser);
  await eventually(() => detail(browser), (words) => words === '', { message: 'closed' });
  assert.equal(await eventually(() => focused(browser), Boolean, { message: 'the focus' }), 'Nora ya no cuenta barcas');
  assert.deepEqual(await places(browser), still, 'closing moves nothing either');
  const titles = await browser.execute(() => [...document.querySelectorAll('main .row .head b')].map((title) => title.textContent.trim()));
  const at = titles.indexOf('Nora ya no cuenta barcas');
  await pressKey(browser, at === 0 ? 'ArrowDown' : 'ArrowUp');
  assert.equal(await focused(browser), titles[at === 0 ? 1 : at - 1], 'the arrows go from row to row');
  assert.equal(await detail(browser), '', 'and open nothing by themselves');
  assert.equal(snapshotDiff(before, authorFiles(space)), '');
}));

test('E114 · a reason half written stays while she presses another row, the cross or a filter', () => inNotebook(async ({ browser, space }) => {
  const folder = path.join(space, WORK, 'notebook', 'revisions');
  writeFileSync(path.join(folder, 'la-espera.md'), '---\ntype: Revision\ntitle: "5 (II): la espera"\nx-vivarium-date: "2026-12-12"\nx-vivarium-about: "branches/ep3-harvest-festival/ch-05-iris/part-2.md"\n---\n\n');
  await openNotebook(browser, 'Revisiones');
  await openRow(browser, '5 (II): la espera');
  await page(browser, 'click', 'Escribir por qué', 'editor');
  await editInput(browser, 'vv-revision-body textarea', 'A medias.');
  const written = () => browser.execute(() => document.querySelector('vv-revision-body textarea')?.value ?? null);
  const back = async (message) => {
    await openRow(browser, '5 (II): la espera');
    assert.equal(await eventually(written, (value) => value !== null, { message }), 'A medias.', message);
  };
  await openRow(browser, 'Parte (I) rehecha por densidad');
  await back('after another row');
  await closeDetail(browser);
  await back('after the cross');
  await page(browser, 'click', 'Todas · 2', 'editor');
  await back('after a filter');
}));

test('E114 · a decision that cannot be written is said over the page, and her words stay in the field', () => inNotebook(async ({ browser, space }) => {
  const before = authorFiles(space);
  const folder = path.join(space, WORK, 'notebook', 'decisions');
  await openNotebook(browser);
  chmodSync(folder, 0o555);
  try {
    await writeDecision(browser, 'La barca se hunde en febrero.');
    const notice = () => browser.execute(() => document.querySelector('main vv-decisions-page ki-alert')?.heading ?? '');
    await eventually(notice, (words) => words.startsWith('No se ha podido crear la entrada'), { message: 'the notice' });
    assert.equal(await browser.execute(() => document.querySelector('vv-decision-new textarea')?.value), 'La barca se hunde en febrero.');
    assert.equal(snapshotDiff(before, authorFiles(space)), '');
  } finally {
    chmodSync(folder, 0o755);
  }
}));

for (const [section, page_] of [['Decisiones', 'vv-decisions-page'], ['Revisiones', 'vv-revisions-page']]) {
  test(`E114 · while the notebook is on its way ${section} waits under its own heading, in the drawn gaps, and nothing of it moves when the list comes`, () => inNotebook(async ({ browser }) => {
    await slow(browser, 'notebook', 3000);
    await page(browser, 'click', 'Cuaderno', 'navigator');
    await page(browser, 'click', section, 'navigator');
    const heading = () => browser.execute(() => {
      const pane = document.querySelector('vv-notebook-pane');
      const [title, lead] = ['h1', 'h1 + p'].map((selector) => pane?.querySelector(selector));
      const at = ({ left, top }) => [Math.round(left), Math.round(top)];
      const gaps = [...pane?.querySelectorAll('vv-wait .vv-sk') ?? []];
      return {
        said: [title?.previousElementSibling?.textContent.trim() ?? '', title?.textContent.trim() ?? '', lead?.textContent.trim() ?? ''],
        places: title && lead ? [at(title.getBoundingClientRect()), at(lead.getBoundingClientRect())] : [],
        // The board: a box where a new entry is written, and five entries of two lines.
        gaps: gaps.map((gap) => Math.round(gap.getBoundingClientRect().height)),
      };
    });
    const waiting = await eventually(heading, (seen) => seen.said[1] === section && seen.gaps.length > 0, { message: 'the wait', timeout: 2500 });
    assert.deepEqual(waiting.gaps, [44, ...Array(5).fill([14, 11]).flat()]);
    await eventually(() => browser.execute((page_) => Boolean(document.querySelector(page_)), page_), Boolean, { message: 'the page', timeout: 8000 });
    const { said, places } = await heading();
    assert.deepEqual([waiting.said, waiting.places], [said, places]);
  }));
}

test('E114 · a long title is read whole while it is edited at the right, and Enter adds no line', () => inNotebook(async ({ browser }) => {
  await openNotebook(browser);
  await openEntry(browser, 'Nora ya no cuenta barcas');
  const field = 'main .vv-side textarea.entry-title-field';
  await editInput(browser, field, 'Nora ya no cuenta las barcas amarradas en el muelle cuando espera a Iris por la tarde');
  const seen = () => browser.execute((field) => {
    const box = document.querySelector(field);
    return { label: box.getAttribute('aria-label'), value: box.value, lines: Math.round(box.clientHeight / 20), cut: box.scrollHeight > box.clientHeight || box.scrollWidth > box.clientWidth };
  }, field);
  await pressKey(browser, 'Enter');
  const now = await seen();
  assert.equal(now.label, 'Título');
  assert.ok(!now.cut && now.lines > 1, JSON.stringify(now));
  assert.ok(!now.value.includes('\n'), now.value);
}));
