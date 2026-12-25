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
import { eventually, page, openView } from '../support/ui.mjs';

// PropBarra draws one «Revisar» where the bar had «Revisar» and «Comprobar».
const BAR = ['Revisar', 'Borrador', 'Marcar como publicada', 'Más acciones del ciclo'];

const has = (words, text) => words.some((word) => word.includes(text));

test('workspace-3 · the title bar carries «Mapa», «Métricas» and the cycle actions of the open part, and no other view', async () => {
  const opened = await openPart2('Light');
  try {
    const { browser } = opened;
    const words = await page(browser, 'shownWords', 'titleBar');
    for (const label of BAR) assert.ok(has(words, label), `the title bar of a part shows "${label}"`);
    for (const view of ['Mapa', 'Métricas']) {
      await openView(browser, view);
      await eventually(() => page(browser, 'shownWords', 'titleBar'), (found) => has(found, view === 'Mapa' ? 'Mapa' : 'Métricas'), { message: `the ${view} view open` });
      const shown = await page(browser, 'shownWords', 'titleBar');
      for (const label of ['Revisar', 'Borrador', 'Marcar como publicada']) assert.ok(!has(shown, label), `the title bar on ${view} does not show "${label}": they are the actions of a part`);
      const buttons = await browser.execute(() => [...document.querySelectorAll('header ki-button, header button')].map((button) => button.textContent.trim()));
      for (const destination of ['Cronología', 'Canon', 'Calendario']) assert.ok(!buttons.includes(destination), `the title bar has no button «${destination}»`);
      assert.equal(await browser.execute(() => document.querySelector('vv-title-views [aria-pressed="true"]')?.textContent.trim()), view, 'the bar marks the view that is open');
      // The lateral stays, and marks the one that is open.
      assert.ok((await page(browser, 'find', 'Ramas', 'navigator')).length > 0, `the lateral is on screen in ${view}`);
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
    assert.ok(has(await page(browser, 'shownWords', 'titleBar'), 'Capítulo 5'), 'the trail of the bar says where the branch sits');
    assert.ok(words.some((word) => /^\d+ min de lectura$/.test(word)), 'the header shows the reading time');
    assert.equal(await browser.execute(() => getComputedStyle(document.querySelector('main h1')).letterSpacing), '-0.32px', 'the title is tracked as Main draws it');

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

// Cierre draws the bar with no action of a part (PropBarra, acciones="version"): the part, published, cannot be marked again from it.
test('workspace-3 · the close screen keeps the bar and its menu, with no cycle action and no «Marcar como publicada»', async () => {
  await withClose({ appearance: 'light' }, async ({ browser }) => {
    await publish(browser);
    await ready(browser);
    const words = await page(browser, 'shownWords', 'titleBar');
    for (const label of ['Cierre de ciclo', 'Más acciones']) assert.ok(has(words, label), `the title bar of the close shows "${label}"`);
    for (const label of ['Revisar', 'Borrador', 'Marcar como publicada']) assert.ok(!has(words, label), `the title bar of the close does not show "${label}"`);
  });
});
