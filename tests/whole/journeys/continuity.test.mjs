// Continuity inside Vivarium, without a model: Salud finds the links that lead nowhere and says each file by its title, and the
// author's voice leaves as a skill file. The phrases a decision retired live in Cuaderno › Decisiones, not in Salud (owner's
// design of 13 December, REVISION2 S12).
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
import { eventually, openWork, page, waitForLibrary, chooseFromSpaceMenu } from '../support/ui.mjs';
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

/** The items of Salud in Ajustes: each row's heading and line. */
const items = (browser) => browser.execute(() => [...document.querySelectorAll('vv-health-settings ki-list-item')]
  .map((row) => row.textContent.replace(/\s+/g, ' ').trim()));

/** Presses the button of the item of Salud that reads `text`, as the author does after scrolling to it. */
function openItem(browser, text) {
  return browser.execute((wanted) => {
    const row = [...document.querySelectorAll('vv-health-settings ki-list-item')].find((item) => item.textContent.includes(wanted));
    if (!row) throw new Error(`No item for ${wanted}`);
    row.scrollIntoView({ block: 'center' });
    row.querySelector('ki-button').shadowRoot.querySelector('button').click();
  }, text);
}

async function openHealth(browser) {
  const main = await browser.getWindowHandle();
  await chooseFromSpaceMenu(browser, 'Ajustes');
  await eventually(() => browser.getWindowHandles(), (handles) => handles.includes('settings'));
  await browser.switchToWindow('settings');
  await eventually(() => page(browser, 'find', 'Modelos y salud'), (hits) => hits.length > 0);
  await page(browser, 'click', 'Modelos y salud');
  await eventually(() => items(browser), (found) => found.some((item) => item.startsWith('Enlaces')), { message: 'the items of Salud' });
  return main;
}

test('continuity-1 · Salud says a file whose links lead nowhere by its title, opens it, and leaves the retired phrases to the Cuaderno', async (t) => {
  const space = decisionSpace();
  const logs = mkdtempSync(path.join(tmpdir(), 'vivarium-opener-'));
  const claude = fakeClaude({ state: 'connected' });
  const env = { ...claude.env, ...openerEnv(logs) };
  writeLinkedFiles(space);
  mkdirSync(path.join(space, 'tidewater/branches/ep3-harvest-festival'), { recursive: true });
  writeFileSync(path.join(space, 'tidewater/branches/ep3-harvest-festival/notes.md'), '---\ntype: Reference\ntitle: Notas de la cala\n---\n\nVer [nada](nada.md).\n');
  writeFileSync(path.join(space, 'tidewater/outline.md'), '---\ntype: Outline\n---\n\nEl faro se apaga. Ver [el plan](plan.md).\n');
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
  // REVISION3 T7: the files of one tree whose links lead nowhere are one row, which unfolds into the list.
  await eventually(() => items(app.browser), (list) => list.some((item) => item.includes('2 textos tienen enlaces que no llevan a ningún sitio.Ver')), { message: 'the group of the tree' });
  await openItem(app.browser, '2 textos tienen enlaces');
  const found = await eventually(() => items(app.browser), (list) => list.some((item) => item.includes('Notas de la cala')), { message: 'the notes of the tree' });
  // Each row reads its heading, its line and its button.
  assert.ok(found.includes('Enlaces que no llevan a ningún sitio en tu espacio «Guía» tiene 2 enlaces que no llevan a ningún sitio.Abrir'), found.join(' | '));
  // The notes of an episode are not a branch the editor can show: their button shows them in the Finder instead.
  assert.ok(found.some((item) => /en «Tidewater» «Notas de la cala» tiene un enlace que no lleva a ningún sitio\.Mostrar en el Finder$/.test(item)), found.join(' | '));
  const all = found.join(' ');
  assert.ok(!/\.md\b|escritura\/|siguen contando|Frase retirada/.test(all), 'no path, no file name, no retired phrase in Salud');
  assert.ok(!found.some((item) => item.includes('oficio')), 'a good heading with accents is not a finding');
  // A document of the tree is called by its name in Vivarium, and opens in the window that has the work.
  assert.ok(found.some((item) => item.includes('«Escaleta» tiene un enlace que no lleva a ningún sitio.')), found.join(' | '));
  await openItem(app.browser, '«Escaleta»');
  await app.browser.switchToWindow(main);
  await eventually(() => page(app.browser, 'shownText', 'editor'), (shown) => shown?.includes('El faro se apaga'), { message: 'the Escaleta opened' });
  // With the library on screen, no work is open: the button opens the work first, then the place (polish 5, continuity-open-other-work).
  await app.browser.switchToWindow(main);
  await chooseFromSpaceMenu(app.browser, 'Biblioteca');
  await waitForLibrary(app.browser);
  await app.browser.switchToWindow('settings');
  await openItem(app.browser, '«Escaleta»');
  await app.browser.switchToWindow(main);
  await eventually(() => page(app.browser, 'shownText', 'editor'), (shown) => shown?.includes('El faro se apaga'), { message: 'the work opened and the Escaleta with it' });
  // The guide has no screen of its own: it opens in the program the Mac assigns.
  await app.browser.switchToWindow('settings');
  await openItem(app.browser, '«Guía»');
  const requests = await eventually(() => openerRequests(env), (list) => list.length > 0, { message: 'the request to the Mac' });
  assert.deepEqual(requests.map((request) => request.kind), ['open']);
  assert.ok(requests[0].target.endsWith(`/${GUIDE}`), requests[0].target);
  // The episode's notes are shown in the Finder, found by the engine in the tree.
  await openItem(app.browser, 'Notas de la cala');
  const shown = await eventually(() => openerRequests(env), (list) => list.length > 1, { message: 'the notes shown in the Finder' });
  assert.equal(shown[1].kind, 'reveal');
  assert.ok(shown[1].target.endsWith('/tidewater/branches/ep3-harvest-festival/notes.md'), shown[1].target);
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
