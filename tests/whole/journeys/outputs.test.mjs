// gdd:outputs-1 … outputs-8 — The HTML to paste where the work is published and the PDF for the phone, from the saved text, written to a
// folder the author chose and never inside the prose.
import assert from 'node:assert/strict';
import { existsSync, mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { test } from 'node:test';
import { launchApp } from '../support/app.mjs';
import { openPart } from '../support/appearance.mjs';
import { saveClipboard } from '../support/pasteboard.mjs';
import { PART_2 } from '../support/paths.mjs';
import { DECISIONS, NOW, decisions, makeStateSpace } from '../support/publication.mjs';
import { openDialogFromTitleBar } from '../support/publish.mjs';
import { bytes, removeSpace, snapshot, snapshotDiff } from '../support/space.mjs';
import { eventually, page } from '../support/ui.mjs';
import { slow } from '../support/waits.mjs';
import { PART_1_ID, chooseFromBranchMenu, openBranchMenu } from '../support/workspace-shell.mjs';

const MARKED = (buffer) => Buffer.from(buffer.toString().replace(/\n---\r?\n\r?\n/, (m) => `${m}# Parte II\n\n`)
  .trimEnd() + '\n\n* * *\n<!-- scene: 7f3a -->\n\n<!-- nota: revisar -->\n\n> Nota: cambiar el nombre\n\nFin del **día**.\n');

async function launch(t, { folder = true, env: extra = {} } = {}) {
  const space = makeStateSpace();
  writeFileSync(path.join(space, PART_2), MARKED(bytes(space, PART_2)));
  const out = mkdtempSync(path.join(tmpdir(), 'vivarium-outputs-'));
  t.after(() => removeSpace(space));
  t.after(() => removeSpace(out));
  const env = { ...extra, VIVARIUM_DEBUG_NOW: NOW, ...(folder ? { VIVARIUM_DEBUG_PICK_OUTPUTS: out } : {}) };
  const app = await launchApp(space, { env });
  t.after(() => app.close());
  return { space, out, browser: app.browser };
}

async function save(browser) {
  await openDialogFromTitleBar(browser);
  await page(browser, 'click', SAVE, 'topDialog');
  return said(browser, SAVED);
}

const SAVE = 'Guardar en HTML y PDF…';
const SAVED = 'HTML y PDF guardados';

const said = (browser, words) =>
  eventually(() => page(browser, 'shownWords', 'topDialog'), (shown) => shown.includes(words), { message: words, timeout: 20_000 });

test('outputs-1 to outputs-5 · both files hold the prose only, land in the chosen folder and change nothing of the space', async (t) => {
  const { space, out, browser } = await launch(t);
  await openPart(browser);
  const before = snapshot(space);
  await save(browser);
  const files = readdirSync(out).sort();
  assert.deepEqual(files, ['ep3-harvest-festival-ch-05-iris-part-2.html', 'ep3-harvest-festival-ch-05-iris-part-2.pdf']);
  const html = readFileSync(path.join(out, files[0]), 'utf8');
  assert.match(html, /<p>/);
  assert.match(html, /<strong>día<\/strong>/);
  // The author, 29 December 2026: a change of scene is «***», which the sites keep, and not a line.
  assert.match(html, /<p style="text-align: ?center;?">\*\*\*<\/p>/);
  assert.doesNotMatch(html, /<hr/);
  for (const forbidden of ['Parte II', 'scene', 'nota', 'Nota', 'status:', '<!--', '<h1']) assert.ok(!html.includes(forbidden), `the HTML holds "${forbidden}"`);
  const pdf = readFileSync(path.join(out, files[1]));
  assert.ok(pdf.subarray(0, 8).toString() === '%PDF-1.4' && pdf.toString('latin1').trimEnd().endsWith('%%EOF'));
  assert.ok(!pdf.toString('latin1').includes('scene'));
  const diff = snapshotDiff(before, snapshot(space)).split('\n').filter(Boolean);
  assert.ok(diff.every((line) => line.includes('.vivarium/')), `only the work's own log changes: ${diff.join(', ')}`);
  const entries = decisions(space).filter((line) => line.kind === 'outputs');
  assert.equal(entries.length, 1);
  assert.deepEqual(entries[0].files, files);
  const first = readFileSync(path.join(out, files[1]));
  await page(browser, 'click', SAVE, 'topDialog');
  await eventually(() => decisions(space), (log) => log.filter((line) => line.kind === 'outputs').length === 2, { message: 'second run' });
  assert.deepEqual(readFileSync(path.join(out, files[1])), first, 'the same text gives the same bytes');
  assert.deepEqual(readdirSync(out).sort(), files);
});

test('E75 · saving right after copying turns only its own button; the others of the dialog wait for it', async (t) => {
  const restore = await saveClipboard();
  t.after(restore);
  const { browser } = await launch(t);
  await openPart(browser);
  await openDialogFromTitleBar(browser);
  await slow(browser, 'write_outputs', 1500);
  await page(browser, 'click', 'Copiar el texto para publicar', 'topDialog');
  await said(browser, 'Copiado');
  await page(browser, 'click', SAVE, 'topDialog');
  const buttons = await eventually(() => browser.execute(() => ['vv-action-button', 'vv-outputs-save'].map((host) => {
    const button = document.querySelector(`vv-publish-dialog ${host} ki-button`);
    return { turns: button.loading === true, off: button.disabled === true };
  })), ([, save]) => save.turns, { message: 'the saving under way', interval: 50 });
  assert.deepEqual(buttons, [{ turns: false, off: true }, { turns: true, off: false }]);
  await said(browser, SAVED);
});

test('outputs-7 · the branch menu opens the outputs dialog of a published part and saves from it', async (t) => {
  const { out, browser } = await launch(t);
  await openPart(browser);
  await openBranchMenu(browser, PART_1_ID);
  await chooseFromBranchMenu(browser, 'outputs');
  await eventually(() => page(browser, 'shownWords', 'topDialog'), (words) => words.includes(SAVE) && !words.includes('Elegir carpeta…'), { message: 'the outputs dialog' });
  await page(browser, 'click', SAVE, 'topDialog');
  await eventually(() => readdirSync(out), (files) => files.length === 2, { message: 'the two files', timeout: 20_000 });
  assert.ok(readdirSync(out).every((file) => file.includes('part-1')));
});

test('outputs-8 · a file that could not be saved is named, the other stays, and «Volver a intentarlo» saves it; the notice shows them in the Finder', async (t) => {
  const log = path.join(mkdtempSync(path.join(tmpdir(), 'vivarium-opener-')), 'opened');
  t.after(() => removeSpace(path.dirname(log)));
  const { out, browser } = await launch(t, { env: { VIVARIUM_DEBUG_OPENER_LOG: log } });
  const theirs = path.join(out, 'ep3-harvest-festival-ch-05-iris-part-2.pdf');
  writeFileSync(theirs, 'un archivo que Vivarium no ha hecho');
  await openPart(browser);
  await openDialogFromTitleBar(browser);
  await page(browser, 'click', SAVE, 'topDialog');
  await said(browser, 'No se ha podido guardar el PDF. El HTML está guardado.');
  assert.equal(readFileSync(theirs, 'utf8'), 'un archivo que Vivarium no ha hecho', 'never replaced');
  assert.equal(readdirSync(out).length, 2);
  rmSync(theirs);
  await page(browser, 'click', 'Volver a intentarlo', 'topDialog');
  await said(browser, SAVED);
  assert.ok(readFileSync(theirs).subarray(0, 8).toString() === '%PDF-1.4');
  await page(browser, 'click', 'Mostrar en el Finder', 'topDialog');
  const opened = await eventually(() => (existsSync(log) ? readFileSync(log, 'utf8') : ''), Boolean, { message: 'the Finder asked' });
  assert.match(opened, /^reveal\t.*part-2\.html\n$/);
});
