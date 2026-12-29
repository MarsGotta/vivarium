// On 24 December 2026 «Revisar» and «Comprobar» became one (documento.md, P8): each reading of the panel is a run of
// its own, «Historia» with the model of Consistencia and «Escritura» with the model of «Revisar».
// gdd:settings-1, settings-2, settings-3, settings-4, settings-5, settings-6, settings-10, settings-11
import { sendChat } from '../support/chat.mjs';
import assert from 'node:assert/strict';
import { chmodSync, existsSync, mkdirSync, mkdtempSync, readFileSync, realpathSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { test } from 'node:test';
import { launchApp } from '../support/app.mjs';
import { openPart, SETTINGS_FILE } from '../support/appearance.mjs';
import { bytes } from '../support/space.mjs';
import { fakeClaude, goToReview, pressRead, QUOTE, startReview, waitForNotice, waitForRead, waitForText } from '../support/claude-review.mjs';
import { PART_2 } from '../support/paths.mjs';
import { commentHighlights, LEAVES, makeReviewSpace, openComments } from '../support/review-comments.mjs';
import {
  TASKS, chooseModel, editorText, installCodex, loadedModels, openSection, press, savedSettings, sections, windowZoom, zoomShown, zoomTo,
} from '../support/settings.mjs';
import { makeSpace, removeSpace, snapshot, snapshotDiff, text } from '../support/space.mjs';
import { enterFocus, escape } from '../support/focus.mjs';
import { NOTES, openNotes, openRowOf } from '../support/notes.mjs';
import { ROOTS, openRoot } from '../support/roots.mjs';
import { closeWork, eventually, openBranch, openWork, page, waitForLibrary } from '../support/ui.mjs';

// P15 and «Una sola fuente» (13 December): «Modelos y salud» is the one place for the model of each task, kept in the space's
// agent settings that every run reads. presence-7: «Comprobar quién está» is one of its tasks.
const AGENT_FILE = '.vivarium/agent/settings.json';
const agentSettings = (space) => JSON.parse(readFileSync(path.join(space, AGENT_FILE), 'utf8'));
const CLAUDE = ['Claude', 'Opus', 'Sonnet', 'Haiku'];
/** What each task offers when Codex is not there: its default, then Claude and its models. */
const claudeOnly = (tasks) => tasks.map(({ task }) => [task.startsWith('Comprobar') || task === 'Tareas de fondo' ? 'Predeterminado (Haiku)' : 'Predeterminado (Claude)', ...CLAUDE]);

function seedSettings(space, settings) {
  const file = path.join(space, SETTINGS_FILE);
  mkdirSync(path.dirname(file), { recursive: true });
  writeFileSync(file, JSON.stringify(settings));
}

/** Back from «Revisar» to the tabs beside the part. */
const closeReview = (browser) => browser.execute(() => document.querySelector('vv-review-panel .close')?.click());

/** An app on a prepared review space with the fake Claude, and the fake Codex installed when the test says so. */
async function withApp({ codex = false, codexState = 'connected', proposals = [], review = 'success', settings, state }, run) {
  const space = makeReviewSpace();
  if (settings) seedSettings(space, settings);
  const claude = fakeClaude({ review, state });
  const fakeCodex = codex ? installCodex(claude, codexState, proposals) : null;
  let app;
  try {
    app = await launchApp(space, { env: claude.env });
    await run(app, space, claude, fakeCodex);
  } finally {
    await app?.close();
    claude.close();
    removeSpace(space);
  }
}

test('settings-1 · Settings lists every task with its default, and only what works', () => withApp({}, async ({ browser }) => {
  await waitForLibrary(browser);
  await openSection(browser, 'Modelos y salud', 'Qué modelo hace cada tarea');
  assert.deepEqual(await sections(browser), ['Conexiones', 'Modelos y salud', 'Voz', 'Skills', 'Memoria del equipo', 'Dictado', 'Ortografía', 'Tipos', 'Apariencia', 'Espacio de autoría']);
  // Owner decision of 2026-12-11: the Voz section holds «Pulir mi voz»; Modelos no longer repeats it (PropEstados cell 8).
  const tasks = await loadedModels(browser);
  assert.deepEqual(tasks.map(({ task }) => task), TASKS);
  assert.deepEqual(tasks.map(({ value }) => value), TASKS.map(() => ''), 'every task on its default, which is Claude');
  assert.deepEqual(tasks.map(({ options }) => options), claudeOnly(tasks));
  const shown = await browser.execute(() => document.body.textContent);
  assert.ok(!shown.includes('Codex'), 'Codex is not installed, so nothing is drawn for it');
  assert.ok(shown.includes('Salud del proyecto'), 'Salud del proyecto is drawn');
  assert.ok(!shown.includes('Pulir mi voz'), '«Pulir mi voz» lives only in Voz');
}));

test('settings-1 · Settings offers no Codex while Claude is not connected either', () => withApp({ state: 'signedOut' }, async ({ browser }) => {
  await waitForLibrary(browser);
  await openSection(browser, 'Modelos y salud', 'Qué modelo hace cada tarea');
  const tasks = await loadedModels(browser);
  assert.deepEqual(tasks.map(({ options }) => options), claudeOnly(tasks));
}));

test('settings-2 · with Codex connected consistency goes to it, and a choice is kept through the store', async () => {
  const space = makeReviewSpace();
  const claude = fakeClaude();
  installCodex(claude);
  const env = claude.env;
  let app;
  try {
    app = await launchApp(space, { env });
    const { browser } = app;
    await waitForLibrary(browser);
    await openSection(browser, 'Modelos y salud', 'Qué modelo hace cada tarea');
    const tasks = await loadedModels(browser);
    assert.deepEqual(tasks.map(({ value }) => value), TASKS.map(() => ''));
    assert.equal(tasks[3].options[0], 'Predeterminado (Codex)', 'the consistency goes to Codex by default');
    // Owner decision of 2026-12-24: Codex can do every task, the close and the migration too.
    assert.deepEqual(tasks.map(({ options }) => options.includes('Codex')), TASKS.map(() => true));

    const before = snapshot(space);
    await chooseModel(browser, 'Modelo de Revisar · Escritura y Corrección', 'Codex');
    await eventually(() => (existsSync(path.join(space, AGENT_FILE)) ? agentSettings(space) : {}), ({ models }) => models?.review?.model === 'codex', { message: 'the choice saved' });
    assert.deepEqual(agentSettings(space), { models: { review: { model: 'codex' } }, version: 1 });
    const changed = snapshotDiff(before, snapshot(space)).split('\n').filter((line) => !line.endsWith('/'));
    assert.deepEqual(changed, [`added ${AGENT_FILE}`], 'only the agent settings are written');
    await app.close();

    app = await launchApp(space, { env });
    await waitForLibrary(app.browser);
    await openSection(app.browser, 'Modelos y salud', 'Qué modelo hace cada tarea');
    assert.equal((await loadedModels(app.browser))[2].value, 'codex');
    await app.close();

    // Codex is no longer connected: the task falls back to Claude, and the file is left as it was.
    installCodex(claude, 'signedOut');
    app = await launchApp(space, { env });
    await waitForLibrary(app.browser);
    await openSection(app.browser, 'Modelos y salud', 'Qué modelo hace cada tarea');
    assert.equal((await loadedModels(app.browser))[2].value, 'claude');
    assert.deepEqual(agentSettings(space), { models: { review: { model: 'codex' } }, version: 1 });
  } finally {
    await app?.close();
    claude.close();
    removeSpace(space);
  }
});

test('settings-2 · the models the space kept before move to its agent settings once, and the runs keep them', () => withApp(
  { codex: true, settings: { models: { review: 'codex', presence: 'claude' }, text: { font: 'georgia', width: 'medium', size: 18 } } },
  async ({ browser }, space) => {
    await waitForLibrary(browser);
    await openSection(browser, 'Modelos y salud', 'Qué modelo hace cada tarea');
    const tasks = await loadedModels(browser);
    assert.equal(tasks[2].value, 'codex');
    assert.equal(tasks[6].value, 'claude');
    assert.deepEqual(agentSettings(space).models, { review: { model: 'codex' }, presence: { model: 'claude' } });
    assert.deepEqual(savedSettings(space), { text: { font: 'georgia', width: 'medium', size: 18 } }, 'the old key is gone, the rest stays');
  },
));

test('settings-3 · a review and a chat run with Claude when it is the model of their task', () => withApp(
  { settings: { models: { review: 'claude', chat: 'claude' } } },
  async ({ browser }, _space, claude) => {
    await openComments(browser);
    await startReview(browser);
    await waitForRead(browser);
    assert.ok(claude.saw('pid'), 'the review started Claude Code');
    claude.set('connected', 'chat-reply');
    await closeReview(browser);
    await page(browser, 'click', 'Chat', 'panel');
    await waitForText(browser, 'Nueva conversación', 'panel');
    await sendChat(browser, '¿Qué vio Theo?');
    await waitForText(browser, 'La campana marca la salida.', 'panel');
  },
));

test('settings-3 · a review whose model is Codex runs Codex, and a chat saved as Codex runs Codex too', () => withApp(
  { codex: true, settings: { models: { review: 'codex', chat: 'codex' } } },
  async ({ browser }, space, claude, codex) => {
    await openComments(browser);
    await startReview(browser);
    await eventually(() => codex.prompt(), Boolean, { message: 'the review ran with Codex' });
    assert.match(codex.prompt(), /Review these lenses in order/);
    assert.ok(!claude.saw('pid'), 'no Claude Code started for the review');
    await waitForRead(browser);
    await closeReview(browser);
    await page(browser, 'click', 'Chat', 'panel');
    await waitForText(browser, 'Nueva conversación', 'panel');
    await sendChat(browser, '¿Qué vio Theo?');
    await waitForText(browser, 'Codex ve la campana en la salida.', 'panel');
    assert.ok(codex.prompt().includes('¿Qué vio Theo?'), 'the chat ran with Codex, the model saved for it (owner decision of 2026-12-11)');
    assert.ok(!claude.saw('pid'), 'no Claude Code started');
  },
));

test('settings-3 · a review saved for Codex goes with Claude when Codex is not connected, as Settings shows, and says so once', async () => {
  for (const { codex, codexState } of [{ codex: false }, { codex: true, codexState: 'signedOut' }]) {
    await withApp({ codex, codexState, review: 'hold', settings: { models: { review: 'codex' } } }, async ({ browser }, _space, claude, fakeCodex) => {
      await openComments(browser);
      await goToReview(browser);
      // «Escritura» alone, the reading of the task saved for Codex.
      await browser.execute(() => document.querySelector('vv-review-readings ki-checkbox').shadowRoot.querySelector('input').click());
      await pressRead(browser);
      const notice = await waitForNotice(browser, 'Esta vez redacta y revisa el mismo modelo');
      assert.ok(notice.says.startsWith('Codex está desconectado, así que Escritura la lee Claude.'), notice.says);
      claude.resume();
      claude.finish();
      await waitForRead(browser);
      assert.ok(claude.saw('pid'), 'the review started Claude Code');
      assert.equal(fakeCodex?.prompt() ?? null, null, 'Codex was not asked');
      await closeWork(browser);
      await openSection(browser, 'Modelos y salud', 'Qué modelo hace cada tarea');
      const review = (await loadedModels(browser)).find(({ task }) => task === 'Revisar · Escritura y Corrección');
      assert.equal(review.value, 'claude', 'Settings shows Claude for the task, as the run did');
    });
  }
});

test('settings-4 · the text takes the chosen font, width and size at once, and keeps them', async () => {
  const space = makeReviewSpace();
  const original = bytes(space, PART_2);
  const marked = (browser) => browser.execute(() => [...document.querySelectorAll('[aria-pressed="true"]')].map((button) => button.textContent.trim()));
  // Since 29 December (the author's decision) the size zooms the whole window: at 110 % the page draws the text at its own 18 and
  // column, and the window's zoom makes them 20 points and a column that much wider.
  const georgia = (now) => now.family.includes('Georgia') && Math.abs(Number.parseFloat(now.size) * now.zoom - 20) < 0.05 && now.width === 'min(100%, clamp(680px, 85%, 1040px))';
  let app = await launchApp(space);
  try {
    const { browser } = app;
    await waitForLibrary(browser);
    await openSection(browser, 'Apariencia', 'Letra del texto');
    assert.deepEqual(await marked(browser), ['Como el sistema', 'Literata', 'Medio']);
    assert.equal(await zoomShown(browser), 100);
    await browser.switchToWindow('main');
    await openPart(browser);
    const text = await editorText(browser);
    assert.deepEqual({ ...text, family: text.family.includes('Literata') }, { family: true, size: '18px', width: 'min(100%, 640px)', zoom: 1 });

    await browser.switchToWindow('settings');
    await press(browser, 'Letra', 'Georgia');
    await press(browser, 'Ancho', 'Ancho');
    await zoomTo(browser, 110);
    await eventually(() => marked(browser), (items) => items.join() === 'Como el sistema,Georgia,Ancho', { message: 'the choice marked' });
    assert.equal(await zoomShown(browser), 110);
    await browser.switchToWindow('main');
    await eventually(() => editorText(browser), georgia, { message: 'the editor with the new text, without reopening the part' });
    assert.deepEqual(savedSettings(space).text, { font: 'georgia', width: 'wide', size: 20 });
    assert.deepEqual(bytes(space, PART_2), original);
  } finally {
    await app.close();
  }
  app = await launchApp(space);
  try {
    const { browser } = app;
    await openPart(browser);
    await eventually(() => editorText(browser), georgia, { message: 'the editor with the saved text' });
    await closeWork(browser);
    await openSection(browser, 'Apariencia', 'Letra del texto');
    assert.deepEqual(await marked(browser), ['Como el sistema', 'Georgia', 'Ancho']);
    assert.equal(await zoomShown(browser), 110);
  } finally {
    await app.close();
    removeSpace(space);
  }
});

/** The size of the text in each place the author reads and writes, and of what stands around it, as they are on screen. */
async function textSizes(browser) {
  const size = (selector) => eventually(() => browser.execute((at) => {
    const found = [...document.querySelectorAll(at)].find((one) => one.checkVisibility());
    return found ? Number.parseFloat(getComputedStyle(found).fontSize) : null;
  }, selector), (now) => now !== null, { timeout: 8000, message: `${selector} on screen` });
  await openBranch(browser, 'Parte (II)');
  // Not the panel: at 150 % a window of 1440 points has the room of one of 960, where it folds by itself.
  const around = { navigator: await size('vv-navigator .vv-row'), status: await size('vv-status-bar footer'), bar: await size('vv-title-bar header') };
  const read = { part: await size('vv-editor-pane .ProseMirror > p'), title: await size('vv-editor-pane vv-editable-title .title') };
  await enterFocus(browser);
  read.focus = await size('vv-editor-pane .ProseMirror > p');
  await escape(browser);
  await eventually(() => browser.execute(() => !document.querySelector('.focus-mode')), Boolean, { message: 'focus mode left' });
  await page(browser, 'click', 'Raíces', 'navigator');
  await openRoot(browser, 'Nora Vance');
  Object.assign(read, { root: await size('.root-prose .ProseMirror > p'), rootTitle: await size('vv-root-head .title, vv-root-head h1'), field: await size('vv-property-list .value'), label: await size('vv-property-list .name') });
  await openNotes(browser);
  await openRowOf(browser, 'Ideas sueltas');
  Object.assign(read, { note: await size('vv-note-view .ProseMirror > p'), noteTitle: await size('vv-note-view .title') });
  await page(browser, 'click', 'Ramas', 'navigator');
  const zoom = await windowZoom(browser);
  const shown = (sizes) => Object.fromEntries(Object.entries(sizes).map(([place, was]) => [place, was * zoom]));
  return { read: shown(read), around: shown(around) };
}

// Corrected on 29 December (the author's decision): the size moves the menus and the panels too, never under their own at 80 %.
test('settings-10 · the size enlarges everything that is read and written, and the menus and the panels with it', async () => {
  const space = makeSpace({ additions: [['roots', ROOTS]] });
  mkdirSync(path.join(space, NOTES), { recursive: true });
  writeFileSync(path.join(space, NOTES, 'ideas.md'), '---\ntype: Note\ntitle: Ideas sueltas\n---\n\nLa sal en los cristales.\n');
  const app = await launchApp(space);
  try {
    const { browser } = app;
    await waitForLibrary(browser);
    await openSection(browser, 'Apariencia', 'Letra del texto');
    await browser.switchToWindow('main');
    await openWork(browser);
    const drawn = await textSizes(browser);
    assert.deepEqual([drawn.read.part, drawn.read.root, drawn.read.field, drawn.read.note, drawn.read.focus], [18, 16, 13, 17, 19], 'the sizes the boards draw');
    for (const [percent, size] of [[150, 27], [80, 14]]) {
      await browser.switchToWindow('settings');
      await zoomTo(browser, percent);
      await eventually(() => savedSettings(space).text?.size, (now) => now === size, { message: `${percent} % kept` });
      assert.equal(await zoomShown(browser), percent);
      await browser.switchToWindow('main');
      const now = await textSizes(browser);
      const rounded = (sizes, by) => Object.fromEntries(Object.entries(sizes).map(([place, is]) => [place, (is * by).toFixed(1)]));
      assert.deepEqual(rounded(now.read, 1), rounded(drawn.read, size / 18), `what is read and written at ${percent} %`);
      assert.deepEqual(rounded(now.around, 1), rounded(drawn.around, Math.max(1, size / 18)), `what stands around it at ${percent} %`);
    }
  } finally {
    await app.close();
    removeSpace(space);
  }
});

test('settings-11 · a size that could not be kept is said, and the slider goes back to the one that holds', async () => {
  const space = makeReviewSpace();
  const kept = path.join(space, '.vivarium');
  mkdirSync(kept, { recursive: true });
  const app = await launchApp(space);
  try {
    const { browser } = app;
    await waitForLibrary(browser);
    await openSection(browser, 'Apariencia', 'Letra del texto');
    chmodSync(kept, 0o555);
    await zoomTo(browser, 140);
    await eventually(() => browser.execute(() => document.querySelector('vv-appearance-settings').textContent), (text) => text.includes('No se ha podido guardar'), { message: 'the failure said' });
    await eventually(() => zoomShown(browser), (now) => now === 100, { message: 'the slider back at the size that holds' });
    chmodSync(kept, 0o755);
    await zoomTo(browser, 120);
    await eventually(() => savedSettings(space).text?.size, (now) => now === 22, { message: 'the next size kept' });
    await eventually(() => browser.execute(() => document.querySelector('vv-appearance-settings').textContent), (text) => !text.includes('No se ha podido guardar'), { message: 'the failure gone' });
  } finally {
    chmodSync(kept, 0o755);
    await app.close();
    removeSpace(space);
  }
});

test('settings-5 · Settings shows the folder and opens another space without moving anything', async () => {
  const home = realpathSync(mkdtempSync(path.join(tmpdir(), 'vivarium-home-')));
  const space = makeSpace({ root: home });
  const other = makeSpace({ root: home });
  const before = [snapshot(space), snapshot(other)];
  let app;
  try {
    const remembered = path.join(home, 'author-space.json');
    app = await launchApp(space, { env: { HOME: home, VIVARIUM_DEBUG_PICK_FOLDER: other, VIVARIUM_DEBUG_SPACE_SETTINGS: remembered } });
    const { browser } = app;
    await waitForLibrary(browser);
    await openSection(browser, 'Espacio de autoría', 'Elegir otra carpeta…');
    const shown = () => browser.execute(() => document.querySelector('vv-space-settings .path')?.textContent.trim());
    assert.equal(await eventually(shown, Boolean), `~/${path.basename(space)}`);
    await page(browser, 'click', 'Elegir otra carpeta…');
    await eventually(shown, (folder) => folder === `~/${path.basename(other)}`, { message: 'the other space' });
    // The author space the app opens next time is the one chosen, remembered where the first launch keeps it.
    assert.equal(JSON.parse(readFileSync(remembered, 'utf8')).folder, other);
    await browser.switchToWindow('main');
    await waitForLibrary(browser);
    assert.deepEqual([snapshot(space), snapshot(other)], before);
  } finally {
    await app?.close();
    rmSync(home, { recursive: true, force: true });
  }
});

test('settings-5 · a folder that is not a space opens nothing and the space stays', async () => {
  const space = makeSpace();
  const empty = realpathSync(mkdtempSync(path.join(tmpdir(), 'vivarium-empty-')));
  let app;
  try {
    app = await launchApp(space, { env: { VIVARIUM_DEBUG_PICK_FOLDER: empty, VIVARIUM_DEBUG_SPACE_SETTINGS: path.join(empty, '..', `${path.basename(empty)}.json`) } });
    const { browser } = app;
    await waitForLibrary(browser);
    await openSection(browser, 'Espacio de autoría', 'Elegir otra carpeta…');
    await page(browser, 'click', 'Elegir otra carpeta…');
    await eventually(() => browser.execute(() => document.querySelector('vv-space-settings')?.textContent.includes('no es un espacio de autoría')),
      Boolean, { message: 'the calm line' });
    assert.equal(await browser.execute(() => document.querySelector('vv-space-settings .path').textContent.trim()), space);
    await browser.switchToWindow('main');
    await waitForLibrary(browser);
    assert.deepEqual(readdirNames(empty), []);
  } finally {
    await app?.close();
    removeSpace(space);
    removeSpace(empty);
  }
});

function readdirNames(folder) {
  return snapshot(folder) ? Object.keys(snapshot(folder)) : [];
}

test('settings-6 · a usage limit keeps the comment and says when Claude comes back', () => withApp(
  { review: 'limit-reset' },
  async ({ browser }, space) => {
    await openComments(browser);
    await startReview(browser);
    await waitForText(browser, 'Claude llegó a su límite de uso.');
    const notice = await browser.execute(() => document.querySelector('vv-reading-notice ki-alert').textContent.replace(/\s+/g, ' ').trim());
    assert.match(notice, /^Claude llegó a su límite de uso\. El comentario ya creado se queda\. Se renueva a las \d{1,2}:\d{2}\. Más tarde$/);
    await eventually(() => commentHighlights(browser), (marks) => marks.includes(QUOTE), { message: 'the comment is still anchored' });
    assert.equal(JSON.parse(text(space, LEAVES)).comments.length, 1);
  },
));

test('settings-6 · with Codex connected the notice offers to continue with it and keeps the comment', () => withApp(
  { review: 'limit-reset', codex: true },
  async ({ browser }, space, claude, codex) => {
    await openComments(browser);
    await startReview(browser);
    await waitForText(browser, 'Claude llegó a su límite de uso.');
    await waitForText(browser, 'Seguir con Codex');
    assert.doesNotMatch(codex.prompt() ?? '', /in order: craft/, 'Codex has not been asked to carry on yet');
    const notice = await browser.execute(() => document.querySelector('vv-reading-notice ki-alert').textContent.replace(/\s+/g, ' ').trim());
    assert.equal(notice, 'Claude llegó a su límite de uso. El comentario ya creado se queda. Seguir con CodexMás tarde');
    const pid = claude.read('pid');
    await page(browser, 'click', 'Seguir con Codex', 'sidePanel');
    await eventually(() => codex.prompt(), (prompt) => /in order: craft/.test(prompt ?? ''), { message: 'Codex was asked to carry on' });
    await waitForRead(browser);
    assert.equal(claude.read('pid'), pid, 'Codex, not Claude Code, was asked to carry on');
    assert.equal(JSON.parse(text(space, LEAVES)).comments.length, 1);
  },
));

test('settings-6 · carrying on with Codex reads the same selection and makes no second comment on a quote already commented', () => withApp(
  { review: 'limit-reset', codex: true, proposals: [{ quote: QUOTE, label: 'oficio', rationale: 'Otra vez la misma cita.' }] },
  async ({ browser }, space, claude, codex) => {
    await openComments(browser);
    assert.equal(await page(browser, 'selectWord', 0, QUOTE), true);
    await goToReview(browser);
    await waitForText(browser, 'Leer la selección', 'sidePanel');
    await pressRead(browser);
    await waitForText(browser, 'Seguir con Codex');
    await page(browser, 'click', 'Seguir con Codex', 'sidePanel');
    await eventually(() => codex.prompt(), (prompt) => /in order: craft/.test(prompt ?? ''), { message: 'Codex was asked to carry on' });
    await waitForRead(browser);
    assert.match(codex.prompt(), /The author selected from block/);
    assert.equal(JSON.parse(text(space, LEAVES)).comments.length, 1, 'the quote Claude commented is not commented twice');
  },
));
