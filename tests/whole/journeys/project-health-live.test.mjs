// gdd:project-health-live-1, project-health-live-2, project-health-live-3, project-health-live-4, project-health-live-5, project-health-live-6, project-health-live-7, project-health-live-8
// Owner decision of 2026-12-11: the live checks and the fix buttons that Ajustes draws belong to v1.
import assert from 'node:assert/strict';
import { chmodSync, existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { launchApp } from '../support/app.mjs';
import { dictationApp, makePartSpace, modelFolder, serveModel } from '../support/dictation.mjs';
import { fakeClaude } from '../support/claude-review.mjs';
import { mentionSpace, openMentionApp } from '../support/mentions.mjs';
import { DUPLICATE, MALFORMED, TONE, metricsFixture, openHealth as openPopover, openMetrics } from '../support/metrics.mjs';
import { PART_2 } from '../support/paths.mjs';
import { chooseFromRootMenu } from '../support/root-actions.mjs';
import { installCodex } from '../support/settings.mjs';
import { git, removeSpace, snapshot, snapshotDiff, splitBranch, text } from '../support/space.mjs';
import { backToEditor, chooseFromSpaceMenu, eventually, page, pageOnce } from '../support/ui.mjs';

const health = (browser) => browser.execute(() => document.querySelector('vv-health-settings')?.innerText.replace(/\s+/g, ' ').trim() ?? '');
/** Brings a button of the health into view: the one list of the tasks (P15) comes first, so the author scrolls down to it. */
const reveal = (browser, label) => browser.execute((text) => [...document.querySelectorAll('vv-health-settings ki-button')]
  .find((button) => button.textContent.trim() === text)?.scrollIntoView({ block: 'center' }), label);
/** Presses a button of the health as the author does: scrolled to first, and again if the list moved under it while the
 *  trees were still being read. */
const press = (browser, label) => eventually(async () => {
  await reveal(browser, label);
  return pageOnce(browser, 'click', label).then(() => true, () => false);
}, Boolean, { message: `«${label}» pressed` });
const barHealth = (browser) => browser.execute(() => document.querySelector('footer button[aria-expanded]')?.textContent.trim() ?? '');

/** Opens Settings from the open work, on «Modelos y salud», and returns the handle of the work's window. */
async function openHealth(browser) {
  const main = await browser.getWindowHandle();
  await chooseFromSpaceMenu(browser, 'Ajustes');
  await eventually(() => browser.getWindowHandles(), (handles) => handles.includes('settings'));
  await browser.switchToWindow('settings');
  await eventually(() => page(browser, 'find', 'Modelos y salud'), (hits) => hits.length > 0);
  await page(browser, 'click', 'Modelos y salud');
  await eventually(() => health(browser), (shown) => shown.includes('Conexiones'), { message: 'the health list' });
  return main;
}

test('project-health-live-1 · a connection that stopped answering is a finding with the way back', async (t) => {
  const { browser, fake } = await metricsFixture(t, { state: 'outdated' });
  await eventually(() => barHealth(browser), (shown) => shown === 'Salud: revisar');
  const dot = await barHealth(browser);
  const main = await openHealth(browser);
  await eventually(() => health(browser), (shown) => shown.includes('Claude Code está desactualizado'), { message: 'the finding' });
  assert.match(await health(browser), /Claude Code está desactualizado Vuelve a conectar desde Conexiones\./);
  assert.ok(!/Conexiones Claude Code responde/.test(await health(browser)), 'the row that says all is well is not there');
  assert.equal(fake.saw('pid'), false);
  await press(browser, 'Volver a conectar');
  await eventually(() => browser.execute(() => document.querySelector('vv-connections-settings')?.innerText ?? ''), (shown) => shown.includes('Claude'), { message: 'the Conexiones section' });
  await browser.switchToWindow(main);
  // The bottom bar names no count: the dot is still there while something asks to be put right.
  await eventually(() => barHealth(browser), (shown) => shown === dot, { message: 'the bottom bar' });
});

test('project-health-live-2 · everything in order is drawn as Ajustes draws it', async (t) => {
  const { browser, fake } = await metricsFixture(t, { codex: 'connected' });
  await openHealth(browser);
  await eventually(() => health(browser), (shown) => shown.includes('Claude Code responde · Codex con permiso vigente'), { message: 'both answering' });
  const shown = await health(browser);
  // REVISION2 S2, S65: plain words, one status per item (the dictation row says nothing of the index).
  for (const row of ['Raíces bien formadas Todas se leen bien.', 'Conexiones Claude Code responde · Codex con permiso vigente.', 'Dictado Modelo']) {
    assert.ok(shown.includes(row), row);
  }
  assert.equal(fake.saw('claude-run'), false);
});

test('project-health-live-6 · a work document that is gone comes back from the versions', async (t) => {
  const { browser, space } = await metricsFixture(t);
  const tone = path.join(space, TONE);
  const original = readFileSync(tone);
  git(space, 'add', '-A');
  git(space, 'commit', '-qm', 'Keep the tone');
  rmSync(tone);
  await openHealth(browser);
  await eventually(() => health(browser), (shown) => shown.includes('Falta un documento'), { message: 'the missing file' });
  await press(browser, 'Recuperar de una versión');
  await eventually(() => (existsSync(tone) ? readFileSync(tone) : null), (bytes) => bytes?.equals(original), { message: 'the file back' });
  await eventually(() => health(browser), (shown) => !shown.includes('Falta un documento'), { message: 'the row to leave' });
});

test('project-health-live-5 · a repeated alias stays in the root the author chooses', async (t) => {
  const { browser, space } = await metricsFixture(t, { problems: true });
  const iris = path.join(space, DUPLICATE);
  const before = readFileSync(iris, 'utf8');
  await openHealth(browser);
  await eventually(() => health(browser), (shown) => shown.includes('Alias repetido'), { message: 'the repeated alias' });
  await press(browser, 'Elegir');
  const choices = await eventually(() => browser.execute(() => [...document.querySelectorAll('vv-health-settings ki-list-item ki-button')]
    .map((button) => button.textContent.trim()).filter((label) => label.startsWith('Dejarlo en'))),
  (labels) => labels.length > 0, { message: 'the roots to keep it in' });
  assert.equal(choices.length, 2);
  const keep = choices.find((label) => !label.includes('Iris'));
  assert.ok(keep, choices.join(' | '));
  await press(browser, keep);
  await eventually(() => readFileSync(iris, 'utf8'), (source) => !source.includes('NORA'), { message: 'the alias to leave the other root' });
  assert.equal(readFileSync(iris, 'utf8'), before.replace('\n  - NORA', ''), 'only the alias entry changed');
  await eventually(() => health(browser), (shown) => !shown.includes('Alias repetido'), { message: 'the row to leave' });
});

test('project-health-live-4 · an index row made from text that has changed is rebuilt from the files', async (t) => {
  const { browser, space } = await metricsFixture(t);
  const cache = path.join(space, 'tidewater/.vivarium/index.sqlite');
  await openMetrics(browser);
  // The cards come once every part is read: a change made before that would be in the index already.
  await eventually(() => browser.execute(() => Boolean(document.querySelector('vv-metrics-story'))), Boolean, { message: 'the metrics of every part' });
  assert.ok(existsSync(cache), 'the index is written');
  await backToEditor(browser);
  // The author changes a branch with another program: what the index kept of it is out of date.
  const part = splitBranch(Buffer.from(text(space, PART_2)));
  writeFileSync(path.join(space, PART_2), `${part.frontMatter}\n—Corre, corre, corre.\n\nLa marea subió.\n`);
  await openHealth(browser);
  await eventually(() => health(browser), (shown) => shown.includes('Vivarium tiene que volver a leer «Tidewater» para poner al día las menciones y el mapa; tu texto no cambia.'), { message: 'the stale index', timeout: 20_000 });
  const before = snapshot(space);
  await press(browser, 'Volver a leer');
  await eventually(() => health(browser), (shown) => !shown.includes('volver a leer'), { message: 'the row to leave', timeout: 20_000 });
  const changed = snapshotDiff(before, snapshot(space)).split('\n').filter(Boolean);
  assert.ok(changed.every((line) => line.includes('.vivarium')), changed.join('\n'));
});

test('project-health-live-3 · a dictation download that stopped is a finding whose «Descargar» resumes it', async (t) => {
  const { openSettings } = await import('../support/appearance.mjs');
  const { waitForLibrary } = await import('../support/ui.mjs');
  const server = await serveModel();
  const model = modelFolder(server.manifest());
  // The first bytes of the encoder, as a download that was cut would hold them.
  const head = Buffer.from(await (await fetch(server.manifest().files[0].url, { headers: { range: 'bytes=0-999' } })).arrayBuffer());
  writeFileSync(path.join(model.folder, 'encoder.int8.onnx.part'), head.subarray(0, 1000));
  const asked = server.requests.length;
  const space = makePartSpace();
  const app = await dictationApp(space, model);
  t.after(async () => { await app.close(); await server.close(); model.remove(); removeSpace(space); });
  const { browser } = app;
  await waitForLibrary(browser);
  await openSettings(browser, 'Apariencia');
  await page(browser, 'click', 'Modelos y salud');
  await eventually(() => health(browser), (shown) => shown.includes('La descarga del modelo de dictado se cortó'), { message: 'the stopped download' });
  assert.equal(server.requests.length, asked, 'nothing was downloaded until asked');
  await press(browser, 'Descargar');
  await eventually(() => health(browser), (shown) => shown.includes('Modelo descargado') && !shown.includes('se cortó'), { message: 'the download to finish', timeout: 30_000 });
  assert.equal(server.requests.filter(({ name }) => name === 'encoder.int8.onnx').at(-1).range, 'bytes=1000-', 'it continued from the bytes it held');
});

test('project-health-live-7 · the status bar and Ajustes say the same items of the tree, in plain words', async (t) => {
  const { browser, space } = await metricsFixture(t, { problems: true });
  writeFileSync(path.join(space, 'tidewater/branches/ep3-harvest-festival/notes.md'), '---\ntype: Reference\ntitle: Notas de la cala\n---\n\nVer [nada](nada.md).\n');
  await openPopover(browser);
  const popover = await eventually(() => browser.execute(() => document.querySelector('footer [role=region]')?.innerText ?? ''),
    (shown) => shown.includes('Notas de la cala'), { message: 'the notes in the popover', timeout: 20_000 });
  const lines = popover.split('\n').map((line) => line.trim()).filter((line) => line.endsWith('.') && !line.startsWith('Los enlaces dentro'));
  assert.ok(lines.length >= 4, popover);
  await openHealth(browser);
  const items = await eventually(() => browser.execute(() => [...document.querySelectorAll('vv-health-settings ki-list-item')]
    .filter((row) => row.textContent.includes('«Tidewater»')).map((row) => row.querySelector('[slot="secondary"]')?.textContent.trim())),
  (found) => found.length >= lines.length, { message: 'the items of the tree in Ajustes' });
  assert.deepEqual([...items].sort(), [...lines].sort(), 'the same items, said the same');
  for (const line of items) {
    assert.ok(line.endsWith('.'), line);
    assert.doesNotMatch(line, /\.md\b|\w\/\w|\.\.\//, 'no path and no file name');
  }
  assert.ok(items.some((line) => /«NORA» es alias de .+ y de .+\./i.test(line)), items.join(' | '));
  assert.ok(items.includes('«Notas de la cala» tiene un enlace que no lleva a ningún sitio.'), items.join(' | '));
  // The notes are not a branch the editor can show: in both places their button shows them in the Finder.
  assert.match(popover, /«Notas de la cala» tiene un enlace que no lleva a ningún sitio\.\s*Mostrar en el Finder/);
  const notes = await browser.execute(() => [...document.querySelectorAll('vv-health-settings ki-list-item')]
    .find((row) => row.textContent.includes('Notas de la cala'))?.querySelector('ki-button')?.textContent.trim());
  assert.equal(notes, 'Mostrar en el Finder');
});

test('project-health-live-8 · an alias that is part of other names is said in plain words, and «Elegir» drops it from its root', async (t) => {
  const { browser, space } = await metricsFixture(t);
  const house = path.join(space, 'tidewater/roots/places/casa-calloway.md');
  writeFileSync(house, '---\ntype: Place\ntitle: Casa de los Calloway\nx-vivarium-alias:\n  - Calloway\n---\n');
  await openHealth(browser);
  const line = '«Calloway» es alias de Casa de los Calloway y parte del nombre de Iris Calloway.';
  await eventually(() => health(browser), (shown) => shown.includes(line), { message: 'the alias that is part of a name', timeout: 20_000 });
  await press(browser, 'Elegir');
  await press(browser, 'Quitarlo de Casa de los Calloway');
  await eventually(() => readFileSync(house, 'utf8'), (source) => !source.includes('- Calloway'), { message: 'the alias out of the house' });
  await eventually(() => health(browser), (shown) => !shown.includes(line), { message: 'the row to leave' });
});

test('project-health-live-9 · what she chooses in Salud and cannot be done is said there', async (t) => {
  const { browser, space } = await metricsFixture(t, { problems: true });
  const work = path.join(space, path.dirname(TONE));
  await openPopover(browser);
  const popover = () => browser.execute(() => document.querySelector('footer [role=region]')?.innerText.replace(/\s+/g, ' ') ?? '');
  chmodSync(work, 0o555);
  try {
    await eventually(() => browser.execute(() => {
      const button = [...document.querySelectorAll('footer [role=region] ki-button')].find((item) => item.textContent.trim() === 'Recuperar de una versión');
      button?.click();
      return Boolean(button);
    }), Boolean, { message: '«Recuperar» in the popover' });
    await eventually(popover, (shown) => shown.includes('No se ha podido arreglar. Nada ha cambiado.'), { message: 'the line that says it' });
  } finally {
    chmodSync(work, 0o755);
  }
  assert.ok(!existsSync(path.join(space, TONE)));
});

test('project-health-live-10 · a root that Salud wrote is deleted from the list without being refused', async (t) => {
  const { browser, space } = await metricsFixture(t, { problems: true });
  const iris = path.join(space, DUPLICATE);
  await page(browser, 'click', 'Raíces', 'navigator');
  await openPopover(browser);
  for (const label of ['Elegir', 'Dejarlo en Nora Vance']) {
    await eventually(() => browser.execute((wanted) => {
      const button = [...document.querySelectorAll('footer [role=region] ki-button')].find((item) => item.textContent.trim() === wanted);
      button?.click();
      return Boolean(button);
    }, label), Boolean, { message: `«${label}» in the popover` });
  }
  await eventually(() => readFileSync(iris, 'utf8'), (source) => !source.includes('- NORA'), { message: 'the alias out of Iris' });
  await browser.execute(() => document.querySelector('footer [popover]').hidePopover());
  await chooseFromRootMenu(browser, 'Iris Calloway', 'Eliminar…');
  await eventually(() => page(browser, 'find', 'Eliminar', 'dialog'), (hits) => hits.length > 0, { message: 'the question' });
  await page(browser, 'click', 'Eliminar', 'dialog');
  await eventually(() => existsSync(iris), (there) => !there, { message: 'the root deleted at the first try', timeout: 10_000 });
});

test('«Abrir» on a finding of a root brings the work’s window to that root', async (t) => {
  const { browser, space } = await metricsFixture(t);
  const compass = 'tidewater/roots/objects/compass.md';
  // A link by reference is one the health cannot rewrite, so its finding offers the root itself.
  writeFileSync(path.join(space, compass), text(space, compass) + '\nEra de [Alguien][falta].\n\n[falta]: no-existe.md\n');
  const main = await openHealth(browser);
  await press(browser, 'Abrir');
  await browser.switchToWindow(main);
  await eventually(() => browser.execute(() => document.querySelector('vv-root-head')?.innerText ?? ''), (shown) => shown.includes('La brújula'), { message: 'the root of the finding' });
});
