import assert from 'node:assert/strict';
import { test } from 'node:test';
import { artboardRenderer } from '../support/artboard.mjs';
import { sizeViewport } from '../support/design-page.mjs';
import { WORD, openSpellingPart, openSpellingSettings, spellingApp, spellingSpace, waitForMarks, writeDictionary } from '../support/spelling.mjs';
import { closeWork, eventually, page } from '../support/ui.mjs';

function measureMark() {
  const mark = document.querySelector('.vv-spell');
  const css = getComputedStyle(mark);
  return [mark.textContent, css.textDecorationLine, css.textDecorationStyle, css.textDecorationColor,
    css.textDecorationThickness, css.textUnderlineOffset];
}

function measureStatus() {
  const footer = document.querySelector('footer');
  const icon = footer.querySelector('ki-icon[name="spell-check"]');
  const item = icon.parentElement;
  const css = getComputedStyle(item);
  const { width, height } = icon.getBoundingClientRect();
  const chrome = getComputedStyle(footer);
  const itemBox = item.getBoundingClientRect();
  const savedBox = footer.firstElementChild.getBoundingClientRect();
  return {
    text: item.textContent.trim(), width, height, gap: css.gap, color: css.color, fontSize: css.fontSize,
    bar: [chrome.padding, chrome.gap, chrome.minHeight, chrome.borderTopColor],
    order: [...footer.children].indexOf(item),
    afterSave: itemBox.left - savedBox.right,
    aligned: (itemBox.top + itemBox.bottom - savedBox.top - savedBox.bottom) / 2,
  };
}

function measureSettings() {
  const heading = [...document.querySelectorAll('h2')].find((item) => item.textContent === 'Ortografía');
  const copy = heading.nextElementSibling;
  const input = heading.parentElement.querySelector('ki-input');
  return {
    heading: [heading.textContent, getComputedStyle(heading).fontSize, getComputedStyle(heading).fontWeight],
    copy: [copy.textContent.trim(), getComputedStyle(copy).color, getComputedStyle(copy).fontSize],
    input: [input.label, input.size, input.placeholder, input.querySelector('ki-button').variant],
    words: [...heading.parentElement.querySelectorAll('ki-icon-button')].map((button) => {
      const chip = button.parentElement;
      const css = getComputedStyle(chip);
      return [chip.textContent.trim(), button.label, button.variant, button.size, button.querySelector('ki-icon').name,
        css.backgroundColor, css.borderRadius, css.padding, css.lineHeight, css.gap];
    }),
  };
}

function measureSwitch() {
  const control = document.querySelector('ki-switch');
  const label = control.previousElementSibling;
  const controlBox = control.getBoundingClientRect();
  const row = control.parentElement.getBoundingClientRect();
  const css = getComputedStyle(control.parentElement);
  return {
    label: label.textContent.trim(),
    name: control.getAttribute('aria-label') ?? control.getAttribute('label'),
    edge: controlBox.right - row.right,
    left: label.getBoundingClientRect().left - row.left,
    width: controlBox.width, height: controlBox.height, gap: css.gap, alignment: css.alignItems,
  };
}

function measureMenu() {
  const item = [...document.querySelectorAll('[role="menuitem"]')].find((item) =>
    item.textContent.trim() === 'Añadir al diccionario propio');
  const menu = item.closest('[role="menu"]');
  const box = menu.getBoundingClientRect();
  const row = item.getBoundingClientRect();
  const css = getComputedStyle(menu);
  return {
    width: box.width, height: box.height,
    item: [row.left - box.left, row.top - box.top, row.width, row.height],
    style: [css.backgroundColor, css.borderRadius, css.boxShadow, css.fontSize],
    // Every row, as the artboard lays them out: guesses first (the first bold and tinted), a divider, then the three actions.
    rows: [...menu.querySelectorAll('[role="menuitem"]')].map((entry) => {
      const box = entry.getBoundingClientRect();
      const look = getComputedStyle(entry);
      return [entry.textContent.trim(), box.top - menu.getBoundingClientRect().top, box.height, look.fontWeight, look.backgroundColor, look.color];
    }),
    dividers: [...menu.querySelectorAll('.vv-sep')].map((line) => line.getBoundingClientRect().top - menu.getBoundingClientRect().top),
  };
}

for (const [appearance, prefix] of [['light', ''], ['dark', 'Oscuro']]) {
  test(`spelling-6 · the spelling underline, bar and settings match in ${appearance}`, async (t) => {
    const renderer = await artboardRenderer();
    t.after(() => renderer.close());
    const editorDrawing = (await renderer.render(`${prefix}SinIA`)).page;
    const barDrawing = (await renderer.render('BarraEstado')).page;
    if (prefix) {
      await barDrawing.evaluate(() => {
        document.documentElement.classList.add('vv-dark');
        document.documentElement.setAttribute('data-ki-color-scheme', 'dark');
      });
    }
    const settingsDrawing = (await renderer.render(`${prefix}AjustesSecciones`)).page;
    const switchDrawing = (await renderer.render('OscuroTokens')).page;
    const menuDrawing = (await renderer.render(`${prefix}MenusEscribir`)).page;
    const space = spellingSpace(t, 'Una tristesa.\n');
    writeDictionary(space, ['Calloway', 'Ris', 'porfa']);
    // «tristes» is the drawn second guess; the fixed dictionary of the debug build knows it, as the Mac's does.
    const { browser } = await spellingApp(t, space, { appearance, env: { VIVARIUM_DEBUG_SPELLING: 'vio a y la dijo sí una otra tristeza tristes' } });
    await sizeViewport(browser, 1440, 900);
    await openSpellingPart(browser);
    await waitForMarks(browser, [WORD]);
    assert.deepEqual(await browser.execute(measureMark), await editorDrawing.evaluate(measureMark));
    assert.deepEqual(await browser.execute(measureStatus), await barDrawing.evaluate(measureStatus));
    await browser.execute(() => document.querySelector('[data-spelling]').dispatchEvent(new MouseEvent('contextmenu', {
      bubbles: true, cancelable: true, button: 2,
    })));
    await eventually(() => page(browser, 'find', 'Añadir al diccionario propio'), (hits) => hits.length === 1);
    assert.deepEqual(await browser.execute(measureMenu), await menuDrawing.evaluate(measureMenu));
    assert.deepEqual(await browser.execute(() =>
      [...document.querySelectorAll('.spelling-menu [role="menuitem"]')].map((item) => item.textContent.trim())),
    // Corrected for the owner decision of 2026-12-11 (spelling-suggestions-1): the menu now shows every row the artboard draws.
    ['tristeza', 'tristes', 'Añadir al diccionario propio', 'Ignorar en este árbol', 'Crear raíz «tristesa»…']);
    await closeWork(browser);
    await openSpellingSettings(browser);
    assert.deepEqual(await browser.execute(measureSettings), await settingsDrawing.evaluate(measureSettings));
    assert.deepEqual(await browser.execute(measureSwitch), await switchDrawing.evaluate(measureSwitch));
  });
}
