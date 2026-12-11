// gdd:consistency-1, consistency-2, consistency-3, consistency-4, consistency-5, consistency-6, consistency-7
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { waitForText } from '../support/claude-review.mjs';
import { openConnections, openPart2, waitForCheck, withConsistency } from '../support/consistency.mjs';
import { pressComprobar } from '../support/norm.mjs';
import { commentHighlights, LEAVES } from '../support/review-comments.mjs';
import { snapshot, text } from '../support/space.mjs';
import { closeWork, eventually, page } from '../support/ui.mjs';

test('consistency-1 · the Codex card delegates ChatGPT sign-in to Codex', () =>
  withConsistency({ codex: 'signedOut', failure: 'hold-login' }, async (browser, fake) => {
    await openConnections(browser);
    await eventually(() => browser.execute(() => Boolean(document.querySelector('vv-codex-card ki-button'))), Boolean);
    await browser.execute(() => document.querySelector('vv-codex-card ki-button').click());
    await waitForText(browser, 'Esperando al navegador');
    await eventually(() => fake.saw('login'), Boolean);
    fake.release();
    await waitForText(browser, 'Conectado');
  }));

for (const [kind, codex, failure, agent, notice] of [
  ['bible', 'connected', 'hold', 'codex', 'Codex'],
  // Owner decision of 2026-12-11 (A6, E50): the notice is an alert with the reason, not one plain sentence.
  ['knowledge', 'signedOut', undefined, 'claude', 'Codex está desconectado, así que la consistencia la hace Claude.'],
  ['bible', 'connected', 'codex', 'claude', 'Codex no pudo terminar la comprobación, así que la hace Claude.'],
  ['bible', 'apiKey', undefined, 'claude', 'Codex está desconectado, así que la consistencia la hace Claude.'],
]) {
  test(`consistency-2 to consistency-7 · ${agent} reads and checks ${kind} (${failure ?? codex})`, () =>
    withConsistency({ kind, codex, failure }, async (browser, fake) => {
      await openPart2(browser);
      const before = snapshot(fake.space);
      await pressComprobar(browser);
      await waitForCheck(browser, 'avisos de norma');
      if (failure === 'hold') {
        await waitForCheck(browser, 'Leyendo contra lo publicado');
        assert.equal(fake.saw('claude-run'), false);
        fake.release();
      }
      await waitForCheck(browser, 'contradice una raíz');
      await waitForCheck(browser, notice);
      assert.ok(fake.saw(`${agent}-run`));
      // The check asked the engine who knows what instead of comparing the lines by hand (story-model-4).
      assert.ok(JSON.parse(fake.read(`${agent}-story`)).knowledge.roots);
      if (codex !== 'connected') assert.ok(!fake.saw('codex-run'));
      assert.ok((await commentHighlights(browser)).includes(fake.story.quote));
      const { comments } = JSON.parse(text(fake.space, LEAVES));
      assert.deepEqual(comments.map(({ quote, root, label }) => ({ quote, root, label })),
        [{ quote: fake.story.quote, root: fake.story.root, label: 'continuidad' }]);
      const authored = (files) => Object.fromEntries(Object.entries(files).filter(([file]) => !file.includes('.vivarium')));
      assert.deepEqual(authored(snapshot(fake.space)), authored(before));
      // The Prepare card of reorder-focus-and-prepare names the same root in the editor: press the one in the panel (consistency-3 is unchanged).
      await page(browser, 'click', fake.story.name, 'sidePanel');
      await eventually(() => browser.execute(() => document.querySelector('vv-root-pane')?.innerText ?? ''),
        (root) => root.includes(fake.story.name), { message: `open root ${fake.story.name}` });
    }));
}

test('consistency-7 · a failed integrity audit suppresses findings and fallback', () =>
  withConsistency({ failure: 'write' }, async (browser, fake) => {
    await openPart2(browser);
    await pressComprobar(browser);
    await waitForCheck(browser, 'cambió fuera de Vivarium');
    assert.match(readFileSync(fake.part, 'utf8'), /Changed by fake Codex/);
    assert.ok(!fake.saw('claude-run'));
    assert.ok(!Object.hasOwn(snapshot(fake.space), LEAVES));
  }));

test('consistency-4 and consistency-6 · a Claude outage leaves Codex available for consistency', () =>
  withConsistency({ claude: 'error' }, async (browser, fake) => {
    await openPart2(browser);
    await waitForText(browser, 'Codex · listo');
    await pressComprobar(browser);
    await waitForCheck(browser, 'contradice una raíz');
    assert.ok(fake.saw('codex-run'));
    assert.ok(!fake.saw('claude-run'));
  }));

test('consistency-1 and consistency-6 · an expired subscription falls back and offers reconnection', () =>
  withConsistency({ failure: 'expired' }, async (browser) => {
    await openPart2(browser);
    await pressComprobar(browser);
    await waitForCheck(browser, 'contradice una raíz');
    await waitForCheck(browser, 'La sesión de Codex caducó, así que la consistencia la hace Claude.');
    await closeWork(browser);
    await openConnections(browser);
    await waitForText(browser, 'Sesión caducada');
    await waitForText(browser, 'Volver a conectar');
  }));

test('consistency-3 · the panel shows only the latest run, once for each quote and root', () =>
  withConsistency({ failure: 'duplicate' }, async (browser) => {
    const shown = () => browser.execute(() => document.querySelectorAll('vv-consistency-finding').length);
    await openPart2(browser);
    await pressComprobar(browser);
    await waitForCheck(browser, 'contradice una raíz');
    assert.equal(await shown(), 1);
    await pressComprobar(browser);
    await waitForCheck(browser, 'contradice una raíz');
    await new Promise((resolve) => setTimeout(resolve, 1500));
    assert.equal(await shown(), 1);
  }));
