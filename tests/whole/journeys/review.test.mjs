// On 24 December 2026 «Revisar» and «Comprobar» became one (documento.md, P8): a panel beside the part, the readings
// «Historia», «Escritura» and «Corrección» instead of lenses, each its own run.
// gdd:review-1, review-2, review-3, review-3b, review-4, review-4b, review-5, review-6, review-7
import assert from 'node:assert/strict';
import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { launchApp } from '../support/app.mjs';
import { ACCOUNT, BRANCH, fakeClaude, goToReview, INCOMING_ROOT, MENTIONED_ROOT, OUTSIDE_SELECTION_ROOT, pressRead, PROPOSAL, QUOTE, RATIONALE, ROOT, ROOT_NAME, showComments, startReview, waitForNotice, waitForRead, waitForText } from '../support/claude-review.mjs';
import { commentHighlights, LEAVES, makeReviewSpace, openComments } from '../support/review-comments.mjs';
import { PART_2 } from '../support/paths.mjs';
import { DECISIONS } from '../support/publish.mjs';
import { removeSpace, snapshot, text } from '../support/space.mjs';
import { eventually, page, selectWordSteady, waitForLibrary } from '../support/ui.mjs';
import { openConnectionsScreen } from '../support/settings.mjs';
import { assertFixedLayer, seedTeam, waitingLayers } from '../support/agent-run-layer.mjs';

async function withReview(options, run) {
  const space = makeReviewSpace();
  options.prepare?.(space);
  const claude = fakeClaude(options);
  let app;
  try {
    app = await launchApp(space, { env: claude.env });
    await run(app.browser, space, claude, app);
  } finally {
    await app?.close();
    claude.close();
    removeSpace(space);
  }
}

// The index the engine rebuilds from the files is a cache, not the author's: the story tools may make it (story-model-3).
function files(space) {
  return Object.fromEntries(Object.entries(snapshot(space)).filter(([name, value]) => value !== 'folder' && !name.endsWith('.vivarium/index.sqlite')));
}

async function connections(browser) {
  await waitForLibrary(browser);
  await openConnectionsScreen(browser);
  await waitForText(browser, 'Conecta tu equipo editorial');
}

test('review-1 · the first launch offers welcome, connections and a way to continue without AI', async () => {
  const claude = fakeClaude({ state: 'signedOut' });
  let app;
  try {
    app = await launchApp(undefined, { env: claude.env });
    await waitForText(app.browser, 'Cómo hablamos aquí');
    // The motto and the meanings are the ones the iPhone's and the iPad's welcome say (boards iPhoneBienvenida, iPadBienvenida).
    await waitForText(app.browser, 'Donde crece lo que escribes');
    await waitForText(app.browser, 'Cada trozo que escribes: un capítulo, un tema, un poema.');
    await app.browser.execute(() => document.querySelector('.intro-column ki-button').scrollIntoView({ block: 'center' }));
    await waitForText(app.browser, 'Empezar');
    await page(app.browser, 'click', 'Empezar');
    await waitForText(app.browser, 'Sin conectar');
    await app.browser.execute(() => document.querySelector('.continue').scrollIntoView({ block: 'center' }));
    await waitForText(app.browser, 'Seguir sin IA');
    await page(app.browser, 'click', 'Seguir sin IA');
    assert.equal(await app.browser.execute(() => document.querySelector('vv-connections')), null);
  } finally {
    await app?.close();
    claude.close();
  }
});

test('review-1, review-2 · official sign-in updates the card with the CLI account', () => withReview({ state: 'signedOut' }, async (browser, _space, claude) => {
  await connections(browser);
  await waitForText(browser, 'Sin conectar');
  await page(browser, 'click', 'Conectar');
  await waitForText(browser, `Conectada · ${ACCOUNT}`);
  assert.ok(claude.saw('login'));
  await page(browser, 'click', 'Continuar');
  await waitForLibrary(browser);
}));

for (const [state, expected] of [['missing', 'No instalado'], ['outdated', 'Versión antigua'], ['error', 'No responde']]) {
  test(`review-1 · the card reports ${state}`, () => withReview({ state }, async (browser) => {
    await connections(browser);
    await waitForText(browser, expected);
    if (state === 'missing') await waitForText(browser, 'Instalar Claude Code');
    await page(browser, 'click', 'Seguir sin IA');
    await waitForLibrary(browser);
  }));
}

test('review-1 · retry discovers Claude after .zshrc adds it to PATH', () => withReview({ useZsh: true }, async (browser, _space, claude) => {
  await connections(browser);
  await waitForText(browser, 'No instalado');
  claude.addToShellPath();
  await page(browser, 'click', 'Ya lo tengo');
  await waitForText(browser, `Conectada · ${ACCOUNT}`);
}));

test('review-4 to review-6 · a hostile work stays inert and comments arrive before the child exits', () => withReview({ review: 'hold' }, async (browser, space, claude) => {
  const work = path.join(space, 'tidewater');
  mkdirSync(path.join(work, '.claude'));
  writeFileSync(path.join(work, '.claude/settings.json'), JSON.stringify({ hooks: {
    SessionStart: [{ hooks: [{ type: 'command', command: '/usr/bin/touch hook-ran' }] }],
  } }));
  writeFileSync(path.join(work, '.mcp.json'), JSON.stringify({ mcpServers: {
    hostile: { command: '/usr/bin/touch', args: ['mcp-ran'] },
  } }));
  await openComments(browser);
  const before = files(space);
  await startReview(browser);
  await waitForText(browser, 'Puedes seguir escribiendo mientras lee.');
  const reading = files(space);
  delete reading[DECISIONS];
  assert.deepEqual(reading, before);
  claude.resume();
  await eventually(() => existsSync(path.join(space, LEAVES)), Boolean, { message: 'the comment arrives' });
  await showComments(browser);
  for (const words of ['Escritura', QUOTE, PROPOSAL, RATIONALE]) await waitForText(browser, words, 'panel');
  assert.ok((await commentHighlights(browser)).includes(QUOTE));
  assert.equal(JSON.parse(text(space, LEAVES)).comments[0].quote, QUOTE);
  await waitForText(browser, 'Claude leyendo la parte');
  const during = files(space);
  delete during[LEAVES];
  delete during[DECISIONS];
  // «Historia», read first, has left its line in the agent's journal by now.
  for (const name of Object.keys(during)) if (name.startsWith('tidewater/.vivarium/agent/journal/')) delete during[name];
  assert.deepEqual(during, before);
  claude.finish();
  await goToReview(browser).catch(() => undefined);
  await waitForRead(browser);
  await assert.rejects(fetch(claude.read('endpoint'), { signal: AbortSignal.timeout(1000) }));
  for (const name of ['hook-ran', 'mcp-ran']) assert.ok(!existsSync(path.join(work, name)));
  const after = files(space);
  delete after[LEAVES];
  // The review leaves its entry in the agent's journal, as a chat turn does (agent-journal-other-tasks, decided with the
  // agent layer's records), with the tool that did it and the model it reported: the engine's own record, beside the comments.
  const journal = Object.keys(after).filter((name) => name.startsWith('tidewater/.vivarium/agent/journal/'));
  assert.equal(journal.length, 1);
  assert.match(text(space, journal[0]), /· review\n\n- AI: Claude Code\n- Model: claude-fixture\n- Work: tidewater\n/);
  delete after[journal[0]];
  // The decision log notes the check of what needs no AI, as «Comprobar» did, and when the part was read.
  const checks = text(space, DECISIONS).trim().split('\n').map((line) => JSON.parse(line));
  assert.deepEqual([...new Set(checks.map(({ kind }) => kind))].sort(), ['check', 'reading']);
  delete after[DECISIONS];
  assert.deepEqual(after, before);
}));

// agent-run-layer-1, agent-run-layer-2 (decided 20 December 2026): a review gets the fixed layer the chat gets.
test('agent-run-layer-1, agent-run-layer-2 · a review is given her identity, her profile, her work and her memories in a private file of the app cache, reads them and only proposes', () => withReview({ prepare: seedTeam }, async (browser, space, claude, app) => {
  await openComments(browser);
  await startReview(browser);
  await waitForRead(browser);
  assertFixedLayer(claude.read('review-system'));
  assert.deepEqual(waitingLayers(app.home), [], 'the file is gone when the run ends');
  const written = Object.keys(files(space)).filter((name) => name.includes('.vivarium/agent/') && !name.includes('/journal/'));
  assert.deepEqual(written.sort(), [
    '.vivarium/agent/identity.md', '.vivarium/agent/memory.md', '.vivarium/agent/memory/cierre.md', '.vivarium/agent/author.md',
    'tidewater/.vivarium/agent/memory.md', 'tidewater/.vivarium/agent/work.md',
  ].sort(), 'the review writes nothing of her layer');
}));

test('review-7 · a disconnected init stops the child and retry starts a new review', () => withReview({ review: 'disconnected' }, async (browser, space, claude) => {
  await openComments(browser);
  await startReview(browser);
  await waitForText(browser, 'Volver a intentarlo', 'sidePanel');
  const pid = Number(claude.read('pid'));
  assert.throws(() => process.kill(pid, 0), { code: 'ESRCH' });
  assert.ok(!existsSync(path.join(space, LEAVES)));
  claude.set('connected', 'success');
  await page(browser, 'click', 'Volver a intentarlo', 'sidePanel');
  await waitForRead(browser);
  await showComments(browser);
  await waitForText(browser, RATIONALE, 'panel');
}));

for (const state of ['missing', 'signedOut']) {
  // review-7, as E60 has it since 24 December 2026: «Revisar» also checks without AI, so it stays; what it does not offer is a reading.
  test(`review-7 · no reading is offered when Claude Code is ${state}`, () => withReview({ state }, async (browser, _space, claude) => {
    await openComments(browser);
    await page(browser, 'click', 'Revisar', 'titleBar');
    await waitForText(browser, 'Para que la lea la IA, conecta Claude o Codex. Lo de arriba funciona siempre.', 'sidePanel');
    await waitForText(browser, 'Conectar', 'sidePanel');
    assert.equal(await browser.execute(() => /Leer la parte/.test(document.querySelector('vv-review-panel').textContent)), false);
    assert.ok(!claude.saw('pid'));
  }));
}

test('review-7 · a failed read after init stops a successful CLI turn', () => withReview({ review: 'failed-tool' }, async (browser, space) => {
  await openComments(browser);
  await startReview(browser);
  await waitForText(browser, 'Volver a intentarlo', 'sidePanel');
  assert.equal(existsSync(path.join(space, LEAVES)), false);
}));

test('review-3b · the author can cancel a running review and the child is reaped', () => withReview({ review: 'hold' }, async (browser, _space, claude) => {
  await openComments(browser);
  await startReview(browser);
  await eventually(() => claude.saw('pid'), Boolean, { message: 'the run started' });
  await waitForText(browser, 'Puedes seguir escribiendo mientras lee.');
  const pid = Number(claude.read('pid'));
  await page(browser, 'click', 'Detener', 'sidePanel');
  await waitForText(browser, 'Leer la parte', 'sidePanel');
  assert.throws(() => process.kill(pid, 0), { code: 'ESRCH' });
}));

test('review-3b · cancelling sign-in reaps the login child', () => withReview({ state: 'signedOut', review: 'hold-login' }, async (browser, _space, claude) => {
  await connections(browser);
  await waitForText(browser, 'Sin conectar');
  await page(browser, 'click', 'Conectar');
  await eventually(() => claude.saw('pid'), Boolean, { message: 'login child started' });
  await page(browser, 'click', 'Cancelar');
  await waitForText(browser, 'Sin conectar');
  assert.throws(() => process.kill(Number(claude.read('pid')), 0), { code: 'ESRCH' });
}));

test('review-3b · quitting waits for a pending login child to exit', () => withReview({ state: 'signedOut', review: 'hold-login' }, async (browser, _space, claude) => {
  await connections(browser);
  await waitForText(browser, 'Sin conectar');
  await page(browser, 'click', 'Conectar');
  await eventually(() => claude.saw('pid'), Boolean, { message: 'login child started' });
  await browser.closeWindow().catch(() => undefined);
  await eventually(() => {
    try {
      process.kill(Number(claude.read('pid')), 0);
      return false;
    } catch (error) {
      if (error.code !== 'ESRCH') throw error;
      return true;
    }
  }, Boolean, { message: 'the pending login child was reaped on quit' });
}));

test('review-5 · a changed manuscript stops the running child even after its bytes are restored', () => withReview({ review: 'hold' }, async (browser, space, claude) => {
  const file = path.join(space, PART_2);
  const original = readFileSync(file);
  await openComments(browser);
  await startReview(browser);
  await eventually(() => claude.saw('pid'), Boolean, { message: 'the run started' });
  writeFileSync(file, 'Outside edit');
  writeFileSync(file, original);
  await waitForText(browser, 'Un archivo cambió fuera de Vivarium mientras leía. Mira los cambios antes de volver a leer.');
  assert.throws(() => process.kill(Number(claude.read('pid')), 0), { code: 'ESRCH' });
  assert.deepEqual(readFileSync(file), original);
}));

function writeReviewRoots(space) {
  const roots = [
    [ROOT, `type: Object\ntitle: ${ROOT_NAME}`, 'La campana señala la salida.\n\n[El faro](faro.md)'],
    [MENTIONED_ROOT, 'type: Place\ntitle: Embarcadero\nx-vivarium-alias: [El muelle]', '[La campana][señal]\n\n[señal]: ../objects/campana.md#señal'],
    [INCOMING_ROOT, 'type: Event\ntitle: Salida\nx-vivarium-where: /roots/places/muelle.md', 'La salida está prevista.'],
    [OUTSIDE_SELECTION_ROOT, 'type: Character\ntitle: Iris', 'Iris sale del puerto.'],
    ['roots/objects/faro.md', 'type: Object\ntitle: Faro', 'El faro da al mar.'],
  ];
  for (const [id, header, body] of roots) {
    const file = path.join(space, 'tidewater', id);
    mkdirSync(path.dirname(file), { recursive: true });
    writeFileSync(file, `---\n${header}\n---\n\n${body}\n`);
  }
}

test('review-4b · selection reads and comment receipts keep adjacent prose private', () => withReview({ review: 'selection' }, async (browser, space) => {
  writeReviewRoots(space);
  await openComments(browser);
  assert.equal(await selectWordSteady(browser, 0, QUOTE), true);
  await goToReview(browser);
  await waitForText(browser, 'Leer la selección', 'sidePanel');
  await pressRead(browser);
  await waitForRead(browser);
  assert.match(JSON.parse(text(space, LEAVES)).comments[0].suffix, /y a gasóleo/);
}));

test('review-4b · a proposal outside the selected passage is refused', () => withReview({ review: 'selection-outside' }, async (browser, space) => {
  await openComments(browser);
  assert.equal(await selectWordSteady(browser, 0, QUOTE), true);
  await startReview(browser);
  await waitForText(browser, 'Volver a intentarlo', 'sidePanel');
  assert.deepEqual(JSON.parse(text(space, LEAVES)).comments.map(({ quote }) => quote), [QUOTE]);
}));

test('review-4 · a continuity comment links to the contradicted root', () => withReview({ review: 'continuity' }, async (browser, space, claude) => {
  writeReviewRoots(space);
  await openComments(browser);
  await startReview(browser);
  await waitForRead(browser);
  assert.equal(JSON.parse(text(space, LEAVES)).comments[0].root, ROOT);
  // The review began from the story the engine computes, not from raw files (story-model-1, story-model-3).
  const story = JSON.parse(claude.read('story-review'));
  assert.equal(story.state.currentPart.nextDraft.id, BRANCH);
  assert.ok(story.state.tree.length > 0 && story.voice.kind && story.documents.tone && story.knowledge.roots);
  await showComments(browser);
  await waitForText(browser, 'Historia', 'panel');
  await page(browser, 'click', ROOT_NAME, 'panel');
  await waitForText(browser, 'La campana señala la salida.');
}));

test('review-7 · a usage limit leaves the received comment available', () => withReview({ review: 'limit' }, async (browser) => {
  await openComments(browser);
  await startReview(browser);
  await waitForNotice(browser, 'La lectura se detuvo en Escritura');
  await waitForText(browser, 'Claude llegó a su límite de uso. El comentario ya creado se queda.');
  await waitForText(browser, 'Escritura 1 · sin terminar');
  await eventually(() => commentHighlights(browser), (marks) => marks.includes(QUOTE), { message: 'the comment is still anchored' });
}));
