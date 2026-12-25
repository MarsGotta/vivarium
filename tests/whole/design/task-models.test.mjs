// gdd:models-1 — «Qué modelo hace cada tarea», the one place for the model of each task (P15; «Una sola fuente», 13
// December), reads as Ajustes (and its dark twin) draws it, with Codex connected as the drawing has it. The drawing was
// redrawn on 24 December 2026 as one select for each task; the app draws a row for each task with its model and its effort,
// so what the two say in the same words (the title: the app's hint says «la consistencia» and goes on about the effort) is
// compared, and the app keeps what it must keep of its own.
import assert from 'node:assert/strict';
import { launchApp } from '../support/app.mjs';
import { fakeClaude } from '../support/claude-review.mjs';
import { checkContrast } from '../support/contrast.mjs';
import { boards } from '../support/same-words.mjs';
import { installCodex, loadedModels, openSection } from '../support/settings.mjs';
import { makeSpace, removeSpace } from '../support/space.mjs';
import { eventually, page, waitForLibrary } from '../support/ui.mjs';

const settings = async (appearance, work) => {
  const space = makeSpace();
  const claude = fakeClaude();
  installCodex(claude);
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

boards('models-1 · the models of every task', settings, [
  { go: async ({ browser }) => {
    await openSection(browser, 'Modelos y salud', 'Qué modelo hace cada tarea');
    await loadedModels(browser);
    const rows = await browser.execute(() => [...document.querySelectorAll('vv-models-settings .task')].map((row) => ({
      name: row.querySelector('.name').textContent.trim(),
      values: [...row.querySelectorAll('ki-select')].map((select) => getComputedStyle(select.shadowRoot.querySelector('[part~="value"]')).whiteSpace),
    })));
    assert.equal(rows.length, 8);
    for (const name of ['Chat', 'Borrador', 'Revisar · Historia', 'Revisar · Escritura y Corrección', 'Cierre de ciclo', 'Migración']) {
      assert.ok(rows.some((row) => row.name === name), `the drawn task «${name}» has its row`);
    }
    // R40: the value of a select stays on one line.
    assert.ok(rows.every((row) => row.values.length === 2 && row.values.every((value) => value === 'nowrap')), 'every value on one line');
    // A row of the health fades in once it is looked at, so the window is measured once its rows have been in view.
    await browser.execute(() => document.querySelector('vv-health-settings').scrollIntoView({ block: 'start' }));
    await eventually(() => page(browser, 'shownText', null), (shown) => /Modelo (sin descargar|descargado)\./.test(shown), { message: 'the health rows' });
    await browser.execute(() => document.querySelector('vv-models-settings').scrollIntoView({ block: 'start' }));
    await eventually(() => browser.execute(() => document.getAnimations().every((animation) => animation.playState !== 'running' || animation.effect.getTiming().iterations === Infinity)),
      Boolean, { message: 'the rows faded in' });
    await checkContrast(browser, 'the models of every task', ['Qué modelo hace cada tarea', 'Chat', 'Borrador', 'Migración']);
  }, board: 'Ajustes', within: 'vv-models-settings .head', drawnWithin: 'main section:first-of-type', drawnWithout: 'ki-select', least: 1,
    // The dark twin of the board does not give Kimen's own face to the Kimen pieces, as the light one does.
    ignoring: ['family'] },
]);
