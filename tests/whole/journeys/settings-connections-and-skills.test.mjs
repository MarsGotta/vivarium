// The Ajustes of the design round (PropEstados cell 8 and the diagnosis, item 13 and 24): Conexiones always shows Claude, Codex and
// the local dictation with the state of each; «Pulir mi voz» lives only in Voz; the skills of redes/ and marca/ are outside
// Vivarium and not listed; and the window reads at 13 points.
import assert from 'node:assert/strict';
import { mkdirSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { launchApp } from '../support/app.mjs';
import { fakeClaude } from '../support/claude-review.mjs';
import { makeReviewSpace } from '../support/review-comments.mjs';
import { goToSection, installCodex, openSection, skillRows } from '../support/settings.mjs';
import { removeSpace } from '../support/space.mjs';
import { eventually, waitForLibrary } from '../support/ui.mjs';

const rows = (browser) => browser.execute(() => [...document.querySelectorAll('vv-connections-settings .line')].map((line) => ({
  text: line.textContent.replace(/\s+/g, ' ').trim(),
  buttons: [...line.querySelectorAll('ki-button')].map((button) => button.textContent.trim()),
})));

async function withSettings({ codex }, run) {
  const space = makeReviewSpace();
  for (const name of ['oficio', 'redes-calendario', 'marca']) {
    const folder = path.join(space, 'skills', name);
    mkdirSync(folder, { recursive: true });
    writeFileSync(path.join(folder, 'SKILL.md'), `---\nname: ${name}\ndescription: Una skill de ${name}.\n---\n\n# ${name}\n`);
  }
  const claude = fakeClaude();
  if (codex) installCodex(claude);
  let app;
  try {
    app = await launchApp(space, { env: claude.env });
    await waitForLibrary(app.browser);
    await openSection(app.browser, 'Conexiones', 'Vivarium nunca lee ni guarda tus credenciales');
    await run(app.browser);
  } finally {
    await app?.close();
    claude.close();
    removeSpace(space);
  }
}

test('settings-8 · Conexiones shows Claude, Codex and the local dictation, each with its state and its action', () => withSettings({ codex: false }, async (browser) => {
  const found = await eventually(() => rows(browser), (lines) => lines.length === 3 && lines.every((line) => !line.text.includes('Comprobando')), { message: 'the three connections' });
  assert.ok(found[0].text.startsWith('Claude') && found[0].text.includes('con Claude Code'));
  assert.ok(found[1].text.startsWith('Codex') && found[1].text.includes('con tu cuenta de ChatGPT') && found[1].text.includes('No instalado'));
  assert.deepEqual(found[1].buttons, ['Instalar'], 'Codex offers its install when the command is not there');
  assert.ok(found[2].text.startsWith('Dictado local') && /\d+ ?(MB|GB)/.test(found[2].text) && found[2].text.includes('Sin descargar'));
  assert.deepEqual(found[2].buttons, ['Descargar']);
}));

test('settings-8 · with Codex installed and connected its row says so, and offers nothing', () => withSettings({ codex: true }, async (browser) => {
  const found = await eventually(() => rows(browser), (lines) => lines.length === 3 && /Codex.*Conectada/.test(lines[1].text), { message: 'Codex connected' });
  assert.deepEqual(found[1].buttons, []);
}));

test('settings-9 · «Pulir mi voz» is only in Voz, the skills outside Vivarium are not listed and Ajustes reads at 13 points', () => withSettings({ codex: false }, async (browser) => {
  await goToSection(browser, 'Modelos y salud', 'Qué modelo hace cada tarea');
  assert.ok(!(await browser.execute(() => document.querySelector('main').textContent)).includes('Pulir mi voz'), 'Modelos no longer holds it');
  await goToSection(browser, 'Voz', 'Pulir mi voz');
  await goToSection(browser, 'Skills', 'oficio');
  const names = await eventually(() => skillRows(browser), (list) => list.length > 0, { message: 'the skills listed' });
  assert.deepEqual(names.map(({ name }) => name), ['oficio'], 'redes/ and marca/ skills stay out');
  for (const section of ['Conexiones', 'Modelos y salud', 'Skills', 'Dictado', 'Espacio de autoría']) {
    await goToSection(browser, section, section === 'Skills' ? 'oficio' : section === 'Modelos y salud' ? 'Qué modelo hace cada tarea' : section);
    const small = await browser.execute(() => {
      const walker = document.createTreeWalker(document.querySelector('main'), NodeFilter.SHOW_TEXT);
      const found = [];
      for (let node = walker.nextNode(); node; node = walker.nextNode()) {
        if (!node.textContent.trim()) continue;
        const size = parseFloat(getComputedStyle(node.parentElement).fontSize);
        if (size < 13) found.push(`${node.textContent.trim().slice(0, 30)}: ${size}`);
      }
      return found;
    });
    assert.deepEqual(small, [], `${section}: no text under 13 points`);
  }
}));
