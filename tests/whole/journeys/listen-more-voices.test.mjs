// gdd:listen-voices-1, listen-voices-2, listen-voices-3
import assert from 'node:assert/strict';
import { mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { test } from 'node:test';
import { PLAYER, listenApp, makeListenSpace, openListenPart, speechTrace, startListening } from '../support/listen.mjs';
import { openerEnv, openerRequests } from '../support/opener.mjs';
import { removeSpace } from '../support/space.mjs';
import { eventually, page } from '../support/ui.mjs';

const MORE = 'Descargar más voces en Ajustes del sistema…';

async function withPlayer(t, run) {
  const space = makeListenSpace();
  const dir = mkdtempSync(path.join(tmpdir(), 'vivarium-voices-'));
  t.after(() => {
    removeSpace(space);
    rmSync(dir, { recursive: true, force: true });
  });
  const env = { ...openerEnv(dir), VIVARIUM_DEBUG_LISTEN_MORE: path.join(dir, 'more-voices') };
  const app = await listenApp(space, { env });
  t.after(() => app.close());
  await openListenPart(app.browser);
  await startListening(app.browser);
  await eventually(() => app.browser.execute((selector) => Boolean(document.querySelector(selector)), PLAYER), Boolean, { message: 'the player' });
  return run({ ...app, env, dir });
}

const voiceMenu = async (browser) => {
  await page(browser, 'click', 'Mónica', 'editor');
  return eventually(() => page(browser, 'menuItems'), (items) => items.some((item) => item.includes('Jorge')), { message: 'the voice menu' });
};

test('listen-voices-1 · the voice menu ends with «Descargar más voces en Ajustes del sistema…»', (t) => withPlayer(t, async ({ browser }) => {
  const items = await voiceMenu(browser);
  assert.deepEqual(items.filter((item) => /Mónica|Jorge|Descargar/.test(item)).map((item) => item.replace(/\s+/g, ' ').trim().replace(/ España$/, '')),
    ['Mónica', 'Jorge', MORE]);
  // EstadosOficio draws a line between the voices and the way to System Settings; Kimen draws none between two groups.
  assert.deepEqual(await browser.execute(() => [...document.querySelector('ki-menu[anchor="listen-voice"]').children]
    .map((part) => [part.localName, part.localName === 'ki-divider' && part.getBoundingClientRect().height > 0])),
  [['ki-menu-group', false], ['ki-divider', true], ['ki-menu-group', false]]);
  assert.deepEqual(await browser.execute(() => [...document.querySelectorAll('ki-menu[anchor="listen-voice"] ki-menu-group')]
    .map((group) => [...group.querySelectorAll('ki-menu-item')].map((item) => item.textContent.trim()))),
  [['Mónica', 'Jorge'], [MORE]]);
}));

test('listen-voices-2 · the last item opens the Spoken Content pane and the reading goes on', (t) => withPlayer(t, async ({ browser, env, ...app }) => {
  await voiceMenu(browser);
  const before = speechTrace(app).length;
  await page(browser, 'click', MORE);
  const requests = await eventually(() => openerRequests(env), (list) => list.length > 0, { message: 'the request to the Mac' });
  assert.deepEqual(requests, [{ kind: 'settings', target: 'x-apple.systempreferences:com.apple.Accessibility-Settings.extension?SpokenContent' }]);
  assert.equal(await browser.execute((selector) => Boolean(document.querySelector(selector)), PLAYER), true, 'the player is still open');
  assert.ok(speechTrace(app).length >= before);
  assert.equal((await page(browser, 'find', 'Mónica', 'editor')).length > 0, true, 'the chosen voice is unchanged');
}));

test('listen-voices-3 · the window coming back reads the voices again', (t) => withPlayer(t, async ({ browser, dir }) => {
  writeFileSync(path.join(dir, 'more-voices'), '');
  await browser.execute(() => window.dispatchEvent(new Event('focus')));
  await page(browser, 'click', 'Mónica', 'editor');
  const items = await eventually(() => page(browser, 'menuItems'), (list) => list.some((item) => item.includes('Paulina')), { message: 'the new voice' });
  assert.ok(items.some((item) => item.includes('Paulina')));
}));
