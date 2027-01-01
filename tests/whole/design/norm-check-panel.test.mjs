// gdd:norm-9 — «Revisar» beside the part looks as Revisar.dc.html draws it, and its states as the cells of
// EstadosRevision.dc.html, light and dark, at 1440×900. On 24 December 2026 «Comprobar» and «Revisar» became that one panel.
// What the panel offers is only what works: with no AI connected there is nothing to choose and no «Leer la parte».
import assert from 'node:assert/strict';
import { launchApp } from '../support/app.mjs';
import { fakeClaude } from '../support/claude-review.mjs';
import { checkContrast } from '../support/contrast.mjs';
import { openPart2, withConsistency } from '../support/consistency.mjs';
import { sizeViewport } from '../support/design-page.mjs';
import { makeNormSpace, panelWords, pressReview, waitForLine, waitForResult } from '../support/norm.mjs';
import { boards } from '../support/same-words.mjs';
import { removeSpace } from '../support/space.mjs';
import { eventually, waitForLibrary } from '../support/ui.mjs';

const PANEL = 'vv-review-panel > *';

async function checked({ browser }) {
  await sizeViewport(browser, 1440, 900);
  await openPart2(browser);
  await pressReview(browser);
  await waitForResult(browser);
}

const bothAgents = (appearance, work) => withConsistency({ appearance }, (browser) => work({ browser }));

boards('norm-9 · «Revisar»: what is seen at once, and what the AI can read', bothAgents, [
  { go: async (context) => {
    await checked(context);
    await eventually(() => context.browser.execute(() => document.querySelectorAll('vv-review-readings ki-checkbox').length), (count) => count === 3, { message: 'the readings' });
    assert.equal(await context.browser.execute(() => document.querySelector('header.vv-window')?.textContent.includes('Comprobar')), false, 'one button, «Revisar»');
    await checkContrast(context.browser, 'Revisar', ['Al momento', 'Que la lea la IA', 'Ortografía']);
  }, board: 'Revisar', within: PANEL, drawnWithin: 'aside[aria-label^="Revisar"]', least: 8,
    measure: ({ all }) => {
      const box = (selector) => all(selector)[0].getBoundingClientRect();
      return { underTheHeading: Math.round(box('h3 ~ [role="group"]').top - box('h3:has(~ [role="group"])').bottom) };
    } },
  {
    // PropBarra:39: «Revisar» stands pressed in the bar while its panel is open.
    board: 'Revisar', within: 'header', drawnWithin: 'header', least: 4,
    measure: ({ all }) => {
      const pressed = getComputedStyle(all('button[aria-pressed="true"]').find((button) => button.textContent.trim() === 'Revisar'));
      return { pressed: `${pressed.height} ${pressed.padding} ${pressed.borderRadius} ${pressed.backgroundColor}`, wide: parseFloat(pressed.width) };
    },
  },
]);

const launched = ({ part2, claude: state }) => async (appearance, work) => {
  const space = makeNormSpace(part2 ? { part2 } : {});
  const claude = fakeClaude(state ? { state } : {});
  let app;
  try {
    app = await launchApp(space, { appearance, env: claude.env });
    await waitForLibrary(app.browser);
    await work({ app, browser: app.browser });
  } finally {
    await app?.close();
    claude.close();
    removeSpace(space);
  }
};

boards('norm-9, E60 · «Revisar» with no AI connected', launched({ claude: 'missing' }), [
  { go: async (context) => {
    await checked(context);
    await waitForLine(context.browser, 'Conectar');
    const words = await panelWords(context.browser);
    assert.ok(!words.includes('Leer la parte'), 'nothing to read with');
    assert.equal(await context.browser.execute(() => document.querySelectorAll('vv-review-readings ki-checkbox').length), 0);
  }, board: 'EstadosRevision', cell: 'E60 · Revisar sin IA conectada', within: PANEL, least: 3 },
]);

boards('norm-9 · «Revisar» with everything in order', launched({ part2: 'part-2-clean.md' }), [
  { go: checked, board: 'EstadosRevision', cell: 'Todo en orden', within: PANEL, least: 2 },
]);
