// Where a passing notice stands. Decisiones, the boards of Notas, Entregas and ChatGuardarNota centre it on the column it
// speaks of, 24 over its foot (in the chat, just over the field), and not on the window.
import assert from 'node:assert/strict';
import { mkdirSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { setTimeout as sleep } from 'node:timers/promises';
import { launchApp } from '../support/app.mjs';
import { enlarge, rowAction, withConversations } from '../support/chat-window.mjs';
import { sizeViewport } from '../support/design-page.mjs';
import { inMaps, openMap } from '../support/maps.mjs';
import { notebookSpace, openNotebook, writeDecision } from '../support/notebook.mjs';
import { NOTES, openNotes, openRowOf, press } from '../support/notes.mjs';
import { NOW as OUTLINE_NOW, RESUMED, WORK, inOutline, openOutline, serialSpace } from '../support/outline-views.mjs';
import { DAY, NOW, makeStateSpace } from '../support/publication.mjs';
import { launchAt } from '../support/resume.mjs';
import { removeSpace } from '../support/space.mjs';
import { eventually, openView, openWork, page, togglePanel } from '../support/ui.mjs';

/** How far the middle of the notice is from the middle of the column, and how far over the column's foot it ends. */
async function placeOfNotice(browser, column) {
  const shown = () => browser.execute(() => [...document.querySelectorAll('ki-toast')].some((toast) => toast.getBoundingClientRect().width > 0));
  await eventually(shown, Boolean, { message: 'the notice' });
  // The pill slides in.
  await sleep(600);
  return browser.execute((column) => {
    const pill = [...document.querySelectorAll('ki-toast')].map((toast) => toast.getBoundingClientRect()).find((box) => box.width > 0);
    const under = document.querySelector(column).getBoundingClientRect();
    return [Math.round(pill.left + pill.width / 2 - under.left - under.width / 2), Math.round(under.bottom - pill.bottom)];
  }, column);
}

function stands(place, over, what) {
  assert.ok(Math.abs(place[0]) <= 1 && Math.abs(place[1] - over) <= 1, `${what}: ${place[0]} off the middle and ${place[1]} over the foot, drawn 0 and ${over}`);
}

async function inApp(space, run, options) {
  let app;
  try {
    app = await launchApp(space, options);
    await openWork(app.browser);
    await sizeViewport(app.browser, 1440, 900);
    await run(app.browser);
  } finally {
    await app?.close();
    removeSpace(space);
  }
}

test('Decisiones: the notice is centred on the list, not on the decision open beside it, with the panel open', () => inApp(notebookSpace(), async (browser) => {
  await openNotebook(browser);
  await togglePanel(browser);
  await writeDecision(browser, 'La barca se hunde en febrero.');
  await eventually(() => browser.execute(() => Boolean(document.querySelector('vv-notebook-pane vv-side'))), Boolean, { message: 'the decision open beside the list' });
  stands(await placeOfNotice(browser, 'vv-notebook-pane .sheet'), 24, 'Decisiones');
}));

const withNote = () => {
  const space = notebookSpace();
  mkdirSync(path.join(space, NOTES), { recursive: true });
  writeFileSync(path.join(space, NOTES, 'muelle.md'), '---\ntype: Note\ntitle: El muelle\n---\n\nLa marea sube.\n');
  return space;
};

test('Notas: the notice is centred on the note, not astride the list', () => inApp(withNote(), async (browser) => {
  await openNotes(browser);
  await openRowOf(browser, 'El muelle');
  await press(browser, 'Quitar', 'vv-note-view');
  await press(browser, 'Quitar', 'vv-note-question');
  stands(await placeOfNotice(browser, 'vv-notes-page .open'), 24, 'Notas');
}));

test('Entregas: the notice is centred on the month, without the panel at its right', () => inApp(makeStateSpace({ part2: { status: 'scheduled', planned: DAY } }), async (browser) => {
  await openView(browser, 'Calendario');
  await eventually(() => browser.execute((day) => {
    const entry = document.querySelector(`vv-calendar [data-date="${day}"] .entry`);
    entry?.click();
    return Boolean(entry);
  }, DAY), Boolean, { message: 'the planned part' });
  await eventually(() => browser.execute(() => {
    const button = [...document.querySelectorAll('vv-calendar ki-button')].find((item) => item.textContent.trim() === 'Quitar la fecha');
    button?.click();
    return Boolean(button);
  }), Boolean, { message: '«Quitar la fecha»' });
  stands(await placeOfNotice(browser, 'vv-calendar .page'), 24, 'Entregas');
}, { env: { VIVARIUM_DEBUG_NOW: NOW } }));

test('the Tablero: the notice of a part that moved is centred on it, not on the window', async () => {
  const space = serialSpace();
  const app = await launchAt(space, OUTLINE_NOW);
  try {
    await sizeViewport(app.browser, 1440, 900);
    await openOutline(app.browser);
    await inOutline(app.browser, 'press', 'Mover partes en el Tablero');
    await eventually(() => inOutline(app.browser, 'board'), (view) => view?.columns.length === 4, { message: 'the Tablero' });
    await inOutline(app.browser, 'altArrow', RESUMED.slice(WORK.length + 1), 'ArrowDown');
    stands(await placeOfNotice(app.browser, 'vv-outline-board .dt-main'), 24, 'the Tablero');
  } finally {
    await app.close();
    removeSpace(space);
  }
});

test('the chat in the whole window: the notice stands over the field, beside the list', () => withConversations({}, async (browser) => {
  await enlarge(browser);
  await rowAction(browser, 'La noche del faro', 'Guardar como nota en el Cuaderno');
  stands(await placeOfNotice(browser, 'vv-chat-window main'), 178, 'the chat');
}));

test('the Mapa over the Cuaderno: the notice is drawn in sight, on the window, and back on the page after it', () => inMaps(async (browser) => {
  await sizeViewport(browser, 1440, 900);
  await openNotebook(browser);
  await openMap(browser);
  // Deleting a relationship from its line says so, with «Recuperar».
  await browser.execute(() => {
    const line = [...document.querySelectorAll('vv-map svg [data-from]')].find((item) => item.getAttribute('class').startsWith('relationship'));
    document.querySelector(`vv-map [data-hit="${line.id}"]`).dispatchEvent(new MouseEvent('click', { bubbles: true }));
  });
  await eventually(() => page(browser, 'find', 'Eliminar relación…', 'panel'), (hits) => hits.length > 0, { message: 'the panel of the relationship' });
  await page(browser, 'click', 'Eliminar relación…', 'panel');
  await eventually(() => page(browser, 'find', 'Eliminar', 'dialog'), (hits) => hits.length > 0, { message: 'the question' });
  await page(browser, 'click', 'Eliminar', 'dialog');
  // The Cuaderno stays mounted and hidden under the Mapa: a notice drawn in it would never be seen.
  stands(await placeOfNotice(browser, 'body'), 44, 'the Mapa');
  await openNotebook(browser);
  await writeDecision(browser, 'La barca se hunde en febrero.');
  await eventually(() => browser.execute(() => Boolean(document.querySelector('vv-notebook-pane vv-side'))), Boolean, { message: 'the decision open beside the list' });
  stands(await placeOfNotice(browser, 'vv-notebook-pane .sheet'), 24, 'Decisiones after the Mapa');
}));
