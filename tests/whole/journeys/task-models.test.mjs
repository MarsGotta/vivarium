// gdd:models-1 models-2 models-3 models-4 — Phase 3 of the agent layer: a model for each task. Settings › Modelos por tarea
// writes the space's agent settings through the store, a damaged file is never rewritten, and every launch asks the
// models of its task for their flags (Claude: --model, --effort, --fallback-model; Codex: -m and the reasoning effort).
import assert from 'node:assert/strict';
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { launchApp } from '../support/app.mjs';
import { fakeClaude, waitForText } from '../support/claude-review.mjs';
import { openComments } from '../support/review-comments.mjs';
import { makeChatSpace, sendChat } from '../support/chat.mjs';
import { installCodex, openSection } from '../support/settings.mjs';
import { removeSpace } from '../support/space.mjs';
import { eventually, page, waitForLibrary } from '../support/ui.mjs';

const FILE = '.vivarium/agent/settings.json';
const SECTION = ['Modelos por tarea', 'Qué modelo hace cada tarea y cuánto piensa'];
const TASKS = ['Chat', 'Revisión', 'Comprobaciones de escena', 'Presencia', 'Cierre de parte', 'Tareas de fondo'];

const put = (space, text) => {
  mkdirSync(path.dirname(path.join(space, FILE)), { recursive: true });
  writeFileSync(path.join(space, FILE), text);
};
const saved = (space) => JSON.parse(readFileSync(path.join(space, FILE), 'utf8'));

/** Each select of the section: the task it belongs to, what it holds and what it offers. */
const selects = (browser) => browser.execute(() => [...document.querySelectorAll('vv-task-models-settings ki-select')].map((select) => ({
  label: select.label ?? select.getAttribute('label'),
  value: select.value,
  options: [...select.querySelectorAll('ki-option')].map((option) => option.textContent.trim()),
})));

/** Opens a select's list and picks one of its options, as the author does. */
async function pick(browser, label, name) {
  const drawn = () => browser.execute((text) => [...document.querySelectorAll('vv-task-models-settings ki-select')]
    .find((item) => (item.label ?? item.getAttribute('label')) === text)?.shadowRoot?.querySelector('[role="combobox"]') != null, label);
  await eventually(drawn, Boolean, { message: `${label} drawn` });
  await browser.execute((text) => [...document.querySelectorAll('vv-task-models-settings ki-select')]
    .find((item) => (item.label ?? item.getAttribute('label')) === text).shadowRoot.querySelector('[role="combobox"]').click(), label);
  await eventually(() => browser.execute((text, option) => {
    const select = [...document.querySelectorAll('vv-task-models-settings ki-select')]
      .find((item) => (item.label ?? item.getAttribute('label')) === text);
    const found = [...select.shadowRoot.querySelectorAll('[role="option"]')].find((item) => item.textContent.trim() === option);
    found?.click();
    return Boolean(found);
  }, label, name), Boolean, { message: `${name} offered for ${label}` });
}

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

test('models-1 · the section lists the six tasks with their defaults, and a choice goes to the space\'s settings.json without losing what is there', () =>
  inSettings('{"version":1,"caps":{"author":900}}', async (browser, space) => {
    const rows = await eventually(() => selects(browser), (found) => found.length === TASKS.length * 2, { message: 'twelve selects' });
    assert.deepEqual(rows.filter((_, at) => at % 2 === 0).map(({ label }) => label), TASKS.map((task) => `Modelo de ${task}`));
    assert.deepEqual(rows.filter((_, at) => at % 2 === 1).map(({ label }) => label), TASKS.map((task) => `Esfuerzo de ${task}`));
    const byTask = Object.fromEntries(TASKS.map((task, at) => [task, [rows[at * 2], rows[at * 2 + 1]]]));
    assert.deepEqual(byTask.Chat[0].options, ['Predeterminado', 'Opus', 'Sonnet', 'Haiku']);
    assert.deepEqual(byTask.Chat[1].options, ['Predeterminado', 'Bajo', 'Medio', 'Alto']);
    assert.equal(byTask.Presencia[0].options[0], 'Predeterminado (Haiku)', 'the fast model is the default of the presence check');
    assert.equal(byTask.Presencia[1].options[0], 'Predeterminado (Bajo)');
    assert.equal(byTask['Tareas de fondo'][0].options[0], 'Predeterminado (Haiku)');
    assert.deepEqual(rows.map(({ value }) => value), rows.map(() => ''), 'nothing is chosen yet');
    await pick(browser, 'Modelo de Chat', 'Opus');
    await eventually(() => saved(space).models?.chat?.model, (model) => model === 'opus', { message: 'Opus kept' });
    await pick(browser, 'Esfuerzo de Chat', 'Alto');
    await eventually(() => saved(space).models?.chat?.effort, (effort) => effort === 'high', { message: 'the effort kept' });
    assert.deepEqual(saved(space), { caps: { author: 900 }, models: { chat: { effort: 'high', model: 'opus' } }, version: 1 });
    const chat = (await selects(browser)).slice(0, 2);
    assert.deepEqual(chat.map(({ value }) => value), ['opus', 'high']);
    await pick(browser, 'Modelo de Chat', 'Predeterminado');
    await pick(browser, 'Esfuerzo de Chat', 'Predeterminado');
    await eventually(() => saved(space).models, (models) => models === undefined, { message: 'the choices taken back' });
    assert.deepEqual(saved(space), { caps: { author: 900 }, version: 1 }, 'her caps are still there');
  }));

test('models-2 · a settings file that does not validate is never rewritten, and the author is told calmly', () =>
  inSettings('{"version":1,"models":{"chat":"dos palabras"}}', async (browser, space) => {
    await eventually(() => selects(browser), (found) => found.length === TASKS.length * 2, { message: 'the selects' });
    await pick(browser, 'Modelo de Revisión', 'Sonnet');
    await eventually(() => browser.execute(() => document.querySelector('vv-task-models-settings')?.textContent ?? ''),
      (text) => text.includes('No se ha podido guardar'), { message: 'a calm notice' });
    assert.equal(readFileSync(path.join(space, FILE), 'utf8'), '{"version":1,"models":{"chat":"dos palabras"}}');
  }));

async function withChat({ settings, codex = false }, body) {
  const space = makeChatSpace();
  put(space, JSON.stringify(settings));
  if (codex) writeFileSync(path.join(space, '.vivarium/space.json'), JSON.stringify({ models: { chat: 'codex' } }));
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
    for (const kept of ['--ignore-user-config', '--ephemeral', 'read-only', 'skills.bundled.enabled=false']) assert.ok(args.includes(kept), kept);
  }));
