// gdd:real-17 real-18 real-19 real-20 real-27
// Bringing in the whole author space: the plan of every work it holds, with the kit and the name of each and the
// name of the space; what confirming it makes; and the guides of the craft the chat reads where they are. The
// fixture "labelled-space" holds invented text only.
import assert from 'node:assert/strict';
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { launchApp } from '../support/app.mjs';
import { libraryReady, press, screenText } from '../support/bring-in.mjs';
import { fakeClaude, waitForText } from '../support/claude-review.mjs';
import { makeChatSpace, sendChat } from '../support/chat.mjs';
import { openComments } from '../support/review-comments.mjs';
import { iso, NOW } from '../support/resume.mjs';
import { chooseSkillMode, openSection, savedSettings, skillRows } from '../support/settings.mjs';
import { makeSpace, removeSpace, snapshot } from '../support/space.mjs';
import { eventually, page, waitForLibrary } from '../support/ui.mjs';

const read = (space, ...parts) => readFileSync(path.join(space, ...parts), 'utf8');
const TITLE = 'Traer un árbol existente';
/** The files of the author: everything but what the app keeps in its own `.vivarium/` folder. */
const authorFiles = (space) => Object.fromEntries(Object.entries(snapshot(space)).filter(([name]) => !name.includes('.vivarium')));

/** What the plan shows of each work: its name, its kit, how many files it holds and whether it is brought in. */
const planned = (browser) => browser.execute(() => [...document.querySelectorAll('vv-space-step .work:not(.header)')].map((row) => {
  const title = row.querySelector('.who ki-input');
  const select = row.querySelector('.kit ki-select');
  const chosen = select ? [...select.querySelectorAll('ki-option')].find((option) => (option.getAttribute('value') ?? option.value) === select.value) : null;
  return {
    name: title ? title.value : row.querySelector('.name-text')?.textContent.trim(),
    kit: select ? (chosen?.textContent.trim() ?? '') : row.querySelector('.kit span')?.textContent.trim(),
    files: row.querySelector('[role="cell"]:nth-child(3)')?.textContent.trim(),
    included: row.querySelector('.include ki-switch')?.checked ?? true,
  };
}));

/** Writes in a field of the plan and commits it, as the author does by leaving it. */
async function commit(browser, label, value) {
  await eventually(() => browser.execute((name, text) => {
    const field = [...document.querySelectorAll('vv-space-step ki-input')].find((f) => f.getAttribute('label') === name);
    if (!field) return false;
    field.value = text;
    field.dispatchEvent(new Event('input', { bubbles: true, composed: true }));
    field.dispatchEvent(new Event('change', { bubbles: true, composed: true }));
    return true;
  }, label, value), Boolean, { message: `the field "${label}"` });
}

/** Chooses an option in a select of the plan. */
async function choose(browser, label, option) {
  await eventually(() => browser.execute((name, text) => {
    const select = [...document.querySelectorAll('vv-space-step ki-select')].find((s) => (s.label ?? s.getAttribute('label')) === name);
    const found = [...(select?.querySelectorAll('ki-option') ?? [])].find((o) => o.textContent.trim() === text);
    if (!select || !found) return false;
    select.value = found.getAttribute('value') ?? found.value;
    select.dispatchEvent(new Event('change', { bubbles: true, composed: true }));
    return true;
  }, label, option), Boolean, { message: `choosing "${option}" in "${label}"` });
}

const toggle = (browser, name) => browser.execute((label) => {
  const found = [...document.querySelectorAll('vv-space-step ki-switch')].find((s) => s.getAttribute('aria-label') === label);
  if (!found) return false;
  found.checked = !found.checked;
  found.dispatchEvent(new Event('change', { bubbles: true, composed: true }));
  return true;
}, name);

const confirmDisabled = (browser) => browser.execute(() => {
  const found = [...document.querySelectorAll('vv-space-step ki-button')].find((b) => b.textContent.trim() === 'Traer el espacio');
  return found?.shadowRoot.querySelector('button').disabled;
});

test('real-17, real-18, real-19, real-20 · the plan lists every work with its kit and name, asks what no label says, and confirming makes them', async () => {
  const space = makeSpace({ from: 'labelled-space' });
  const claude = fakeClaude({ state: 'connected', review: 'migration' });
  const before = snapshot(space);
  const app = await launchApp(space, { env: { ...claude.env, VIVARIUM_DEBUG_NOW: iso(NOW) } });
  const { browser } = app;
  try {
    await libraryReady(browser);
    await press(browser, TITLE);
    await waitForText(browser, 'Esto es lo que hay en tu espacio');
    // real-17: each work with its kit and its name, and the name of the space, with nothing written.
    const works = await eventually(() => planned(browser), (rows) => rows.length === 7, { message: 'the seven works of the space' });
    assert.deepEqual(works.map(({ name, kit, included }) => [name, kit, included]), [
      ['Noria', 'Narrativa larga', true],
      ['Apunte suelto', 'Elige una clase', false],
      ['Te vi aparecer', 'Elige una clase', false],
      ['Una carta sin sobre', 'Texto breve', true],
      ['Cuentos del puerto', 'Texto breve', true],
      ['Poemas', 'Poemario', true],
      ['Prosa poetica', 'Texto breve', true],
    ]);
    assert.equal(await browser.execute(() => document.querySelector('vv-space-step ki-input[label="Nombre del espacio"]').value), 'Noria');
    assert.match(await screenText(browser), /Esto no se toca: AGENTS\.md, marca\/, output\/, redes\/\./);
    assert.match(await screenText(browser), /El chat puede leer estas guías donde están: escritura\/guia-narrativa\.md, origen\.md/);
    assert.deepEqual(snapshot(space), before, 'the plan wrote something');
    // real-19: the two copies of one text, and the loose one left out while they are the same.
    assert.match(await screenText(browser), /obras\/Te vi aparecer\.md obras\/prosa-poetica\/te-vi-aparecer\.md El texto es el mismo\./);
    // real-18: a work nothing names asks for its kit, and the plan cannot be confirmed until it is chosen.
    assert.equal(await confirmDisabled(browser), false);
    assert.equal(await toggle(browser, 'Traer Apunte suelto'), true);
    await eventually(() => confirmDisabled(browser), (disabled) => disabled === true, { message: 'the plan waiting for a kit' });
    await choose(browser, 'Clase de escrito de Apunte suelto', 'Texto breve');
    await eventually(() => confirmDisabled(browser), (disabled) => disabled === false, { message: 'the plan ready' });
    await commit(browser, 'Nombre del espacio', 'Rio Barrera');
    await commit(browser, 'Nombre de Poemas', 'Poemas del mar');
    await eventually(() => planned(browser), (rows) => rows.some((row) => row.name === 'Poemas del mar'), { message: 'the new name of the poems' });
    // real-20: confirming names the space and makes a work of each folder of texts; the novel goes on.
    await press(browser, 'Traer el espacio');
    await waitForText(browser, 'Ver el plan');
    await eventually(() => {
      try {
        return read(space, 'prosa-poetica', 'archive', 'index.md');
      } catch {
        return null;
      }
    }, Boolean, { message: 'the last folder of texts converted', timeout: 30_000 });
    await eventually(() => snapshot(space), (now) => ['poemas', 'cuentos', 'prosa-poetica', 'una-carta', 'apunte-suelto'].every((id) => now[`${id}/archive/index.md`]),
      { message: 'every work of texts converted', timeout: 30_000 });
    assert.match(read(space, 'vivarium.yml'), /\nname: "Rio Barrera"\n/);
    assert.match(read(space, 'poemas', 'index.md'), /title: "Poemas del mar"[\s\S]*x-vivarium-kit: poetry/);
    assert.match(read(space, 'cuentos', 'index.md'), /title: "Cuentos del puerto"[\s\S]*x-vivarium-kit: short-prose/);
    assert.match(read(space, 'poemas', 'branches', 'marea.md'), /x-vivarium-level: poema[\s\S]*La sal en los dedos,\nel nombre en la espuma\.\n$/);
    assert.equal(read(space, 'poemas', 'archive', 'marea.md'), read(space, 'poemas', 'archive', 'marea.md'));
    const after = snapshot(space);
    for (const kept of ['marca/guia.md', 'redes/plan.md', 'output/a.md', 'AGENTS.md', 'escritura/guia-narrativa.md', 'origen.md']) {
      assert.equal(after[kept], before[kept], `${kept} changed`);
    }
    // The README of `obras/` describes works that are not there any more: it is archived with the first of them.
    assert.equal(after['obras/README.md'], undefined, 'the README is not left where the works were');
    assert.ok(Object.entries(after).some(([name, hash]) => name.endsWith('/archive/obras-readme.md') && hash === before['obras/README.md']), 'the README is in the archive');
    assert.ok(after['obras/Te vi aparecer.md'], 'the copy left out stays where it was');
    assert.ok(!after['obras/poemas/marea.md'], 'the poem moved to the archive of its work');
    // The novel is still to be proposed: nothing of it was made.
    assert.ok(!Object.keys(after).some((name) => name.startsWith('noria/roots/')));
    // The library names the space as the author named it, and lists the new works.
    await press(browser, 'Atrás');
    await waitForText(browser, 'Rio Barrera', 'library');
    await waitForText(browser, 'Poemas del mar', 'library');
  } finally {
    await app.close();
    claude.close();
    removeSpace(space);
  }
});

const seed = (space, settings) => {
  mkdirSync(path.join(space, '.vivarium'), { recursive: true });
  writeFileSync(path.join(space, '.vivarium/space.json'), JSON.stringify(settings));
};

const GUIDES = [['guides/escritura', 'escritura'], ['guides/origen.md', 'origen.md'], ['guides/AGENTS.md', 'AGENTS.md'], ['guides/marca', 'marca']];

test('real-27 · the chat reads the guides of the craft where they are and nothing that addresses other agents', async () => {
  const space = makeChatSpace(GUIDES);
  seed(space, { skills: { 'escritura/recursos': 'never', 'escritura/guia-narrativa': 'always' } });
  const claude = fakeClaude({ review: 'chat-guides' });
  const before = authorFiles(space);
  let app;
  try {
    app = await launchApp(space, { env: claude.env });
    await openComments(app.browser);
    await page(app.browser, 'click', 'Chat', 'panel');
    await waitForText(app.browser, 'Nueva conversación', 'panel');
    await sendChat(app.browser, '¿Qué dice mi guía?');
    await waitForText(app.browser, 'Usé escritura/guia-narrativa.', 'panel');
    const listed = JSON.parse(claude.read('guides-listed')).skills;
    assert.deepEqual(listed.map(({ name, kind, mode }) => [name, kind, mode]), [
      ['escritura/guia-narrativa', 'guide', 'always'],
      ['origen', 'guide', 'whenNeeded'],
    ]);
    const index = claude.read('guides-index');
    assert.match(index, /read these with read_skill: escritura\/guia-narrativa\./);
    assert.match(index, /\n- origen: De dónde sale cada archivo\./);
    assert.doesNotMatch(index, /AGENTS|marca|recursos/);
    assert.match(claude.read('guide-read'), /Cierra la escena en el gesto/);
    assert.match(claude.read('guide-origin'), /De dónde sale cada archivo/);
    assert.deepEqual(JSON.parse(claude.read('guides-refused')), [true, true, true, true]);
    assert.deepEqual(authorFiles(space), before, 'reading a guide changed a file');
  } finally {
    await app?.close();
    claude.close();
    removeSpace(space);
  }
});

test('real-27 · Ajustes lists each guide among the skills with the same modes, kept in the space settings, and no file moves', async () => {
  const space = makeChatSpace(GUIDES);
  seed(space, { skills: { 'escritura/recursos': 'never', 'escritura/guia-narrativa': 'always' } });
  const before = authorFiles(space);
  let app;
  try {
    app = await launchApp(space);
    await waitForLibrary(app.browser);
    await openSection(app.browser, 'Skills', 'escritura/guia-narrativa');
    const rows = await eventually(() => skillRows(app.browser), (found) => found.length === 3, { message: 'the three guides' });
    assert.deepEqual(rows.map(({ name, value }) => [name, value]), [
      ['escritura/guia-narrativa', 'always'], ['escritura/recursos', 'never'], ['origen', 'whenNeeded'],
    ]);
    assert.match(rows[2].description, /^Guía · De dónde sale cada archivo/);
    await chooseSkillMode(app.browser, 'origen', 'Siempre');
    await eventually(() => savedSettings(space).skills, (modes) => modes?.origen === 'always', { message: 'the mode of a guide kept' });
    assert.equal(read(space, 'origen.md'), '# Origen\n\nDe dónde sale cada archivo.\n');
    assert.deepEqual(authorFiles(space), before, 'choosing a mode moved or changed a guide');
  } finally {
    await app?.close();
    removeSpace(space);
  }
});
