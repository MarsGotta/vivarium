// The workspace audit (items 3 to 9, 12, 17, 23, 32): the title bar is the whole bar on every screen, the editor opens with its
// header row, the empty states draw what BarraTitulo, Main and EstadosEditor draw, and the selection bar has bold and italic.
// Where an artboard and a pinned scenario disagree, the scenario wins: writing-19 keeps the title 56 below the top of the editor
// (SinIA), where Main draws 52, and the Escuchar drawing keeps its title without the tighter tracking Main gives it.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { waitForText } from '../support/claude-review.mjs';
import { launchApp } from '../support/app.mjs';
import { publish, ready, withClose } from '../support/cycle-close.mjs';
import { openPart2 } from '../support/design-page.mjs';
import { at, chooseWork, prepareSpace, removeBranches } from '../support/resume.mjs';
import { removeSpace } from '../support/space.mjs';
import { eventually, page } from '../support/ui.mjs';

const BAR = ['Mapa', 'Métricas', 'Revisar', 'Borrador', 'Comprobar', 'Marcar como publicada', 'Más acciones del ciclo'];

const has = (words, text) => words.some((word) => word.includes(text));

test('workspace-3 · the title bar keeps the work views and the cycle actions on the map and the metrics, and does not fill the open one', async () => {
  const opened = await openPart2('Light');
  try {
    const { browser } = opened;
    for (const view of ['Mapa', 'Métricas']) {
      await page(browser, 'click', view, 'titleBar');
      await eventually(() => page(browser, 'shownWords', 'titleBar'), (words) => has(words, view === 'Mapa' ? 'Mapa general' : 'Métricas'), { message: `the ${view} view open` });
      const words = await page(browser, 'shownWords', 'titleBar');
      for (const label of BAR) assert.ok(has(words, label), `the title bar on ${view} shows "${label}"`);
      // Corrected for the owner report of 2026-12-12 (@assumed, workspace-trail-1): the open view is marked in the bar with
      // aria-current and the toggle's selected state; the button itself stays a quiet ki-button.
      const marked = await browser.execute((name) => [...document.querySelectorAll('header nav ki-button')]
        .filter((button) => button.getAttribute('aria-current') === 'page').map((button) => button.textContent.trim()), view);
      assert.deepEqual(marked, [view], `${view} is the one marked button in the bar`);
      await page(browser, 'click', view, 'titleBar');
    }
  } finally {
    await opened.close();
  }
});

test('workspace-9 · the editor opens with its header row, the reading time, bold and italic, and the question to the AI kept but unavailable', async () => {
  const opened = await openPart2('Light');
  try {
    const { browser } = opened;
    const words = (await page(browser, 'shownWords', 'editor')) ?? [];
    assert.ok(has(words, 'Rama · Episodio 3 · Capítulo 5'), `the row above the title says where the branch sits: ${words.slice(0, 8).join(' | ')}`);
    assert.ok((await page(browser, 'find', 'Qué es una rama', 'editor')).length > 0, 'the row has the "?" that says what a branch is');
    assert.ok(words.some((word) => /^\d+ min de lectura$/.test(word)), 'the header shows the reading time');
    assert.equal(await browser.execute(() => getComputedStyle(document.querySelector('main h1')).letterSpacing), '-0.3px', 'the title is tracked as Main draws it');

    assert.equal(await page(browser, 'selectWord', 2, 'quedo'), true);
    await eventually(() => page(browser, 'find', 'Negrita', null), (found) => found.length > 0, { message: 'the selection bar with bold' });
    assert.equal(await page(browser, 'isDisabled', 'Preguntar a la IA', null), true, 'the question to the AI is there but unavailable with no AI');
    assert.ok(has((await page(browser, 'shownWords', null)) ?? [], 'necesita una IA conectada'));
    await page(browser, 'click', 'Negrita', null);
    await eventually(() => page(browser, 'blockHtml', 2), (html) => /<strong>/.test(html), { message: 'bold applied to the selection' });
  } finally {
    await opened.close();
  }
});

test('workspace-4 · a tree with no branch says so, and its first branch is one click away', async () => {
  const space = prepareSpace();
  removeBranches(space, at(1, 9, 0));
  const app = await launchApp(space, { appearance: 'light' });
  try {
    const { browser } = app;
    await chooseWork(browser);
    await waitForText(browser, 'Este árbol aún no tiene ramas');
    const words = (await page(browser, 'shownWords', 'editor')) ?? [];
    assert.ok(has(words, 'Una rama es un trozo de texto: un episodio, un capítulo, una parte.'));
    assert.ok(has(words, 'Crear la primera rama'));
    await page(browser, 'click', 'Crear la primera rama', 'editor');
    await eventually(() => page(browser, 'shownWords', 'editor'), (found) => !has(found, 'Este árbol aún no tiene ramas'), { message: 'the empty state gone once the branch exists' });
  } finally {
    await app.close();
    removeSpace(space);
  }
});

test('workspace-3 · the close screen keeps the whole title bar, with "Marcar como publicada" unavailable for a part already published', async () => {
  await withClose({ appearance: 'light' }, async ({ browser }) => {
    await publish(browser);
    await ready(browser);
    const words = await page(browser, 'shownWords', 'titleBar');
    for (const label of BAR) assert.ok(has(words, label), `the title bar of the close shows "${label}"`);
    assert.equal(await page(browser, 'isDisabled', 'Marcar como publicada', 'titleBar'), true);
    await page(browser, 'click', 'Mapa', 'titleBar');
    await eventually(() => page(browser, 'shownWords', 'titleBar'), (found) => has(found, 'Mapa general'), { message: 'the map opened from the close' });
  });
});
