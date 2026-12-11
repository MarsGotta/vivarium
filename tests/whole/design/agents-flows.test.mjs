// gdd:codexai-5 closeplan-1 closepractice-1 copyedit-1 commentmenu-1 commentlabels-1 voicepending-1 undo-1
// What the AI flows added, against the artboards that draw them, in the light and the dark appearance.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { launchApp } from '../support/app.mjs';
import { artboardRenderer } from '../support/artboard.mjs';
import { cardSignature, menuSignature } from '../support/agents-design.mjs';
import { fakeClaude, startReview, waitForText } from '../support/claude-review.mjs';
import { openWork, page, eventually } from '../support/ui.mjs';
import { sizeViewport } from '../support/design-page.mjs';
import { openPart2, pressComprobar } from '../support/norm.mjs';
import { waitForCheck, withConsistency } from '../support/consistency.mjs';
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
  test(`reviewprogress-1 · the lens progress line matches EstadosEditor in ${appearance}`, async () => {
    const board = await drawn(prefix, 'EstadosEditor');
    try {
      const measure = `(word) => { const item = [...document.querySelectorAll('span')].filter((node) => node.querySelector(':scope > ki-progress') && node.textContent.includes(word)).at(-1); const progress = item.querySelector('ki-progress'); const pick = (node, keys) => keys.map((key) => getComputedStyle(node)[key]); return { text: item.textContent.replace(/\\s+/g, ' ').trim().replace(/^(Codex|Claude)/, 'M').replace(/\\d/g, 'N'), item: pick(item, ['display', 'columnGap', 'fontSize', 'color']), shape: progress.getAttribute('shape'), indeterminate: progress.hasAttribute('indeterminate'), size: progress.style.getPropertyValue('--ki-progress-circular-size') || getComputedStyle(progress).getPropertyValue('--ki-progress-circular-size').trim() }; }`;
      const expected = await board.evaluate(`(${measure})('lentes')`);
      const space = makeReviewSpace();
      const fake = fakeClaude({ review: 'hold' });
      let app;
      try {
        app = await launchApp(space, { appearance, env: fake.env });
        const { browser } = app;
        await sizeViewport(browser, 1440, 900);
        await openComments(browser);
        await startReview(browser);
        await waitForText(browser, 'Leyendo Parte (II)…');
        fake.resume();
        await waitForText(browser, 'revisando la parte (II) ·');
        const shown = await browser.execute(`return (${measure})('lentes')`);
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

  test(`codexai-5 · the same-model alert matches EstadosRevision in ${appearance}`, async () => {
    const board = await drawn(prefix, 'EstadosRevision');
    try {
      const expected = await board.evaluate(`${sig}(document.querySelector('ki-alert[heading^="Esta vez redacta"]'))`);
      await withConsistency({ kind: 'knowledge', codex: 'signedOut', appearance }, async (browser) => {
        await sizeViewport(browser, 1440, 900);
        await openPart2(browser);
        await pressComprobar(browser);
        await waitForCheck(browser, 'Codex está desconectado');
        const shown = await browser.execute(`return ${sig}(document.querySelector('vv-same-model-notice ki-alert'))`);
        assert.deepEqual({ ...shown, buttons: shown.buttons.map(([name]) => name) }, { ...expected, buttons: expected.buttons.map(([name]) => name) });
        assert.deepEqual(shown.buttons.map(([, variant, size]) => [variant, size]), expected.buttons.map(([, variant, size]) => [variant, size]));
      });
    } finally {
      await board.close();
    }
  });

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

  test(`copyedit-1 · the Corrección phase matches Comprobar in ${appearance}`, async () => {
    const board = await drawn(prefix, 'Comprobar');
    try {
      const measure = `(section) => { const head = section.querySelector('.vv-phase-h'); const step = head.querySelector('.vv-phase-n'); const pick = (node, keys) => keys.map((key) => getComputedStyle(node)[key]); return { words: section.textContent.replace(/\\s+/g, ' ').trim(), head: pick(head, ['color', 'fontSize', 'fontWeight']), step: [...pick(step, ['width', 'height', 'borderTopWidth', 'borderTopColor', 'backgroundColor', 'borderRadius'])], padding: pick(section, ['paddingTop', 'paddingLeft', 'rowGap']) }; }`;
      const expected = await board.evaluate(`(${measure})([...document.querySelectorAll('.vv-phase')].find((section) => section.textContent.includes('Corrección')))`);
      await withConsistency({ appearance }, async (browser) => {
        await sizeViewport(browser, 1440, 900);
        await openPart2(browser);
        await pressComprobar(browser);
        await waitForCheck(browser, 'Puntuación fina y estilo');
        const shown = await browser.execute(`return (${measure})(document.querySelector('vv-copyedit-phase'))`);
        // The app adds the button that starts the pass; the drawing only waits.
        const bare = (text) => text.replace('Corregir ahora', '').replace(/\s+/g, '');
        assert.equal(bare(shown.words), bare(expected.words));
        assert.deepEqual({ ...shown, words: '' }, { ...expected, words: '' });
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
        assert.deepEqual(shown.labels.map(({ key }) => key), ['0', '0', '0', '1', '0'], 'the counts of the part');
      } finally {
        await app?.close();
        fake.close();
        removeSpace(space);
      }
    } finally {
      await board.close();
    }
  });

  test(`voicepending-1 · the pending proposal on Tu voz matches Voz in ${appearance}`, async () => {
    const board = await drawn(prefix, 'Voz', 1200);
    try {
      const expected = await board.evaluate(`${sig}(document.querySelector('ki-alert'))`);
      await withClose({ review: 'close-voice', appearance, prepare: (space) => writeVoice(space, { polish: false }) }, async ({ browser }) => {
        await sizeViewport(browser, 1440, 900);
        await publish(browser);
        await waitForText(browser, 'Cortas la explicación después del gesto.');
        await later(browser);
        await waitForExit(browser);
        await closeWork(browser);
        await openVoice(browser);
        await eventually(() => browser.execute(() => document.querySelector('vv-voice ki-alert') !== null), Boolean, { message: 'the alert' });
        const shown = await browser.execute(`return ${sig}(document.querySelector('vv-voice ki-alert'))`);
        assert.equal(shown.heading, expected.heading);
        assert.equal(shown.tone, expected.tone);
        assert.deepEqual(shown.buttons, expected.buttons);
        assert.deepEqual(shown.style, expected.style);
        assert.ok(shown.words.startsWith('Añadir a la voz actual: «Cortas la explicación después del gesto».'));
      });
    } finally {
      await board.close();
    }
  });

  test(`undo-1 · the card after a decision matches MenusEscribir in ${appearance}`, async () => {
    const board = await drawn(prefix, 'MenusEscribir', 1980);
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
