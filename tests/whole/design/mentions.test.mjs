// gdd:mentions-7 — A mention's preview, the Menciones of a root with none, and their recalculating, in light and dark.
// The empty state and the recalculating are the cells of EstadosRaiz. The menu over a mention is the one menu of the text
// now (ClicDerechoEstados, «Sobre una raíz», in text-menu.test.mjs), and no board of 24 December draws the preview of a
// certain mention, so it is held to what it must do.
import assert from 'node:assert/strict';
import { writeFileSync } from 'node:fs';
import path from 'node:path';
import { sizeViewport } from '../support/design-page.mjs';
import { checkContrast } from '../support/contrast.mjs';
import { marks, mentionSpace, openMentionApp, showMentions, useMark } from '../support/mentions.mjs';
import { ROOTS, openRoot } from '../support/roots.mjs';
import { boards, piece } from '../support/same-words.mjs';
import { removeSpace } from '../support/space.mjs';
import { eventually, page } from '../support/ui.mjs';

const mentions = async (appearance, work) => {
  const space = mentionSpace();
  // A thing no branch names, for the empty state of its Menciones.
  writeFileSync(path.join(space, `${ROOTS}/objects/compass.md`), '---\ntype: Object\ntitle: La brújula\n---\n\nNo señala nada.\n');
  let app;
  try {
    app = await openMentionApp(space, { appearance });
    await sizeViewport(app.browser, 1440, 900);
    await eventually(() => marks(app.browser), (items) => items.includes('Nora Vance'));
    await work({ app, browser: app.browser, appearance });
  } finally {
    await app?.close();
    removeSpace(space);
  }
};

boards('mentions-7 · the preview and the Menciones of a root', mentions, [
  { go: async ({ browser }) => {
    await useMark(browser, 'Nora Vance', 'mouseover');
    await eventually(() => page(browser, 'find', 'Abrir raíz', 'editor'), (hits) => hits.length > 0, { message: 'the preview' });
    // It stands by its word, whole inside the window.
    const { gap, inside } = await browser.execute(() => {
      const word = document.querySelector('.vv-mention-on').getBoundingClientRect();
      const box = document.querySelector('main .vv-pop[role="dialog"]').getBoundingClientRect();
      return { gap: box.top - word.bottom, inside: box.left >= 0 && box.right <= innerWidth && box.bottom <= innerHeight };
    });
    assert.ok(inside && gap >= 0 && gap <= 60, `the preview by its word: ${gap} ${inside}`);
    await checkContrast(browser, 'the preview of a mention', ['Abrir raíz']);
  } },
  { go: async ({ browser }) => {
    await showMentions(browser, 'Nora Vance');
    await checkContrast(browser, 'the mentions of a root', ['Menciones']);
    // The wait is gone in a moment: what it says is kept as it is shown.
    await browser.execute(() => {
      const observer = new MutationObserver(() => {
        const section = document.querySelector('.mention-pending[aria-busy=true]');
        if (!section) return;
        window.mentionedLoading = section.querySelector('vv-wait') !== null;
        observer.disconnect();
      });
      observer.observe(document.querySelector('main.root-paper'), { childList: true, subtree: true, attributes: true, characterData: true });
    });
    // A relationship with no mention draws no section of them (Relacion), so the empty one is looked for on another root.
    await openRoot(browser, 'La brújula');
    await eventually(() => browser.execute(() => document.querySelector('.mention-empty p')?.textContent), (copy) => copy?.includes('aún no aparece en ninguna rama'));
  }, board: 'EstadosRaiz', cell: 'Raíz sin menciones', within: '.mention-empty', least: 2,
    pieces: [piece('the lines of an empty Menciones', '.mention-empty p', '[data-chosen] span[style*="ink-2"]', ['font-size', 'line-height'])] },
  { go: async ({ browser }) => {
    // EstadosRaiz, «Cargando datos del motor», is drawn since with the wait every screen shares, which says nothing for a
    // moment (EstadosCarga): what is left to hold is that the section waits with it.
    assert.equal(await browser.execute(() => window.mentionedLoading), true);
  } },
]);
