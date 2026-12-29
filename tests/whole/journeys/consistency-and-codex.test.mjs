// On 24 December 2026 «Revisar» and «Comprobar» became one (documento.md, P8): the consistency check is the reading
// «Historia» of the panel, asked for with «Leer la parte», and what it finds arrives as comments.
// gdd:consistency-1, consistency-2, consistency-3, consistency-4, consistency-5, consistency-6, consistency-7
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { pressRead, readHistory, showComments, waitForNotice, waitForRead, waitForText } from '../support/claude-review.mjs';
import { openConnections, openPart2, withConsistency } from '../support/consistency.mjs';
import { panel as discoveryPanel } from '../support/discoveries.mjs';
import { commentHighlights, LEAVES } from '../support/review-comments.mjs';
import { snapshot, text } from '../support/space.mjs';
import { closeWork, eventually, page } from '../support/ui.mjs';

const SAME_MODEL = 'Esta vez redacta y revisa el mismo modelo';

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
  ['bible', 'connected', 'hold', 'codex', null],
  // Owner decision of 2026-12-11 (A6, E50): the notice is an alert with the reason, while the reading goes on.
  ['knowledge', 'signedOut', undefined, 'claude', 'Codex está desconectado, así que Historia la lee Claude.'],
  ['bible', 'connected', 'codex', 'claude', 'Codex no pudo terminar, así que Historia la lee Claude.'],
  ['bible', 'apiKey', undefined, 'claude', 'Codex está desconectado, así que Historia la lee Claude.'],
]) {
  test(`consistency-2 to consistency-7 · ${agent} reads and checks ${kind} (${failure ?? codex})`, () =>
    withConsistency({ kind, codex, failure, hold: notice !== null }, async (browser, fake) => {
      await openPart2(browser);
      const before = snapshot(fake.space);
      await readHistory(browser);
      if (failure === 'hold') {
        await waitForText(browser, 'Puedes seguir escribiendo mientras lee.');
        assert.equal(fake.saw('claude-run'), false);
      } else {
        const said = await waitForNotice(browser, SAME_MODEL);
        assert.ok(said.says.startsWith(notice), said.says);
      }
      fake.release();
      await waitForRead(browser);
      assert.ok(fake.saw(`${agent}-run`));
      // The reading asked the engine who knows what instead of comparing the lines by hand (story-model-4).
      assert.ok(JSON.parse(fake.read(`${agent}-story`)).knowledge.roots);
      if (codex !== 'connected') assert.ok(!fake.saw('codex-run'));
      await eventually(() => commentHighlights(browser), (marks) => marks.includes(fake.story.quote), { message: 'the comment in the text' });
      const { comments } = JSON.parse(text(fake.space, LEAVES));
      assert.deepEqual(comments.map(({ quote, root, label }) => ({ quote, root, label })),
        [{ quote: fake.story.quote, root: fake.story.root, label: 'continuidad' }]);
      const authored = (files) => Object.fromEntries(Object.entries(files).filter(([file]) => !file.includes('.vivarium')));
      assert.deepEqual(authored(snapshot(fake.space)), authored(before));
      await showComments(browser);
      if (kind === 'knowledge') {
        // Someone who speaks too soon: the card leads to «Descubrimientos», on what it speaks of (board EstadosDescubrimientos, 27 December 2026).
        await waitForText(browser, 'Ver en Descubrimientos', 'panel');
        await page(browser, 'click', 'Ver en Descubrimientos', 'panel');
        await eventually(() => discoveryPanel(browser), (shown) => shown.includes(fake.story.name), { message: 'the view on what the comment speaks of' });
        return;
      }
      // The Prepare card of reorder-focus-and-prepare names the same root in the editor: press the one in the panel (consistency-3 is unchanged).
      await waitForText(browser, fake.story.name, 'panel');
      await page(browser, 'click', fake.story.name, 'panel');
      await eventually(() => browser.execute(() => document.querySelector('vv-root-pane')?.innerText ?? ''),
        (root) => root.includes(fake.story.name), { message: `open root ${fake.story.name}` });
    }));
}

test('consistency-7 · a failed integrity audit suppresses findings and fallback', () =>
  withConsistency({ failure: 'write' }, async (browser, fake) => {
    await openPart2(browser);
    await readHistory(browser);
    const notice = await waitForNotice(browser, 'La lectura se detuvo en Historia');
    assert.ok(notice.says.includes('cambió fuera de Vivarium'), notice.says);
    assert.match(readFileSync(fake.part, 'utf8'), /Changed by fake Codex/);
    assert.ok(!fake.saw('claude-run'));
    assert.ok(!Object.hasOwn(snapshot(fake.space), LEAVES));
  }));

test('consistency-4 and consistency-6 · a Claude outage leaves Codex available for consistency', () =>
  withConsistency({ claude: 'error' }, async (browser, fake) => {
    await openPart2(browser);
    await waitForText(browser, 'Codex · listo');
    await readHistory(browser);
    await waitForRead(browser);
    assert.equal(JSON.parse(text(fake.space, LEAVES)).comments.length, 1);
    assert.ok(fake.saw('codex-run'));
    assert.ok(!fake.saw('claude-run'));
  }));

test('consistency-1 and consistency-6 · an expired subscription falls back and offers reconnection', () =>
  withConsistency({ failure: 'expired', hold: true }, async (browser, fake) => {
    await openPart2(browser);
    await readHistory(browser);
    const notice = await waitForNotice(browser, SAME_MODEL);
    assert.ok(notice.says.startsWith('La sesión de Codex caducó, así que Historia la lee Claude.'), notice.says);
    fake.release();
    await waitForRead(browser);
    await closeWork(browser);
    await openConnections(browser);
    await waitForText(browser, 'Sesión caducada');
    await waitForText(browser, 'Volver a conectar');
  }));

test('consistency-3 · a second reading of the same text leaves one comment for each quote and root', () =>
  withConsistency({ failure: 'duplicate' }, async (browser, fake) => {
    await openPart2(browser);
    await readHistory(browser);
    await waitForRead(browser);
    const commented = () => JSON.parse(text(fake.space, LEAVES)).comments.map(({ quote, root }) => [quote, root]);
    assert.deepEqual(commented(), [[fake.story.quote, fake.story.root]]);
    await page(browser, 'click', 'Volver a leer', 'sidePanel');
    await pressRead(browser);
    await waitForRead(browser);
    await new Promise((resolve) => setTimeout(resolve, 1500));
    assert.deepEqual(commented(), [[fake.story.quote, fake.story.root]]);
  }));
