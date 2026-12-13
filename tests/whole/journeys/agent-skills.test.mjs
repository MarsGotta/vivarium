// gdd:agent-skills-1 agent-skills-2 agent-skills-6 agent-skills-7 agent-skills-8 agent-skills-9 agent-skills-10 agent-skills-11
// Assumed choices of phase 0 of the agent layer: the author's skills reach the chat through two read-only tools.
import assert from 'node:assert/strict';
import { mkdirSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { launchApp } from '../support/app.mjs';
import { fakeClaude, waitForText } from '../support/claude-review.mjs';
import { openComments } from '../support/review-comments.mjs';
import { makeChatSpace, sendChat } from '../support/chat.mjs';
import { chooseSkillMode, installCodex, openSection, savedSettings, skillRows } from '../support/settings.mjs';
import { removeSpace, snapshot } from '../support/space.mjs';
import { eventually, page, waitForLibrary } from '../support/ui.mjs';

const SETTINGS = '.vivarium/space.json';
const skillFiles = (space) => Object.fromEntries(Object.entries(snapshot(space)).filter(([name]) => name.startsWith('skills')));

/** Seeds the space's settings before the app opens it, as an earlier session of the author would have left them. */
function seed(space, settings) {
  mkdirSync(path.join(space, '.vivarium'), { recursive: true });
  writeFileSync(path.join(space, SETTINGS), JSON.stringify(settings));
}

async function withSkillsChat({ models, modes }, body) {
  const space = makeChatSpace([['skills', 'skills']]);
  seed(space, { ...(models ? { models } : {}), skills: modes });
  const claude = fakeClaude({ review: 'chat-skills' });
  const codex = models ? installCodex(claude, 'connected', [], { answer: 'Usé voz-rio-barrera.' }) : null;
  let app;
  try {
    app = await launchApp(space, { env: claude.env });
    await openComments(app.browser);
    await body(app.browser, space, claude, codex);
  } catch (error) {
    if (claude.saw('error')) throw new Error(claude.read('error'), { cause: error });
    throw error;
  } finally {
    await app?.close();
    claude.close();
    removeSpace(space);
  }
}

const MODES = { 'voz-rio-barrera': 'always', 'bocetos-privado': 'never' };

test('agent-skills-1, agent-skills-2, agent-skills-6, agent-skills-7, agent-skills-8, agent-skills-10 · the chat reads a skill through read_skill and says so', () =>
  withSkillsChat({ modes: MODES }, async (browser, space, claude) => {
    const before = skillFiles(space);
    await page(browser, 'click', 'Chat', 'panel');
    await waitForText(browser, 'Nueva conversación', 'panel');
    await sendChat(browser, '¿Qué falla en esta escena?');
    await waitForText(browser, 'Usé oficio-narrativo.', 'panel');
    const line = await eventually(() => browser.execute(() => document.querySelector('vv-chat .context')?.textContent.replace(/\s+/g, ' ').trim()),
      (text) => text?.startsWith('Leyó:'), { message: 'the Leyó line under the answer' });
    assert.match(line, /oficio-narrativo/, 'the line names the skill that was read');
    assert.doesNotMatch(line, /bocetos-privado|voz-rio-barrera/, 'and only the ones that were read');

    const index = claude.read('skills-index');
    assert.ok(index.length <= 1560, `the skills part of the prompt is short (${index.length})`);
    assert.match(index, /read_skill when its description fits/);
    assert.match(index, /say in your answer which skills you used/);
    assert.match(index, /At the start of this turn, read these with read_skill: voz-rio-barrera\./);
    assert.match(index, /\n- oficio-narrativo: Úsala al escribir, reescribir o revisar ficción/);
    assert.match(index, /\n- voz-rio-barrera: La voz de la autora/);
    assert.doesNotMatch(index, /bocetos-privado/, 'a skill set to «Nunca» is not in the prompt');
    const listed = JSON.parse(claude.read('skills-listed')).skills;
    assert.deepEqual(listed.map(({ name, source, mode }) => [name, source, mode]), [
      ['oficio-narrativo', 'space', 'whenNeeded'], ['voz-rio-barrera', 'space', 'always'],
    ]);
    assert.match(claude.read('skill-read'), /Regla 8: cada observación con su cita\./);
    assert.equal(claude.read('skill-reference'), 'Regla 10: di qué has puesto tú.\n');
    assert.deepEqual(JSON.parse(claude.read('skills-refused')), [true, true, true, true], 'a «Nunca» skill, a script and two paths out are refused');
    assert.deepEqual(skillFiles(space), before, 'no file of a skill changed');
  }));

test('agent-skills-6, agent-skills-11 · Codex gets the same index in its prompt and always runs without memories and hooks', () =>
  withSkillsChat({ models: { chat: 'codex' }, modes: MODES }, async (browser, space, claude, codex) => {
    await page(browser, 'click', 'Chat', 'panel');
    await waitForText(browser, 'Nueva conversación', 'panel');
    await sendChat(browser, '¿Qué falla en esta escena?');
    await waitForText(browser, 'Usé voz-rio-barrera.', 'panel');
    // The index is part of the fixed layer Codex gets as developer instructions, and no longer of the message.
    const instructions = codex.instructions();
    assert.match(instructions, /\n- oficio-narrativo: /);
    assert.match(instructions, /read these with read_skill: voz-rio-barrera\./);
    assert.doesNotMatch(instructions, /bocetos-privado/);
    assert.doesNotMatch(codex.prompt(), /The author keeps skills/);
  }));

test('agent-skills-9 · Ajustes lists the skills of the space and keeps each mode in the space settings, nowhere else', async () => {
  const space = makeChatSpace([['skills', 'skills']]);
  const before = skillFiles(space);
  let app;
  try {
    app = await launchApp(space);
    await waitForLibrary(app.browser);
    await openSection(app.browser, 'Skills', 'oficio-narrativo');
    const rows = await eventually(() => skillRows(app.browser), (found) => found.length === 3, { message: 'the three skills' });
    assert.deepEqual(rows.map(({ name, value, label }) => [name, value, label]), [
      ['bocetos-privado', 'whenNeeded', 'Modo de bocetos-privado'],
      ['oficio-narrativo', 'whenNeeded', 'Modo de oficio-narrativo'],
      ['voz-rio-barrera', 'whenNeeded', 'Modo de voz-rio-barrera'],
    ]);
    assert.deepEqual(rows[0].options, ['Siempre', 'Cuando haga falta', 'Nunca']);
    assert.match(rows[1].description, /^Úsala al escribir, reescribir o revisar ficción/);
    await chooseSkillMode(app.browser, 'voz-rio-barrera', 'Siempre');
    await eventually(() => savedSettings(space).skills, (modes) => modes?.['voz-rio-barrera'] === 'always', { message: 'the first mode kept' });
    await chooseSkillMode(app.browser, 'bocetos-privado', 'Nunca');
    await eventually(() => savedSettings(space).skills, (modes) => modes?.['voz-rio-barrera'] === 'always' && modes?.['bocetos-privado'] === 'never',
      { message: 'both modes kept in the space settings' });
    assert.deepEqual(savedSettings(space).skills, { 'voz-rio-barrera': 'always', 'bocetos-privado': 'never' });
    assert.deepEqual(skillFiles(space), before, 'no file inside skills/ changed');
    await chooseSkillMode(app.browser, 'bocetos-privado', 'Cuando haga falta');
    await eventually(() => savedSettings(space).skills, (modes) => !('bocetos-privado' in (modes ?? {})), { message: 'the default is not kept' });
    assert.deepEqual(savedSettings(space).skills, { 'voz-rio-barrera': 'always' });
    assert.deepEqual((await skillRows(app.browser)).map(({ name, value }) => [name, value]), [
      ['bocetos-privado', 'whenNeeded'], ['oficio-narrativo', 'whenNeeded'], ['voz-rio-barrera', 'always'],
    ]);
  } finally {
    await app?.close();
    removeSpace(space);
  }
});
