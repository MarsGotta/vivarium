// gdd:models-1 models-2 models-3 models-4 — A model for each task, in the one section of Ajustes that has them: «Qué modelo
// hace cada tarea», in Modelos y salud (P15; «Una sola fuente», 13 December). It writes the space's agent settings through the
// store, a damaged file is never rewritten, and every launch asks the models of its task for their flags (Claude: --model,
// --effort, --fallback-model; Codex: -m and the reasoning effort).
import assert from 'node:assert/strict';
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { launchApp } from '../support/app.mjs';
import { fakeClaude, waitForText } from '../support/claude-review.mjs';
import { openComments } from '../support/review-comments.mjs';
import { makeChatSpace, sendChat } from '../support/chat.mjs';
import { TASKS, chooseModel, installCodex, loadedModels, openSection } from '../support/settings.mjs';
import { removeSpace } from '../support/space.mjs';
import { eventually, page, waitForLibrary } from '../support/ui.mjs';

const FILE = '.vivarium/agent/settings.json';
const SECTION = ['Modelos y salud', 'Qué modelo hace cada tarea'];
const CLAUDE = ['Claude', 'Opus', 'Sonnet', 'Haiku'];

const put = (space, text) => {
  mkdirSync(path.dirname(path.join(space, FILE)), { recursive: true });
  writeFileSync(path.join(space, FILE), text);
};
const saved = (space) => JSON.parse(readFileSync(path.join(space, FILE), 'utf8'));

async function inSettings(seed, body) {
  const space = makeChatSpace();
  if (seed !== null) put(space, seed);
  let app;
  try {
    app = await launchApp(space);
    await waitForLibrary(app.browser);
    await openSection(app.browser, ...SECTION);
    await body(app.browser, space);
  } finally {
    await app?.close();
    removeSpace(space);
  }
}

test('models-1 · one row per task with its model and its effort, and a choice goes to the space\'s agent settings without losing what is there', () =>
  inSettings('{"version":1,"caps":{"author":900}}', async (browser, space) => {
    const rows = await loadedModels(browser);
    assert.deepEqual(rows.map(({ task }) => task), TASKS);
    const byTask = Object.fromEntries(rows.map((row) => [row.task, row]));
    assert.deepEqual(byTask.Chat.options, ['Predeterminado (Claude)', ...CLAUDE], 'no Codex while it is not installed');
    assert.deepEqual(byTask.Chat.efforts, ['Predeterminado', 'Bajo', 'Medio', 'Alto']);
    assert.equal(byTask['Comprobar quién está'].options[0], 'Predeterminado (Haiku)', 'the fast model is the default of the presence check');
    assert.equal(byTask['Comprobar quién está'].efforts[0], 'Predeterminado (Bajo)');
    assert.equal(byTask['Tareas de fondo'].options[0], 'Predeterminado (Haiku)');
    assert.deepEqual(rows.flatMap(({ value, effort }) => [value, effort]), rows.flatMap(() => ['', '']), 'nothing is chosen yet');
    await chooseModel(browser, 'Modelo de Chat', 'Opus');
    await eventually(() => saved(space).models?.chat?.model, (model) => model === 'opus', { message: 'Opus kept' });
    await chooseModel(browser, 'Esfuerzo de Chat', 'Alto');
    await eventually(() => saved(space).models?.chat?.effort, (effort) => effort === 'high', { message: 'the effort kept' });
    assert.deepEqual(saved(space), { caps: { author: 900 }, models: { chat: { effort: 'high', model: 'opus' } }, version: 1 });
    const chat = (await loadedModels(browser))[0];
    assert.deepEqual([chat.value, chat.effort], ['opus', 'high']);
    await chooseModel(browser, 'Modelo de Chat', 'Predeterminado (Claude)');
    await chooseModel(browser, 'Esfuerzo de Chat', 'Predeterminado');
    await eventually(() => saved(space).models, (models) => models === undefined, { message: 'the choices taken back' });
    assert.deepEqual(saved(space), { caps: { author: 900 }, version: 1 }, 'her caps are still there');
  }));

test('models-2 · a settings file that does not validate is never rewritten, and the author is told calmly', () =>
  inSettings('{"version":1,"models":{"chat":"dos palabras"}}', async (browser, space) => {
    await loadedModels(browser);
    await chooseModel(browser, 'Modelo de Revisar · Escritura y Corrección', 'Sonnet');
    await eventually(() => browser.execute(() => document.querySelector('vv-models-settings')?.textContent ?? ''),
      (text) => text.includes('No se ha podido guardar'), { message: 'a calm notice' });
    assert.equal(readFileSync(path.join(space, FILE), 'utf8'), '{"version":1,"models":{"chat":"dos palabras"}}');
  }));

async function withChat({ settings, codex = false, before = codex }, body) {
  const space = makeChatSpace();
  put(space, JSON.stringify(settings));
  // The choice of Codex as the space kept it before its agent settings did: it is read there until it moves.
  if (before) writeFileSync(path.join(space, '.vivarium/space.json'), JSON.stringify({ models: { chat: 'codex' } }));
  const claude = fakeClaude({ review: 'success' });
  claude.write('tuned', '');
  const fakeCodex = codex ? installCodex(claude, 'connected', [], { answer: 'Codex lo ha leído.', tuned: true }) : null;
  let app;
  try {
    app = await launchApp(space, { env: claude.env });
    await openComments(app.browser);
    await page(app.browser, 'click', 'Chat', 'panel');
    await waitForText(app.browser, 'Nueva conversación', 'panel');
    await body(app.browser, claude, fakeCodex);
  } catch (error) {
    if (claude.saw('error')) throw new Error(claude.read('error'), { cause: error });
    throw error;
  } finally {
    await app?.close();
    claude.close();
    removeSpace(space);
  }
}

const flag = (args, name) => args[args.indexOf(name) + 1];

test('models-3 · a chat turn launches Claude Code with the model, the effort and the fallback of the chat, and every isolation flag stays', () =>
  withChat({ settings: { version: 1, models: { chat: { model: 'opus', effort: 'high', fallback: ['sonnet'] } } } }, async (browser, claude) => {
    await sendChat(browser, '¿Qué falla en esta escena?');
    const args = await eventually(() => (claude.saw('chat-args') ? JSON.parse(claude.read('chat-args')) : null), Boolean, { message: 'the chat launched' });
    assert.equal(flag(args, '--model'), 'opus');
    assert.equal(flag(args, '--effort'), 'high');
    assert.equal(flag(args, '--fallback-model'), 'sonnet');
    for (const kept of ['--strict-mcp-config', '--setting-sources=', '--no-session-persistence']) assert.ok(args.includes(kept), kept);
    assert.equal(flag(args, '--tools'), '');
    assert.equal(flag(args, '--permission-mode'), 'dontAsk');
  }));

test('models-4 · a chat turn on Codex gets -m and the reasoning effort of the chat, and Claude\'s names never reach it', () =>
  withChat({ codex: true, settings: { version: 1, models: { chat: { model: 'gpt-5', effort: 'medium', fallback: ['sonnet'] } } } }, async (browser, claude, codex) => {
    await sendChat(browser, '¿Qué falla en esta escena?');
    await waitForText(browser, 'Codex lo ha leído.', 'panel');
    const args = codex.args();
    assert.equal(flag(args, '-m'), 'gpt-5');
    assert.ok(args.includes('model_reasoning_effort="medium"'));
    assert.ok(!args.includes('sonnet') && !args.includes('--fallback-model'), 'Codex has no fallback');
    for (const kept of ['--ignore-user-config', '--ephemeral', 'sandbox_mode="read-only"', 'default_permissions="vivarium"', 'skills.bundled.enabled=false']) assert.ok(args.includes(kept), kept);
  }));

test('models-4 · «Codex» chosen for the chat in Ajustes runs the chat on Codex with its effort, and the word never reaches it as a model', () =>
  withChat({ codex: true, before: false, settings: { version: 1, models: { chat: { model: 'codex', effort: 'low' } } } }, async (browser, claude, codex) => {
    await sendChat(browser, '¿Qué falla en esta escena?');
    await waitForText(browser, 'Codex lo ha leído.', 'panel');
    const args = codex.args();
    assert.ok(!args.includes('-m') && !args.includes('codex'), args.join(' '));
    assert.ok(args.includes('model_reasoning_effort="low"'));
    assert.ok(!claude.saw('chat-args'), 'no Claude Code started for the chat');
  }));
