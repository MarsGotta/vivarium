// The author chooses any model each tool offers, for a task in Ajustes and for a conversation in its menu. The lists
// come from the tools themselves (here the fakes of them); a tool that does not answer leaves what was offered before.
import assert from 'node:assert/strict';
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { launchApp } from '../support/app.mjs';
import { fakeClaude, waitForText } from '../support/claude-review.mjs';
import { openComments } from '../support/review-comments.mjs';
import { makeChatSpace, sendChat } from '../support/chat.mjs';
import { chooseModel, installCodex, loadedModels, openSection } from '../support/settings.mjs';
import { removeSpace } from '../support/space.mjs';
import { eventually, page, waitForLibrary } from '../support/ui.mjs';

const FILE = '.vivarium/agent/settings.json';
const SECTION = ['Modelos y salud', 'Qué modelo hace cada tarea'];
const CLAUDE_MODELS = [
  { value: 'default', displayName: 'Default (recommended)' },
  { value: 'opus', displayName: 'Opus 5.6' },
  { value: 'haiku', displayName: 'Haiku 5.5' },
  { value: 'claude-opus-5-5', displayName: 'Opus 5.5', overflow: true },
];
const levels = (...words) => words.map((reasoningEffort) => ({ reasoningEffort }));
const CODEX_MODELS = [{ model: 'gpt-6-sol', displayName: 'GPT-6-Sol', supportedReasoningEfforts: levels('low', 'medium', 'high', 'xhigh', 'max', 'ultra') }, { model: 'gpt-secret', displayName: 'Secret', hidden: true }];
const CLAUDE = ['Claude', 'Opus 5.6', 'Haiku 5.5', 'Opus 5.5'];
const CODEX = ['Codex', 'GPT-6-Sol'];

const saved = (space) => JSON.parse(readFileSync(path.join(space, FILE), 'utf8'));
const flag = (args, name) => args[args.indexOf(name) + 1];

/** A space with the fake tools; `lists` is whether they answer which models they have. */
async function withTools({ lists = true, codex = true }, body) {
  const space = makeChatSpace();
  mkdirSync(path.dirname(path.join(space, FILE)), { recursive: true });
  writeFileSync(path.join(space, FILE), '{"version":1}');
  const claude = fakeClaude({ review: 'success' });
  claude.write('tuned', '');
  if (lists) claude.write('models.json', JSON.stringify(CLAUDE_MODELS));
  const extra = { answer: 'Codex lo ha leído.', tuned: true, ...(lists ? { models: CODEX_MODELS } : {}) };
  const tools = { space, claude, codex: codex ? installCodex(claude, 'connected', [], extra) : null };
  let app;
  try {
    app = await launchApp(space, { env: claude.env });
    await waitForLibrary(app.browser);
    await body(app.browser, tools);
  } catch (error) {
    if (claude.saw('error')) throw new Error(claude.read('error'), { cause: error });
    throw error;
  } finally {
    await app?.close();
    claude.close();
    removeSpace(space);
  }
}

/** The groups of the model select of a task's row: each heading with what is under it. */
const groupsOf = (browser, row) => browser.execute((at) => [...document.querySelectorAll('vv-models-settings .task')[at]
  .querySelector('ki-select').querySelectorAll('ki-option-group')]
  .map((group) => [group.label, ...[...group.querySelectorAll('ki-option')].map((option) => option.textContent.trim())]), row);

async function openChat(browser) {
  await openComments(browser);
  await page(browser, 'click', 'Chat', 'panel');
  await waitForText(browser, 'Nueva conversación', 'panel');
}

const button = (browser) => browser.execute(() => document.querySelector('#chat-model')?.textContent.trim());

/** Opens the menu of the conversation and picks a model in it, once its list has it. */
async function move(browser, value) {
  await browser.execute(() => document.querySelector('#chat-model').click());
  await eventually(() => browser.execute((wanted) => {
    const item = [...document.querySelectorAll('vv-chat-model ki-menu-item')].find((row) => row.value === wanted);
    item?.shadowRoot?.querySelector('[part~=item]')?.click();
    return Boolean(item);
  }, value), Boolean, { message: `${value} offered in the conversation` });
}

/** The arguments of the next chat launch of Claude Code that pass `wanted`. */
const launched = (claude, wanted) => eventually(() => (claude.saw('chat-args') ? JSON.parse(claude.read('chat-args')) : null),
  (args) => args !== null && wanted(args), { message: 'the chat launched with what was chosen' });

test('model-lists · an earlier Claude version chosen for the chat in Ajustes reaches the run', () =>
  withTools({}, async (browser, { space, claude }) => {
    await openSection(browser, ...SECTION);
    await loadedModels(browser);
    await eventually(() => groupsOf(browser, 0), ([claudes, codexes]) => claudes?.includes('Opus 5.6') && codexes?.includes('GPT-6-Sol'),
      { message: 'both lists, over what was offered before them' });
    assert.deepEqual(await groupsOf(browser, 0), [['Claude', ...CLAUDE], ['Codex', ...CODEX]]);
    assert.equal((await loadedModels(browser)).at(-1).options[0], 'Predeterminado (Haiku 5.5)', 'by the name the tool gives');
    await chooseModel(browser, 'Modelo de Chat', 'Opus 5.5');
    await eventually(() => saved(space).models?.chat?.model, (model) => model === 'claude-opus-5-5', { message: 'the version kept' });
    await browser.switchToWindow('main');
    await openChat(browser);
    await eventually(() => button(browser), (name) => name === 'Opus 5.5', { message: 'the chat says which answers' });
    await sendChat(browser, '¿Qué falla en esta escena?');
    await launched(claude, (args) => flag(args, '--model') === 'claude-opus-5-5');
  }));

test('model-lists · a Codex model chosen for the chat reaches the run with -m', () =>
  withTools({}, async (browser, { space, codex }) => {
    await openSection(browser, ...SECTION);
    await loadedModels(browser);
    await chooseModel(browser, 'Modelo de Chat', 'GPT-6-Sol');
    await eventually(() => saved(space).models?.chat?.model, (model) => model === 'gpt-6-sol', { message: 'the model kept' });
    await browser.switchToWindow('main');
    await openChat(browser);
    await sendChat(browser, '¿Qué falla en esta escena?');
    await waitForText(browser, 'Codex lo ha leído.', 'panel');
    assert.equal(flag(codex.args(), '-m'), 'gpt-6-sol');
  }));

test('model-lists · «Muy alto» chosen for a Codex model reaches the run as xhigh', () =>
  withTools({}, async (browser, { space, codex }) => {
    await openSection(browser, ...SECTION);
    await loadedModels(browser);
    await chooseModel(browser, 'Modelo de Chat', 'GPT-6-Sol');
    await eventually(() => loadedModels(browser), (rows) => rows[0].efforts.includes('Muy alto'), { message: 'the levels of that model' });
    assert.deepEqual((await loadedModels(browser))[0].efforts, ['Predeterminado', 'Bajo', 'Medio', 'Alto', 'Muy alto', 'Máximo', 'Ultra']);
    await chooseModel(browser, 'Esfuerzo de Chat', 'Muy alto');
    await eventually(() => saved(space).models?.chat?.effort, (effort) => effort === 'xhigh', { message: 'the level kept' });
    await browser.switchToWindow('main');
    await openChat(browser);
    await sendChat(browser, '¿Qué falla en esta escena?');
    await waitForText(browser, 'Codex lo ha leído.', 'panel');
    assert.ok(codex.args().includes('model_reasoning_effort="xhigh"'), codex.args().join(' '));
  }));

test('model-lists · a conversation moves to another version and back to the tool\'s own choice', () =>
  withTools({}, async (browser, { claude }) => {
    await openChat(browser);
    assert.equal(await button(browser), 'Claude');
    await move(browser, 'claude:claude-opus-5-5');
    await eventually(() => button(browser), (name) => name === 'Opus 5.5', { message: 'the version on the button' });
    await sendChat(browser, '¿Qué falla en esta escena?');
    await launched(claude, (args) => flag(args, '--model') === 'claude-opus-5-5');
    await waitForText(browser, 'Opus 5.5', 'panel');
    await move(browser, 'claude:claude');
    await eventually(() => button(browser), (name) => name === 'Claude', { message: 'the tool\'s own choice again' });
    await sendChat(browser, '¿Y ahora?');
    await launched(claude, (args) => !args.includes('--model'));
  }));

/** Where the menu of the conversation is: the chosen row, what has the keyboard, and whether a row can be seen. */
const menuState = (browser) => browser.execute(() => {
  const menu = document.querySelector('vv-chat-model ki-menu');
  const box = menu.shadowRoot.querySelector('[part~="popup"]').getBoundingClientRect();
  const seen = (row) => row.getBoundingClientRect().top >= box.top - 1 && row.getBoundingClientRect().bottom <= box.bottom + 1;
  const rows = [...menu.querySelectorAll('ki-menu-item')];
  const chosen = rows.find((row) => row.checked);
  return { open: menu.open, chosen: chosen?.textContent.trim(), chosenSeen: Boolean(chosen) && seen(chosen),
    focused: document.activeElement?.textContent?.trim(), lastSeen: seen(rows.at(-1)) };
});

const toggle = (browser) => browser.execute(() => document.querySelector('#chat-model').click());

test('model-lists · a long menu is walked to its end, and opens again on what was chosen', () => {
  const many = Array.from({ length: 30 }, (_unused, at) => ({ value: `claude-test-${at}`, displayName: `Test ${at}`, overflow: at > 2 }));
  return withTools({ codex: false }, async (browser, { claude }) => {
    claude.write('models.json', JSON.stringify(many));
    await openChat(browser);
    await move(browser, 'claude:claude-test-28');
    await eventually(() => button(browser), (name) => name === 'Test 28', { message: 'the low model chosen' });
    await toggle(browser);
    await eventually(() => menuState(browser), (menu) => menu.open && menu.chosenSeen && menu.focused?.startsWith('Test 28'),
      { message: 'the chosen model in view, with the keyboard on it' });
    await browser.keys(['ArrowDown']);
    await eventually(() => menuState(browser), (menu) => menu.focused?.startsWith('Test 29'), { message: 'the arrows go on from it' });
    await browser.keys(['End']);
    await eventually(() => menuState(browser), (menu) => menu.lastSeen && menu.focused === 'Modelos por tarea en Ajustes…',
      { message: 'the last row reached' });
  });
});

test('model-lists · a tool that does not answer leaves today\'s choices, and Codex not connected hides its group', () =>
  withTools({ lists: false, codex: false }, async (browser) => {
    await openSection(browser, ...SECTION);
    await loadedModels(browser);
    assert.deepEqual(await groupsOf(browser, 0), [['Claude', 'Claude', 'Opus', 'Sonnet', 'Haiku']]);
    assert.equal((await loadedModels(browser)).at(-1).options[0], 'Predeterminado (Haiku)');
  }));
