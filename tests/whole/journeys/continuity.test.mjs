// Continuity inside Vivarium, without a model: Salud finds the phrases a decision retired in every text the team
// reads and the links that lead nowhere, and the author's voice leaves as a skill file.
import assert from 'node:assert/strict';
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { test } from 'node:test';
import { launchApp } from '../support/app.mjs';
import { openerEnv, openerRequests } from '../support/opener.mjs';
import { authorFiles, decisionSpace } from '../support/plot-decisions.mjs';
import { fakeClaude } from '../support/claude-review.mjs';
import { openSection } from '../support/settings.mjs';
import { snapshot, snapshotDiff, removeSpace } from '../support/space.mjs';
import { eventually, openWork, page, waitForLibrary } from '../support/ui.mjs';
import { CURRENT, launchVoice, LOG, LOG_LINES, makeVoiceSpace } from '../support/voice.mjs';

const GUIDE = 'escritura/guia.md';

/** The files the author keeps beside her works: one heading with accents, and a guide that links to it. */
function writeLinkedFiles(space) {
  mkdirSync(path.join(space, 'escritura'), { recursive: true });
  writeFileSync(path.join(space, 'escritura/oficio.md'), '# El oficio\n\n## Más allá del río\n\nTexto.\n');
  writeFileSync(path.join(space, GUIDE), [
    '# Guía',
    '',
    'Ver [el apartado](oficio.md#mas-alla-del-rio) y [con acentos](oficio.md#Más-allá-del-río).',
    '',
    'Pero [un apartado perdido](oficio.md#no-existe) y [un archivo perdido](falta.md).',
    '',
  ].join('\n'));
}

/** What a group of Salud shows: its name, and the lines under it. */
const groups = (browser) => browser.execute(() => [...document.querySelectorAll('vv-health-groups ki-list')].map((list) => ({
  title: list.querySelector('strong').textContent.trim(),
  items: [...list.querySelectorAll('ki-list-item')].slice(1).map((item) => item.textContent.replace(/\s+/g, ' ').trim()),
})));

/** Presses «Abrir» in the group of the document called `title`, as the author does after scrolling to it. */
function openGroup(browser, title) {
  return browser.execute((name) => {
    const list = [...document.querySelectorAll('vv-health-groups ki-list')].find((item) => item.querySelector('strong').textContent.trim() === name);
    if (!list) throw new Error(`No group for ${name}`);
    list.scrollIntoView({ block: 'center' });
    list.querySelector('ki-button').shadowRoot.querySelector('button').click();
  }, title);
}

async function openHealth(browser) {
  const main = await browser.getWindowHandle();
  await page(browser, 'click', 'Ajustes', 'navigator');
  await eventually(() => browser.getWindowHandles(), (handles) => handles.includes('settings'));
  await browser.switchToWindow('settings');
  await eventually(() => page(browser, 'find', 'Modelos y salud'), (hits) => hits.length > 0);
  await page(browser, 'click', 'Modelos y salud');
  await eventually(() => groups(browser), (found) => found.length > 0, { message: 'the groups of Salud' });
  return main;
}

test('continuity-1 · Salud lists a retired phrase in a root and a broken heading, and opens them', async (t) => {
  const space = decisionSpace();
  const logs = mkdtempSync(path.join(tmpdir(), 'vivarium-opener-'));
  const claude = fakeClaude({ state: 'connected' });
  const env = { ...claude.env, ...openerEnv(logs) };
  writeLinkedFiles(space);
  const before = authorFiles(space);
  const app = await launchApp(space, { env });
  t.after(async () => {
    try {
      await app.close();
    } finally {
      claude.close();
      removeSpace(space);
      rmSync(logs, { recursive: true, force: true });
    }
  });
  await openWork(app.browser);
  const main = await openHealth(app.browser);
  const found = await groups(app.browser);
  const iris = found.find((group) => group.title === 'Iris');
  assert.ok(iris, `the root Iris in ${JSON.stringify(found.map((group) => group.title))}`);
  assert.match(iris.items[0], /«En el muelle, Iris esperaba con Nora hasta que salía el ferry\.».*Frase retirada: «Iris esperaba con Nora» · párrafo 1/);
  assert.ok(found.some((group) => group.title === 'Escaleta'), 'the outline tells it too');
  assert.ok(!found.some((group) => group.title.includes('Nora espera sola')), 'the decision itself is not a place');
  const guide = found.find((group) => group.title === GUIDE);
  assert.deepEqual(guide?.items, [
    '«un apartado perdido» apunta a oficio.md#no-existe, y ese apartado ya no está',
    '«un archivo perdido» apunta a falta.md, que ya no está',
  ]);
  assert.ok(!found.some((group) => group.title === 'escritura/oficio.md'), 'a good heading with accents is not a finding');
  // The root opens in the window that has the work.
  await openGroup(app.browser, 'Iris');
  await app.browser.switchToWindow(main);
  await eventually(() => page(app.browser, 'shownText', 'editor'), (shown) => shown?.includes('Iris esperaba con Nora hasta que salía el ferry'), { message: 'the root Iris opened' });
  // The guide has no screen of its own: it opens in the program the Mac assigns.
  await app.browser.switchToWindow('settings');
  await openGroup(app.browser, GUIDE);
  const requests = await eventually(() => openerRequests(env), (list) => list.length > 0, { message: 'the request to the Mac' });
  assert.deepEqual(requests.map((request) => request.kind), ['open']);
  assert.ok(requests[0].target.endsWith(`/${GUIDE}`), requests[0].target);
  assert.deepEqual(authorFiles(space), before, 'Salud changes no file');
  assert.equal(claude.saw('claude-run'), false, 'no model was asked');
});

test('continuity-2 · exporting the voice writes a SKILL.md with the voice and its log as the Registro', async (t) => {
  const space = makeVoiceSpace();
  const out = mkdtempSync(path.join(tmpdir(), 'vivarium-skill-'));
  const target = path.join(out, 'SKILL.md');
  const app = await launchVoice(space, { env: { VIVARIUM_DEBUG_SAVE_SKILL: target } });
  t.after(async () => {
    try {
      await app.close();
    } finally {
      removeSpace(space);
      rmSync(out, { recursive: true, force: true });
    }
  });
  await waitForLibrary(app.browser);
  const before = snapshot(space);
  await openSection(app.browser, 'Voz', 'Exportar tu voz como skill');
  await page(app.browser, 'click', 'Exportar como skill…', null);
  await eventually(() => existsSync(target), Boolean, { message: 'the file written' });
  const skill = readFileSync(target, 'utf8');
  const voice = readFileSync(path.join(space, CURRENT), 'utf8').split('\n---\n').slice(1).join('\n---\n').trim();
  const log = LOG_LINES.map(([date, text]) => `- ${date} · current · ${text}`).join('\n');
  assert.match(skill, /^---\nname: "voz-[a-z0-9-]+"\ndescription: "Úsala siempre que se escriba, reescriba, continúe o revise un texto de [^"]+, para que suene a la autora y para revisarlo sin quitarle la voz\."\n---\n\n/);
  const body = skill.slice(skill.indexOf('\n---\n\n') + 6);
  assert.equal(body, `${voice}\n\n## Registro\n\n${log}\n`);
  const shown = await eventually(() => page(app.browser, 'shownText', null), (text) => text?.includes('Guardada como SKILL.md'), { message: 'the confirmation' });
  assert.match(shown, /Guardada como SKILL\.md en «vivarium-skill-[^»]+»\./);
  assert.deepEqual(snapshotDiff(before, snapshot(space)), '', 'the space is left as it was');
  assert.ok(!existsSync(path.join(space, 'SKILL.md')));
  assert.ok(existsSync(path.join(space, LOG)));
});
