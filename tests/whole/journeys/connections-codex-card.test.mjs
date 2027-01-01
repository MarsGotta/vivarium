// gdd:codex-card-1, codex-card-2
// Owner decision of 2026-12-11: ConexionesVacia and Bienvenida draw the Codex card always, so it shows when the command is missing.
import assert from 'node:assert/strict';
import { mkdtempSync, realpathSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { test } from 'node:test';
import { launchApp } from '../support/app.mjs';
import { fakeClaude } from '../support/claude-review.mjs';
import { openerEnv, openerRequests } from '../support/opener.mjs';
import { installCodex } from '../support/settings.mjs';
import { makeSpace, removeSpace, snapshot } from '../support/space.mjs';
import { eventually, page, waitForLibrary } from '../support/ui.mjs';
import { openConnectionsScreen } from '../support/settings.mjs';

async function withConnections(run, claude = 'connected') {
  const home = realpathSync(mkdtempSync(path.join(tmpdir(), 'vivarium-codex-card-')));
  const space = makeSpace({ root: home });
  const fake = fakeClaude({ state: claude });
  const env = { ...fake.env, HOME: home, ...openerEnv(home) };
  let app;
  try {
    app = await launchApp(space, { env });
    await waitForLibrary(app.browser);
    await openConnectionsScreen(app.browser);
    await run({ browser: app.browser, space, fake, env });
  } finally {
    await app?.close();
    fake.close();
    rmSync(home, { recursive: true, force: true });
    removeSpace(space);
  }
}

const card = (browser) => browser.execute(() => document.querySelector('vv-codex-card')?.innerText.replace(/\s+/g, ' ').trim() ?? '');

test('codex-card-1 · the Codex card is there when the command is missing, and Continuar needs only Claude', () =>
  withConnections(async ({ browser }) => {
    await eventually(() => card(browser), (text) => text.includes('No instalado'), { message: 'the missing card' });
    assert.equal(await card(browser), 'Codex No instalado Para usar tu cuenta de ChatGPT, Vivarium arranca Codex. No lo encontramos en este Mac. Instalar Codex Ya lo tengo');
    const names = await browser.execute(() => [...document.querySelectorAll('vv-claude-card, vv-codex-card, vv-dictation-card')].map((item) => item.localName));
    assert.deepEqual(names, ['vv-claude-card', 'vv-codex-card', 'vv-dictation-card'], 'three cards, always');
    await eventually(() => browser.execute(() => document.querySelector('.continue ki-button[variant="primary"]')?.hasAttribute('disabled')), (disabled) => disabled === false, { message: 'Claude connected enables Continuar' });
  }));

test('codex-card-2 · «Instalar Codex» opens the instructions and «Ya lo tengo» looks again', () =>
  withConnections(async ({ browser, space, fake, env }) => {
    await eventually(() => card(browser), (text) => text.includes('Instalar Codex'));
    const before = snapshot(space);
    await page(browser, 'click', 'Instalar Codex');
    const requests = await eventually(() => openerRequests(env), (list) => list.length > 0, { message: 'the request to the Mac' });
    assert.deepEqual(requests, [{ kind: 'url', target: 'https://developers.openai.com/codex/cli' }]);
    assert.deepEqual(snapshot(space), before, 'nothing is written');
    installCodex(fake, 'signedOut');
    await page(browser, 'click', 'Ya lo tengo');
    await eventually(() => card(browser), (text) => text.includes('Sin conectar') && text.includes('Conectar'), { message: 'the card as it is now' });
  }));

test('«Instalar Claude Code» asks the Mac for Anthropic’s instructions, the way Codex’s card does', () =>
  withConnections(async ({ browser, env }) => {
    await eventually(() => browser.execute(() => document.querySelector('vv-claude-card')?.innerText ?? ''), (text) => text.includes('Instalar Claude Code'), { message: 'the missing card' });
    await page(browser, 'click', 'Instalar Claude Code');
    const requests = await eventually(() => openerRequests(env), (list) => list.length > 0, { message: 'the request to the Mac' });
    assert.deepEqual(requests, [{ kind: 'url', target: 'https://code.claude.com/docs/en/setup' }]);
  }, 'missing'));
