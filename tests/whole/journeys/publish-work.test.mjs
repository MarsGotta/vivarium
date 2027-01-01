// A work that comes out together (P27; E154, E156, E157; boards LibrePublicar and PublicarEstados), in the built app: each
// text is approved, and «Publicar la obra…» saves the whole of it, records that it was published and says what changed.
import assert from 'node:assert/strict';
import { mkdirSync, mkdtempSync, readFileSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { test } from 'node:test';
import { launchApp } from '../support/app.mjs';
import { showText } from '../support/document-views.mjs';
import { git, makeSpace, removeSpace, text } from '../support/space.mjs';
import { eventually, openBranch, openWork, page } from '../support/ui.mjs';
import { chooseRow, chooseVersionsTab, panelRows } from '../support/versions.mjs';

const POEM = 'orillas/branches/la-orilla.md';
const NOW = '2026-03-03T10:00:00+01:00';

async function start(t) {
  const space = makeSpace({ additions: [['space-additions/orillas', 'orillas']] });
  writeFileSync(path.join(space, POEM), `${text(space, POEM).trimEnd()}\n\n<!-- vivarium: only-me -->\nPreguntar a Iris.\n`);
  writeFileSync(path.join(space, 'orillas/outline.md'), '---\ntype: Outline\n---\n\n# Índice\n');
  git(space, 'add', '-A');
  git(space, 'commit', '-qm', 'Orillas');
  const out = mkdtempSync(path.join(tmpdir(), 'vivarium-book-'));
  t.after(() => removeSpace(space));
  t.after(() => removeSpace(out));
  const app = await launchApp(space, { env: { VIVARIUM_DEBUG_NOW: NOW, VIVARIUM_DEBUG_PICK_OUTPUTS: out } });
  t.after(() => app.close());
  await openWork(app.browser, 'Orillas');
  await openBranch(app.browser, 'La orilla');
  return { space, out, browser: app.browser };
}

const shown = (browser, words) => eventually(() => page(browser, 'find', words, null), (hits) => hits.length > 0, { message: words });
const press = async (browser, words) => {
  await shown(browser, words);
  await page(browser, 'click', words, null);
};
const dialog = (browser) => browser.execute(() => document.querySelector('vv-book-dialog')?.textContent.replace(/\s+/g, ' ').trim() ?? null);
const said = (browser, words) => eventually(() => dialog(browser), (now) => now?.includes(words), { timeout: 12_000, message: `the dialog says ${words}` });

async function openBook(browser) {
  await press(browser, 'Más acciones del ciclo');
  await press(browser, 'Publicar la obra…');
}

test('E154 · E156 · E157 · a poem is approved and never marked as published alone; the work goes out whole, and what changes after is said', async (t) => {
  const { space, out, browser } = await start(t);
  assert.equal((await page(browser, 'find', 'Marcar como publicada', null)).length, 0);
  await press(browser, 'Aprobar el poema');
  await eventually(() => text(space, POEM), (now) => now.includes('status: approved'), { timeout: 12_000, message: 'the poem is approved' });
  await eventually(() => browser.execute(() => document.querySelector('vv-cycle-close') !== null), Boolean, { message: 'the close of the cycle opens' });
  await openBranch(browser, 'La orilla');

  await openBook(browser);
  await said(browser, '1 de 2 poemas aprobados');
  assert.ok((await dialog(browser)).includes('1 bloque «Solo para mí»'));
  await press(browser, 'Guardar en HTML y PDF…');
  await said(browser, 'HTML y PDF guardados');
  const html = readFileSync(path.join(out, 'orillas.html'), 'utf8');
  assert.ok(readFileSync(path.join(out, 'orillas.pdf')).subarray(0, 8).toString() === '%PDF-1.4');
  assert.ok(html.includes('<h1>Orillas</h1>') && html.includes('href="#t0"') && !html.includes('Preguntar a Iris'), html);
  await press(browser, 'Marcar como publicada');
  await said(browser, 'Publicada el martes 3 de marzo');
  await press(browser, 'Cancelar');

  // An approved text is locked in the editor: the change comes from outside, as from another program.
  writeFileSync(path.join(space, POEM), text(space, POEM).replace('Sola.', 'Sola otra vez.'));
  await openBook(browser);
  await said(browser, 'Has cambiado 1 poema desde entonces');
  assert.ok((await dialog(browser)).includes('Publicar otra vez…'));
  await press(browser, 'Cancelar');

  // The order of the work says it too, and shows what is different without leaving it.
  await page(browser, 'click', 'Índice', 'navigator');
  await showText(browser);
  const since = () => browser.execute(() => document.querySelector('vv-outline-since')?.textContent.replace(/\s+/g, ' ').trim() ?? '');
  await eventually(since, (now) => now.includes('Has cambiado 1 poema desde entonces') && now.includes('La orilla'), { timeout: 12_000, message: 'the outline says what changed' });
  await press(browser, 'Ver qué cambió');
  const added = () => browser.execute(() => [...document.querySelectorAll('vv-outline-since vv-outside-passages .vv-add')].map((piece) => piece.textContent).join(' '));
  await eventually(added, (now) => now.includes('otra vez'), { timeout: 12_000, message: 'the added words are marked' });

  // The version of that day is read whole.
  await openBranch(browser, 'La orilla');
  await chooseVersionsTab(browser);
  // The list says the day as it says days, by the clock of the app: it was published on the day this app is at.
  const published = (row) => row.primary === 'Publicada hoy';
  const rows = await eventually(() => panelRows(browser), (found) => found.some(published), { message: 'the versions of the poem' });
  await chooseRow(browser, rows.find(published).primary);
  await eventually(() => page(browser, 'shownText', 'editor'), (now) => now?.includes('Sola.') && !now.includes('otra vez'), { timeout: 12_000, message: 'the published version is read' });
  // The mark of a block that is only for her is Vivarium's word, not one of the text.
  assert.equal(await browser.execute(() => document.querySelector('vv-version-prose').textContent.includes('<!--')), false);
});

test('E156 · a record of the publication that cannot be read is said, and so is why the work was not marked', async (t) => {
  const { space, browser } = await start(t);
  const record = 'orillas/.vivarium/publication.json';
  mkdirSync(path.dirname(path.join(space, record)), { recursive: true });
  writeFileSync(path.join(space, record), '{"day":');
  await openBook(browser);
  await said(browser, 'No se ha podido leer la última publicación.');
  await press(browser, 'Guardar en HTML y PDF…');
  await said(browser, 'HTML y PDF guardados');
  await press(browser, 'Marcar como publicada');
  await said(browser, 'No se ha podido leer la última publicación. No se ha marcado como publicada.');
  assert.ok((await dialog(browser)).includes('HTML y PDF guardados'), 'what was saved is still said');
  assert.equal(text(space, record), '{"day":');
});
