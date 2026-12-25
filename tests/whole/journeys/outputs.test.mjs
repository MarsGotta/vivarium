// gdd:outputs-1 … outputs-7 — The HTML to paste where the work is published and the PDF for the phone, from the saved text, written to a
// folder the author chose and never inside the prose.
import assert from 'node:assert/strict';
import { mkdtempSync, readFileSync, readdirSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { test } from 'node:test';
import { launchApp } from '../support/app.mjs';
import { openPart } from '../support/appearance.mjs';
import { PART_2 } from '../support/paths.mjs';
import { DECISIONS, NOW, decisions, makeStateSpace } from '../support/publication.mjs';
import { openDialogFromTitleBar } from '../support/publish.mjs';
import { bytes, removeSpace, snapshot, snapshotDiff } from '../support/space.mjs';
import { eventually, page } from '../support/ui.mjs';
import { PART_1_ID, chooseFromBranchMenu, openBranchMenu } from '../support/workspace-shell.mjs';

const MARKED = (buffer) => Buffer.from(buffer.toString().replace(/\n---\r?\n\r?\n/, (m) => `${m}# Parte II\n\n`)
  .trimEnd() + '\n\n* * *\n<!-- scene: 7f3a -->\n\n<!-- nota: revisar -->\n\n> Nota: cambiar el nombre\n\nFin del **día**.\n');

async function launch(t, { folder = true } = {}) {
  const space = makeStateSpace();
  writeFileSync(path.join(space, PART_2), MARKED(bytes(space, PART_2)));
  const out = mkdtempSync(path.join(tmpdir(), 'vivarium-outputs-'));
  t.after(() => removeSpace(space));
  t.after(() => removeSpace(out));
  const env = { VIVARIUM_DEBUG_NOW: NOW, ...(folder ? { VIVARIUM_DEBUG_PICK_OUTPUTS: out } : {}) };
  const app = await launchApp(space, { env });
  t.after(() => app.close());
  return { space, out, browser: app.browser };
}

async function save(browser) {
  await openDialogFromTitleBar(browser);
  await page(browser, 'click', 'Guardar HTML y PDF…', 'topDialog');
  return eventually(() => page(browser, 'shownWords', 'topDialog'), (words) => words.some((word) => /^Guardados /.test(word)), { message: 'the notice', timeout: 20_000 });
}

test('outputs-1 to outputs-5 · both files hold the prose only, land in the chosen folder and change nothing of the space', async (t) => {
  const { space, out, browser } = await launch(t);
  await openPart(browser);
  const before = snapshot(space);
  const words = await save(browser);
  assert.ok(words.some((word) => /ep3-harvest-festival-ch-05-iris-part-2\.html y .*\.pdf en /.test(word)), words.join(' | '));
  const files = readdirSync(out).sort();
  assert.deepEqual(files, ['ep3-harvest-festival-ch-05-iris-part-2.html', 'ep3-harvest-festival-ch-05-iris-part-2.pdf']);
  const html = readFileSync(path.join(out, files[0]), 'utf8');
  assert.match(html, /<p>/);
  assert.match(html, /<strong>día<\/strong>/);
  assert.match(html, /<hr>/);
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
  await page(browser, 'click', 'Guardar HTML y PDF…', 'topDialog');
  await eventually(() => decisions(space), (log) => log.filter((line) => line.kind === 'outputs').length === 2, { message: 'second run' });
  assert.deepEqual(readFileSync(path.join(out, files[1])), first, 'the same text gives the same bytes');
  assert.deepEqual(readdirSync(out).sort(), files);
});

test('outputs-7 · the branch menu opens the outputs dialog of a published part and saves from it', async (t) => {
  const { out, browser } = await launch(t);
  await openPart(browser);
  await openBranchMenu(browser, PART_1_ID);
  await chooseFromBranchMenu(browser, 'outputs');
  await eventually(() => page(browser, 'shownWords', 'topDialog'), (words) => words.includes('Elegir carpeta…') && words.includes('Guardar HTML y PDF…'), { message: 'the outputs dialog' });
  await page(browser, 'click', 'Guardar HTML y PDF…', 'topDialog');
  await eventually(() => readdirSync(out), (files) => files.length === 2, { message: 'the two files', timeout: 20_000 });
  assert.ok(readdirSync(out).every((file) => file.includes('part-1')));
});
