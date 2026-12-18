// gdd:agent-skills-1 agent-skills-2 agent-skills-6 agent-skills-7 agent-skills-8 agent-skills-9 agent-skills-10 agent-skills-11 agent-skills-12
// Assumed choices of phase 0 of the agent layer: the author's skills reach the chat through two read-only tools.
import assert from 'node:assert/strict';
import { mkdirSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { launchApp } from '../support/app.mjs';
import { fakeClaude, waitForText } from '../support/claude-review.mjs';
import { openComments } from '../support/review-comments.mjs';
import { makeChatSpace, sendChat } from '../support/chat.mjs';
import { chooseSkillMode, hiddenSkills, installCodex, openSection, savedSettings, skillRows, toggleSkill } from '../support/settings.mjs';
import { removeSpace, snapshot } from '../support/space.mjs';
import { eventually, page, waitForLibrary } from '../support/ui.mjs';

const SETTINGS = '.vivarium/space.json';
const skillFiles = (space) => Object.fromEntries(Object.entries(snapshot(space)).filter(([name]) => name.startsWith('skills')));

/** The author's social-media skills, which sit in her space beside the others and are hidden by their names. */
function addSocialSkills(space) {
  for (const name of ['metricas-redes-2026', 'piezas-marca-2026', 'planificar-redes-2026']) {
    mkdirSync(path.join(space, 'skills', name, 'references'), { recursive: true });
    writeFileSync(path.join(space, 'skills', name, 'SKILL.md'), `---\nname: ${name}\ndescription: Planifica las redes sociales de la autora.\n---\n\nPublica a diario.\n`);
    writeFileSync(path.join(space, 'skills', name, 'references', 'reglas.md'), 'Regla de redes.\n');
  }
}

/** Seeds the space's settings before the app opens it, as an earlier session of the author would have left them. */
function seed(space, settings) {
  mkdirSync(path.join(space, '.vivarium'), { recursive: true });
  writeFileSync(path.join(space, SETTINGS), JSON.stringify(settings));
}

async function withSkillsChat({ models, modes }, body) {
  const space = makeChatSpace([['skills', 'skills']]);
  addSocialSkills(space);
  seed(space, { ...(models ? { models } : {}), skills: modes });
  const claude = fakeClaude({ review: 'chat-skills' });
  const codex = models ? installCodex(claude, 'connected', [], { answer: 'Usé voz-de-la-autora.' }) : null;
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

const MODES = { 'voz-de-la-autora': 'always', 'bocetos-privado': 'never' };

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
    assert.doesNotMatch(line, /bocetos-privado|voz-de-la-autora/, 'and only the ones that were read');

    const index = claude.read('skills-index');
    assert.ok(index.length <= 1560, `the skills part of the prompt is short (${index.length})`);
    assert.match(index, /read_skill when its description fits/);
    assert.match(index, /say in your answer which skills you used/);
    assert.match(index, /At the start of this turn, read these with read_skill: voz-de-la-autora\./);
    assert.match(index, /\n- oficio-narrativo: Úsala al escribir, reescribir o revisar ficción/);
    assert.match(index, /\n- voz-de-la-autora: La voz de la autora/);
    assert.doesNotMatch(index, /bocetos-privado/, 'a skill set to «Nunca» is not in the prompt');
    const listed = JSON.parse(claude.read('skills-listed')).skills;
    assert.deepEqual(listed.map(({ name, source, mode }) => [name, source, mode]), [
      ['oficio-narrativo', 'space', 'whenNeeded'], ['voz-de-la-autora', 'space', 'always'],
    ]);
    assert.match(claude.read('skill-read'), /Regla 8: cada observación con su cita\./);
    assert.equal(claude.read('skill-reference'), 'Regla 10: di qué has puesto tú.\n');
    assert.deepEqual(JSON.parse(claude.read('skills-refused')), [true, true, true, true, true, true],
      'a «Nunca» skill, two hidden ones, a script and two paths out are refused');
    assert.doesNotMatch(index, /redes|marca/, 'the skills hidden by their names are not in the prompt');
    assert.ok(listed.every(({ name }) => !/redes|marca/.test(name)), 'nor in list_skills');
    assert.deepEqual(skillFiles(space), before, 'no file of a skill changed');
  }));

test('agent-skills-6, agent-skills-11 · Codex gets the same index in its prompt and always runs without memories and hooks', () =>
  withSkillsChat({ models: { chat: 'codex' }, modes: MODES }, async (browser, space, claude, codex) => {
    await page(browser, 'click', 'Chat', 'panel');
    await waitForText(browser, 'Nueva conversación', 'panel');
    await sendChat(browser, '¿Qué falla en esta escena?');
    await waitForText(browser, 'Usé voz-de-la-autora.', 'panel');
    // The index is part of the fixed layer Codex gets as developer instructions, and no longer of the message.
    const instructions = codex.instructions();
    assert.match(instructions, /\n- oficio-narrativo: /);
    assert.match(instructions, /read these with read_skill: voz-de-la-autora\./);
    assert.doesNotMatch(instructions, /bocetos-privado/);
    assert.doesNotMatch(codex.prompt(), /The author keeps skills/);
  }));

/** U6 of the fourth review: scrolling the folded group into view moves the section, never the window's title bar. */
async function titleBarStaysWhenTheGroupIsBroughtIntoView(browser) {
  await browser.execute(() => {
    const group = document.querySelector('vv-skills-settings .hidden-group');
    group.setAttribute('open', '');
    group.open = true;
    group.scrollIntoView({ block: 'center' });
  });
  const seen = await browser.execute(() => ({
    bar: Math.round(document.querySelector('header.bar').getBoundingClientRect().top),
    page: document.scrollingElement.scrollTop,
    section: document.querySelector('main').scrollTop > 0,
  }));
  assert.deepEqual(seen, { bar: 0, page: 0, section: true }, 'only the section scrolls; the title bar stays at the top of the window');
}

test('agent-skills-12 · a skill with «redes» or «marca» in its name is hidden, the author can show it or hide another, and no run reads a hidden one', async () => {
  const space = makeChatSpace([['skills', 'skills']]);
  addSocialSkills(space);
  // Enough skills for the section to scroll: the window must keep its title bar when something is brought into view.
  for (let at = 0; at < 14; at += 1) {
    mkdirSync(path.join(space, 'skills', `apoyo-${String(at).padStart(2, '0')}`), { recursive: true });
    writeFileSync(path.join(space, 'skills', `apoyo-${String(at).padStart(2, '0')}`, 'SKILL.md'), '---\ndescription: Una skill de apoyo para llenar la lista.\n---\n\nApoyo.\n');
  }
  const before = skillFiles(space);
  let app;
  try {
    app = await launchApp(space);
    await waitForLibrary(app.browser);
    await openSection(app.browser, 'Skills', 'oficio-narrativo');
    const names = (rows) => rows.map(({ name }) => name);
    const rows = await eventually(() => skillRows(app.browser), (found) => found.length === 17, { message: 'the visible skills' });
    assert.deepEqual(names(rows).filter((name) => !name.startsWith('apoyo-')), ['bocetos-privado', 'oficio-narrativo', 'voz-de-la-autora'], 'the social-media skills are not among the visible ones');
    assert.deepEqual(await hiddenSkills(app.browser), {
      title: 'Ocultas (3)', names: ['metricas-redes-2026', 'piezas-marca-2026', 'planificar-redes-2026'],
    }, 'they wait in the folded group at the foot');
    await titleBarStaysWhenTheGroupIsBroughtIntoView(app.browser);
    await toggleSkill(app.browser, 'piezas-marca-2026', 'Mostrar');
    await eventually(() => savedSettings(space).hiddenSkills, (kept) => kept?.['piezas-marca-2026'] === false, { message: 'an explicit «Mostrar» is kept' });
    await eventually(() => skillRows(app.browser), (found) => found.length === 18, { message: 'the shown skill joins the list' });
    assert.equal((await hiddenSkills(app.browser)).title, 'Ocultas (2)');
    await toggleSkill(app.browser, 'oficio-narrativo', 'Ocultar');
    await eventually(() => savedSettings(space).hiddenSkills, (kept) => kept?.['oficio-narrativo'] === true, { message: 'a hidden choice is kept' });
    assert.deepEqual(savedSettings(space).hiddenSkills, { 'piezas-marca-2026': false, 'oficio-narrativo': true });
    assert.equal((await hiddenSkills(app.browser)).title, 'Ocultas (3)');
    await toggleSkill(app.browser, 'oficio-narrativo', 'Mostrar');
    await eventually(() => savedSettings(space).hiddenSkills, (kept) => !('oficio-narrativo' in (kept ?? {})), { message: 'what the default already says is not kept' });
    assert.deepEqual(skillFiles(space), before, 'no file inside skills/ changed');
  } finally {
    await app?.close();
    removeSpace(space);
  }
});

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
      ['voz-de-la-autora', 'whenNeeded', 'Modo de voz-de-la-autora'],
    ]);
    assert.deepEqual(rows[0].options, ['Siempre', 'Cuando haga falta', 'Nunca']);
    assert.match(rows[1].description, /^Úsala al escribir, reescribir o revisar ficción/);
    await chooseSkillMode(app.browser, 'voz-de-la-autora', 'Siempre');
    await eventually(() => savedSettings(space).skills, (modes) => modes?.['voz-de-la-autora'] === 'always', { message: 'the first mode kept' });
    await chooseSkillMode(app.browser, 'bocetos-privado', 'Nunca');
    await eventually(() => savedSettings(space).skills, (modes) => modes?.['voz-de-la-autora'] === 'always' && modes?.['bocetos-privado'] === 'never',
      { message: 'both modes kept in the space settings' });
    assert.deepEqual(savedSettings(space).skills, { 'voz-de-la-autora': 'always', 'bocetos-privado': 'never' });
    assert.deepEqual(skillFiles(space), before, 'no file inside skills/ changed');
    await chooseSkillMode(app.browser, 'bocetos-privado', 'Cuando haga falta');
    await eventually(() => savedSettings(space).skills, (modes) => !('bocetos-privado' in (modes ?? {})), { message: 'the default is not kept' });
    assert.deepEqual(savedSettings(space).skills, { 'voz-de-la-autora': 'always' });
    assert.deepEqual((await skillRows(app.browser)).map(({ name, value }) => [name, value]), [
      ['bocetos-privado', 'whenNeeded'], ['oficio-narrativo', 'whenNeeded'], ['voz-de-la-autora', 'always'],
    ]);
  } finally {
    await app?.close();
    removeSpace(space);
  }
});

// Bug review item 4: showing a hidden skill keeps the list on screen, the «Ocultas» group open and the keyboard on that skill's button.
test('agent-skills-13 · «Mostrar» in the open «Ocultas» group keeps the list, the group open and the focus on the skill', async () => {
  const space = makeChatSpace([['skills', 'skills']]);
  addSocialSkills(space);
  let app;
  try {
    app = await launchApp(space);
    await waitForLibrary(app.browser);
    await openSection(app.browser, 'Skills', 'oficio-narrativo');
    await eventually(() => hiddenSkills(app.browser), (group) => group?.title === 'Ocultas (3)', { message: 'the hidden group' });
    await app.browser.execute(() => {
      const group = document.querySelector('vv-skills-settings .hidden-group');
      group.open = true;
      group.setAttribute('open', '');
      window.__loading = 0;
      new MutationObserver(() => { if (document.querySelector('vv-skills-settings')?.textContent.includes('Cargando las skills')) window.__loading += 1; })
        .observe(document.querySelector('vv-skills-settings'), { subtree: true, childList: true, characterData: true });
    });
    await toggleSkill(app.browser, 'piezas-marca-2026', 'Mostrar');
    await eventually(() => hiddenSkills(app.browser), (group) => group?.title === 'Ocultas (2)', { message: 'one fewer hidden' });
    const after = await eventually(() => app.browser.execute(() => ({
      open: document.querySelector('vv-skills-settings .hidden-group')?.open ?? null,
      loading: window.__loading,
      focused: document.activeElement?.closest('.skill')?.querySelector('.name')?.textContent.trim() ?? document.activeElement?.tagName,
    })), (state) => state.focused === 'piezas-marca-2026', { message: 'the focus on the skill shown' });
    assert.equal(after.open, true, 'the group stays open');
    assert.equal(after.loading, 0, 'the list is never replaced by the loading line');
  } finally {
    await app?.close();
    removeSpace(space);
  }
});
