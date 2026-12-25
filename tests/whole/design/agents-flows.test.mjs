// gdd:closeplan-1 closepractice-1 commentmenu-1 commentlabels-1 voicepending-1 undo-1
// What the AI flows added, against the artboards that draw them, in the light and the dark appearance. The progress of the
// readings, the same-model notice and «Corrección» are part of «Revisar» (consistency-and-codex and norm-check-panel).
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { launchApp } from '../support/app.mjs';
import { artboardRenderer } from '../support/artboard.mjs';
import { cardSignature, menuSignature } from '../support/agents-design.mjs';
import { fakeClaude, waitForText } from '../support/claude-review.mjs';
import { boards } from '../support/same-words.mjs';
import { openWork, page, eventually } from '../support/ui.mjs';
import { sizeViewport } from '../support/design-page.mjs';
import { publish, withClose } from '../support/cycle-close.mjs';
import { later, waitForExit } from '../support/cycle-close.mjs';
import { closeWork } from '../support/ui.mjs';
import { openVoice, writeVoice } from '../support/voice.mjs';
import { makeReviewSpace, openComments, reviewComment, seedComments } from '../support/review-comments.mjs';
import { makeChatSpace, sendChat } from '../support/chat.mjs';
import { PART_2 } from '../support/paths.mjs';
import { bytes, removeSpace, splitBranch } from '../support/space.mjs';
import { mkdirSync, writeFileSync } from 'node:fs';
import path from 'node:path';

const MODES = [['light', ''], ['dark', 'Oscuro']];
const sig = `(${cardSignature.toString()})`;
const menus = `(${menuSignature.toString()})`;

/** The artboard, rendered, and a function that evaluates a script on it. */
async function drawn(prefix, name, height = 2200) {
  const renderer = await artboardRenderer();
  const board = await renderer.render(`${prefix}${name}`, { height });
  return { evaluate: (script) => board.page.evaluate(script), close: () => renderer.close() };
}

for (const [appearance, prefix] of MODES) {
  test(`closeplan-1, closepractice-1 · the close's Plan and Bitácora groups match Cierre in ${appearance}`, async () => {
    const board = await drawn(prefix, 'Cierre');
    try {
      const expected = await board.evaluate(`[...document.querySelectorAll('section')].filter((section) => /Plan del episodio|Bitácora/.test(section.querySelector('h2')?.textContent ?? '')).map((section) => [section.querySelector('h2').textContent.replace(/\\s+/g, ' ').trim(), ${sig}(section.querySelector('.vv-prop'))])`);
      await withClose({ review: 'close-plan', appearance, prepare: (space) => { mkdirSync(path.join(space, 'practice'), { recursive: true }); writeFileSync(path.join(space, 'practice/narrative-guide.md'), '# Guía\n\nAhora: subtexto.\n'); } }, async ({ browser }) => {
        await sizeViewport(browser, 1440, 900);
        await publish(browser);
        await waitForText(browser, '0 de 4 aceptadas');
        const shown = await browser.execute(`return [...document.querySelectorAll('vv-close-side section')].filter((section) => /Plan del episodio|Bitácora/.test(section.querySelector('h2').textContent)).map((section) => [section.querySelector('h2').textContent.replace(/\\s+/g, ' ').trim(), ${sig}(section.querySelector('.vv-prop'))])`);
        assert.deepEqual(shown.map(([heading]) => heading), expected.map(([heading]) => heading));
        for (const [at, [, card]] of shown.entries()) {
          // The close also lets the author reject, which the artboard does not draw: the drawn buttons come first, as drawn.
          assert.deepEqual(card.buttons.slice(0, 2), expected[at][1].buttons.slice(0, 2));
          assert.equal(card.tone, expected[at][1].tone);
          assert.deepEqual(card.style, expected[at][1].style);
        }
      });
    } finally {
      await board.close();
    }
  });

  test(`commentmenu-1, commentlabels-1 · the comment menu and Etiquetas match EstadosRevision in ${appearance}`, async () => {
    const board = await drawn(prefix, 'EstadosRevision');
    try {
      const expected = await board.evaluate(`({ card: ${menus}([...document.querySelectorAll('.vv-menu:not([aria-label])')].at(-1).querySelectorAll('.vv-mi')), labels: ${menus}(document.querySelector('.vv-menu[aria-label="Etiquetas"]').querySelectorAll('.vv-mi')) })`);
      const space = makeReviewSpace();
      const fake = fakeClaude();
      const { body } = splitBranch(bytes(space, PART_2));
      const comment = reviewComment(body, 'El muelle', { label: 'voz', proposal: null });
      seedComments(space, [comment]);
      let app;
      try {
        app = await launchApp(space, { appearance, env: fake.env });
        await openComments(app.browser);
        await waitForText(app.browser, comment.rationale, 'panel');
        const shown = await app.browser.execute(`const find = (anchor) => [...document.querySelectorAll('ki-menu')].find((menu) => menu.anchor === anchor);
          return { card: ${menus}(find('comment-more-${comment.id}').querySelectorAll('ki-menu-item')), labels: ${menus}(find('comment-labels').querySelectorAll('ki-menu-item')) };`);
        assert.deepEqual(shown.card, expected.card);
        assert.deepEqual(shown.labels.map(({ label, danger }) => [label, danger]), expected.labels.map(({ label, danger }) => [label, danger]));
        assert.deepEqual(shown.labels.map(({ key }) => key), ['0', '0', '1', '0'], 'the counts of Historia, Corrección, Escritura and Tuyos');
      } finally {
        await app?.close();
        fake.close();
        removeSpace(space);
      }
    } finally {
      await board.close();
    }
  });

  test(`undo-1 · the card after a decision matches MenusEscribir in ${appearance}`, async () => {
    const board = await drawn(prefix, 'MenusEscribir', 2400);
    try {
      const card = `(node) => { const pick = (item, keys) => keys.map((key) => getComputedStyle(item)[key]); return { box: pick(node, ['backgroundColor', 'borderTopColor', 'borderTopWidth', 'borderRadius', 'paddingTop', 'rowGap']), status: pick(node.querySelector('span'), ['color', 'fontSize', 'columnGap']), icon: pick(node.querySelector('ki-icon'), ['width', 'height']), button: [...node.querySelectorAll('ki-button')].map((button) => [button.textContent.trim(), button.getAttribute('variant'), button.getAttribute('size')]) }; }`;
      const expected = await board.evaluate(`(${card})([...document.querySelectorAll('p.vv-eyebrow')].find((item) => item.textContent.startsWith('Propuesta · Secreto')).parentElement)`);
      const space = makeChatSpace();
      const fake = fakeClaude({ review: 'chat-documents' });
      let app;
      try {
        app = await launchApp(space, { appearance, env: fake.env });
        const { browser } = app;
        await sizeViewport(browser, 1440, 900);
        await openComments(browser);
        await page(browser, 'click', 'Chat', 'panel');
        await waitForText(browser, 'Nueva conversación', 'panel');
        await sendChat(browser, '¿Cómo podría Theo descubrir el plan?');
        fake.finish();
        await waitForText(browser, 'Editar', 'panel');
        await browser.execute(() => [...document.querySelectorAll('vv-chat-proposal ki-button')].find((button) => button.textContent.trim() === 'Aceptar').shadowRoot.querySelector('button').click());
        await waitForText(browser, 'Aceptada · la raíz cambió y el mapa se recalculó', 'panel');
        const shown = await browser.execute(`return (${card})(document.querySelector('vv-chat-proposal .card'))`);
        assert.deepEqual(shown, expected);
      } finally {
        await app?.close();
        fake.close();
        removeSpace(space);
      }
    } finally {
      await board.close();
    }
  });
}

// Voz.dc.html, redrawn on 24 December 2026: what waits from the last close is one row of «Tu voz», no longer an alert.
boards('voicepending-1 · the pending proposal on Tu voz',
  (appearance, work) => withClose({ review: 'close-voice', appearance, prepare: (space) => writeVoice(space, { polish: false }) }, work), [
    { go: async ({ browser }) => {
      await sizeViewport(browser, 1440, 900);
      await publish(browser);
      await waitForText(browser, 'Cortas la explicación después del gesto.');
      await later(browser);
      await waitForExit(browser);
      await closeWork(browser);
      await openVoice(browser);
      await eventually(() => browser.execute(() => document.querySelector('vv-voice-overview .banner') !== null), Boolean, { message: 'what waits' });
    }, board: 'Voz', within: 'vv-voice-overview .banner', drawnWithin: 'a[href="VozPropuesta.dc.html"]', least: 2 },
  ]);
