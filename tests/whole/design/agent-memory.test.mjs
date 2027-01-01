// What phase 2 of the agent layer added, against the artboards that draw it, in the light and the dark appearance:
// the memory panel's two new rows, the review tray, the calm offer and the root's context menu.
import assert from 'node:assert/strict';
import { readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { launchApp } from '../support/app.mjs';
import { artboardRenderer } from '../support/artboard.mjs';
import { cardSignature, contextGroup, contextRows, offerSignature, teamSignature } from '../support/agent-memory-design.mjs';
import {
  clickIn, conversationId, openMemory, openTrayFromChat, pressInCard, waitForCards, withTeam,
} from '../support/agent-memory.mjs';
import { sendChat } from '../support/chat.mjs';
import { waitForText } from '../support/claude-review.mjs';
import { sizeViewport } from '../support/design-page.mjs';
import { IRIS, THEO, inRootActions } from '../support/root-actions.mjs';
import { brokenWords } from '../support/same-measures.mjs';
import { openSection } from '../support/settings.mjs';
import { makeSpace, removeSpace } from '../support/space.mjs';
import { eventually, waitForLibrary } from '../support/ui.mjs';

const MODES = [['light', ''], ['dark', 'Oscuro']];
/** PorRevisar was drawn on a day of December, and its cards say so. */
const DECEMBER = { VIVARIUM_DEBUG_NOW: '2026-12-14T18:00:00Z' };
const CARD = { title: '.tr-title', label: '.tr-label', block: '.tr-block', actions: '.tr-actions' };
const APP_CARD = { title: '.name', label: '.label', block: '.block', actions: '.actions' };
const card = `(${cardSignature.toString()})`;
const team = `(${teamSignature.toString()})`;
const offer = `(${offerSignature.toString()})`;
/** The line that answers a press: its words and how it is set. */
const status = `(${(root) => { const line = root.querySelector('[role="status"]'); if (!line) return ['']; const style = getComputedStyle(line); return [line.textContent.replace(/\s+/g, ' ').trim(), style.fontSize, style.color]; }})`;
const group = `(${contextGroup.toString()})`;
const labelled = `(${contextRows.toString()})`;

/** Two roots whose files already say how they go to the team, as a work opens. */
const keptFromBefore = (space) => {
  for (const [file, context] of [[IRIS, 'always'], [THEO, 'never']]) {
    const source = readFileSync(path.join(space, file), 'utf8');
    writeFileSync(path.join(space, file), source.replace('type: Character', `type: Character\nx-vivarium-context: ${context}`));
  }
};

/** The artboard, rendered, and a function that evaluates a script on it. */
async function drawn(prefix, name, height = 3000) {
  const renderer = await artboardRenderer();
  const board = await renderer.render(`${prefix}${name}`, { height });
  return { evaluate: (script) => board.page.evaluate(script), close: () => renderer.close() };
}

const proposeOne = async (browser) => {
  await sendChat(browser, '¿Cómo cierro esta escena?');
  await waitForText(browser, 'Te dejo una propuesta en «Por revisar».', 'panel');
};

for (const [appearance, prefix] of MODES) {
  test(`agentmemory-1 · the card of a new memory in the tray matches PorRevisar in ${appearance}`, async () => {
    const board = await drawn(prefix, 'PorRevisar');
    try {
      const expected = await board.evaluate(`(${card})(document.querySelectorAll('.tr-card')[0], ${JSON.stringify(CARD)})`);
      await withTeam({ review: 'chat-memory', appearance, env: DECEMBER }, async (browser) => {
        await sizeViewport(browser, 1440, 900);
        await proposeOne(browser);
        await openTrayFromChat(browser);
        await waitForCards(browser, 1);
        const shown = await browser.execute(`return (${card})(document.querySelector('vv-tray-card .card'), ${JSON.stringify(APP_CARD)})`);
        assert.deepEqual(shown, expected);
      });
    } finally {
      await board.close();
    }
  });

  test(`agentmemory-2 · editing a proposal before accepting it matches PorRevisar in ${appearance}`, async () => {
    const board = await drawn(prefix, 'PorRevisar');
    try {
      const cards = `[...document.querySelectorAll('.tr-card')].find((item) => item.querySelector('ki-textarea'))`;
      const expected = await board.evaluate(`(${card})(${cards}, ${JSON.stringify(CARD)})`);
      await withTeam({ review: 'chat-memory', appearance, env: DECEMBER }, async (browser) => {
        await sizeViewport(browser, 1440, 900);
        await proposeOne(browser);
        await openTrayFromChat(browser);
        await waitForCards(browser, 1);
        await pressInCard(browser, 0, 'Editar y aceptar');
        await eventually(() => browser.execute(() => Boolean(document.querySelector('vv-tray-card ki-textarea'))), Boolean, { message: 'the editor of the proposal' });
        const shown = await browser.execute(`return (${card})(document.querySelector('vv-tray-card .card'), ${JSON.stringify(APP_CARD)})`);
        assert.deepEqual(shown, expected);
      });
    } finally {
      await board.close();
    }
  });

  test(`agentmemory-3 · the memory panel's rows for the tray and for preparing the team match MemoriaEquipo in ${appearance}`, async () => {
    const board = await drawn(prefix, 'MemoriaEquipo');
    try {
      const expected = await board.evaluate(`(${team})(document.querySelector('.mp-body'))`);
      await withTeam({ review: 'chat-memory', appearance }, async (browser) => {
        await sizeViewport(browser, 1440, 900);
        await proposeOne(browser);
        await openMemory(browser);
        await eventually(() => browser.execute(() => document.querySelector('vv-memory-team')?.textContent ?? ''), (text) => text.includes('por revisar cuando quieras'), { message: 'the tray said in the panel' });
        const shown = await browser.execute(`return (${team})(document.querySelector('vv-memory-team'))`);
        assert.deepEqual(shown, expected);
        await sizeViewport(browser, 960, 600);
        await eventually(() => browser.execute(() => { document.querySelector('.panel-toggle')?.click(); return document.querySelector('vv-memory-panel')?.checkVisibility() ?? false; }), Boolean, { message: 'the memory in the narrowest window' });
        assert.deepEqual(await browser.execute(brokenWords, 'vv-memory-panel ki-button'), [], 'no button is broken in two lines there');
        assert.equal(await browser.execute(() => { const name = document.querySelector('vv-memory-panel .title'); return name.scrollWidth > name.clientWidth; }), false, 'nor the name of the panel cut');
      });
    } finally {
      await board.close();
    }
  });

  // backlog prepare-team-in-settings: Ajustes › Memoria del equipo draws the two rows and, once pressed with no work open, the calm line.
  test(`agentmemory-5 · Ajustes › Memoria del equipo draws «Por revisar» and «Preparar el equipo» as MemoriaEquipo draws them in ${appearance}`, async () => {
    const board = await drawn(prefix, 'MemoriaEquipo');
    const space = makeSpace();
    let app;
    try {
      const cell = (title) => `[...document.querySelectorAll('.st-cell')].find((item) => item.querySelector('.vv-eyebrow').textContent.startsWith(${JSON.stringify(title)})).querySelector('.mp-settings')`;
      const expected = await board.evaluate(`(${team})(${cell('Ajustes · Memoria del equipo')})`);
      const calm = await board.evaluate(`(${status})(${cell('Ajustes · Preparar el equipo · sin obra abierta')})`);
      app = await launchApp(space, { appearance });
      await waitForLibrary(app.browser);
      await sizeViewport(app.browser, 1440, 900);
      await openSection(app.browser, 'Memoria del equipo', 'Lo que recibe el equipo');
      assert.deepEqual(await app.browser.execute(`return (${team})(document.querySelector('vv-memory-team'))`), expected);
      await clickIn(app.browser, 'vv-memory-team ki-button', 'Preparar el equipo');
      await eventually(() => app.browser.execute(`return (${status})(document.querySelector('vv-memory-team'))`), (shown) => shown[0].startsWith('Abre antes una obra'), { message: 'the calm line' });
      assert.deepEqual(await app.browser.execute(`return (${status})(document.querySelector('vv-memory-team'))`), calm);
    } finally {
      await app?.close();
      await board.close();
      removeSpace(space);
    }
  });

  test(`agentmemory-3 · the calm offer at the end of a conversation matches OfertaPorRevisar in ${appearance}`, async () => {
    const board = await drawn(prefix, 'OfertaPorRevisar');
    try {
      const expected = await board.evaluate(`(${offer})(document.querySelector('.tr-card[role="status"]'))`);
      await withTeam({ review: 'chat-memory', appearance }, async (browser, space) => {
        await sizeViewport(browser, 1440, 900);
        await proposeOne(browser);
        const id = await eventually(() => conversationId(space), Boolean, { message: 'the conversation kept' });
        await browser.execute((conversation) => window.__TAURI_INTERNALS__.invoke('close_chat', { workId: 'tidewater', conversationId: conversation }), id);
        await eventually(() => browser.execute(() => Boolean(document.querySelector('vv-tray-offer .offer'))), Boolean, { message: 'the offer' });
        const shown = await browser.execute(`return (${offer})(document.querySelector('vv-tray-offer .offer'))`);
        assert.deepEqual(shown, expected);
      });
    } finally {
      await board.close();
    }
  });

  test(`agentmemory-4 · the context group of a root's menu matches EstadosContextoRaiz in ${appearance}`, async () => {
    // MenusRaices was redrawn on 24 December 2026 without the group; EstadosContextoRaiz draws it.
    const board = await drawn(prefix, 'EstadosContextoRaiz');
    try {
      // The board draws the checked row with the pointer on it; in the app it is at rest.
      await board.evaluate(`document.querySelectorAll('[data-active]').forEach((item) => item.removeAttribute('data-active'))`);
      const expected = await board.evaluate(`(${group})(document.querySelector('.vv-menu[role="menu"]'))`);
      await inRootActions(async ({ browser }) => {
        await sizeViewport(browser, 1440, 900);
        await browser.execute((name) => [...document.querySelectorAll('.root-row')].find((row) => row.textContent.trim() === name)
          .dispatchEvent(new MouseEvent('contextmenu', { bubbles: true, cancelable: true })), 'Theo');
        await eventually(() => browser.execute(() => document.querySelectorAll('.root-context [role="menuitemradio"]').length), (count) => count === 3, { message: 'the context group' });
        const shown = await browser.execute(`return (${group})([...document.querySelectorAll('.vv-menu[role="menu"]')].find((item) => item.textContent.includes('Renombrar…')))`);
        assert.deepEqual(shown, expected);
      }, { appearance });
    } finally {
      await board.close();
    }
  });

  test(`agentmemory-4 · a root sent every turn or never says so in its row and its menu, as EstadosContextoRaiz draws it, in ${appearance}`, async () => {
    const board = await drawn(prefix, 'EstadosContextoRaiz');
    try {
      const expected = await board.evaluate(`(${labelled})([...document.querySelectorAll('.st-frame > .vv-row')])`);
      await inRootActions(async ({ browser }) => {
        await sizeViewport(browser, 1440, 900);
        const shown = () => browser.execute(`return (${labelled})([...document.querySelectorAll('.root-row')])`);
        await eventually(shown, (rows) => rows.length === expected.length, { message: 'the labels of the rows' }).catch(() => undefined);
        assert.deepEqual(await shown(), expected);
        // Neither page has been opened: what the menu ticks is what the file says.
        await browser.execute(() => [...document.querySelectorAll('.root-row')].find((row) => row.querySelector('.root-row-name').textContent.trim() === 'Theo')
          .dispatchEvent(new MouseEvent('contextmenu', { bubbles: true, cancelable: true })));
        const checked = () => browser.execute(() => [...document.querySelectorAll('.root-context [role="menuitemradio"]')].map((item) => item.getAttribute('aria-checked')));
        assert.deepEqual(await eventually(checked, (items) => items.length === 3, { message: 'the three ways' }), ['false', 'false', 'true']);
      }, { appearance, prepare: keptFromBefore });
    } finally {
      await board.close();
    }
  });
}

test('agentmemory-4 · an empty tray says so calmly, as PorRevisar draws it', async () => {
  const board = await drawn('', 'PorRevisar');
  try {
    const expected = await board.evaluate(`[...document.querySelectorAll('.vv-meta')].filter((item) => item.textContent.trim() === 'No hay nada por revisar.').map((item) => [item.textContent.trim(), getComputedStyle(item).fontSize, getComputedStyle(item).color])`);
    await withTeam({ appearance: 'light' }, async (browser) => {
      await sizeViewport(browser, 1440, 900);
      await openMemory(browser);
      await clickIn(browser, 'vv-memory-team ki-button', 'Abrir');
      await eventually(() => browser.execute(() => Boolean(document.querySelector('vv-memory-tray'))), Boolean, { message: 'the tray' });
      const shown = await eventually(() => browser.execute(() => [...document.querySelectorAll('vv-memory-tray .vv-meta')].map((item) => [item.textContent.trim(), getComputedStyle(item).fontSize, getComputedStyle(item).color])), (rows) => rows.length > 0, { message: 'the empty tray' });
      assert.deepEqual(shown, expected);
    });
  } finally {
    await board.close();
  }
});
