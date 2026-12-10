// gdd:mentions-7
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { artboardRenderer } from '../support/artboard.mjs';
import { Differences, sizeViewport } from '../support/design-page.mjs';
import { marks, mentionSpace, openMentionApp, showMentions, useMark } from '../support/mentions.mjs';
import { openRoot } from '../support/roots.mjs';
import { removeSpace } from '../support/space.mjs';
import { eventually, page } from '../support/ui.mjs';

function measureEditor() {
  const style = (selector) => getComputedStyle(document.querySelector(selector));
  const idle = style('.vv-mention:not(.vv-mention-on)');
  const active = style('.vv-mention-on');
  const pop = style('main .vv-pop[role="dialog"]');
  const word = document.querySelector('.vv-mention-on').getBoundingClientRect();
  const preview = document.querySelector('main .vv-pop[role="dialog"]').getBoundingClientRect();
  return {
    underline: idle.textDecorationStyle,
    color: idle.textDecorationColor,
    offset: idle.textUnderlineOffset,
    thickness: idle.textDecorationThickness,
    activeUnderline: active.textDecorationStyle,
    activeWash: active.backgroundColor,
    popWidth: pop.width,
    popPadding: pop.padding,
    popGap: pop.gap,
    popBackground: pop.backgroundColor,
    popShadow: pop.boxShadow,
    previewOffsetX: Math.round(preview.left - word.left),
    previewOffsetY: Math.round(preview.top - word.bottom),
  };
}

function measureRoot() {
  const heading = [...document.querySelectorAll('main h2')].find((item) => item.textContent.trim() === 'Menciones');
  const section = heading.closest('section');
  const row = getComputedStyle(section.querySelector('a'));
  const sentence = getComputedStyle(section.querySelector('a span:last-child'));
  return {
    heading: getComputedStyle(heading).fontSize,
    gap: getComputedStyle(section).gap,
    rowColumn: row.gridTemplateColumns.split(' ')[0],
    rowGap: row.gap,
    rowPadding: row.padding,
    rowBorder: row.borderTop,
    sentenceSize: sentence.fontSize,
    sentenceLine: sentence.lineHeight,
    sentenceColor: sentence.color,
  };
}

function measureMenu() {
  const menu = [...document.querySelectorAll('.vv-menu')].find((item) => item.textContent.includes('Abrir raíz'));
  const active = menu.querySelector('[data-active]');
  const box = getComputedStyle(menu);
  const row = getComputedStyle(active);
  return {
    width: box.width,
    frame: box.backgroundColor,
    shadow: box.boxShadow,
    activeColor: row.color,
    activeWash: row.backgroundColor,
    rowHeight: row.minHeight,
  };
}

function measureEmpty() {
  const button = [...document.querySelectorAll('ki-button')].find((item) => item.textContent.trim() === 'Añadir alias' && item.getAttribute('variant') === 'secondary');
  const section = button.parentElement.parentElement;
  const box = getComputedStyle(section);
  const [heading, text] = section.children;
  return {
    heading: getComputedStyle(heading).fontWeight,
    color: getComputedStyle(text).color,
    padding: box.paddingTop,
    gap: box.gap,
    border: box.borderTop,
    button: button.getAttribute('size'),
    icon: button.querySelector('ki-icon[slot=start]')?.getAttribute('name'),
  };
}

function measureLoading() {
  const status = [...document.querySelectorAll('[role=status]')].find((item) => item.textContent.includes('Recalculando menciones'));
  const bar = status.previousElementSibling;
  const first = bar.matches('.mention-skeleton') ? bar.firstElementChild : bar.previousElementSibling.previousElementSibling;
  const style = getComputedStyle(first);
  return { label: status.textContent.trim(), color: getComputedStyle(status).color, height: style.height,
    radius: style.borderRadius, fill: style.backgroundColor };
}

function compare(app, drawing, name) {
  const differences = new Differences(name);
  for (const [key, value] of Object.entries(drawing)) differences.equal(key, app[key], value);
  differences.assertNone();
}

for (const [appearance, prefix] of [['light', ''], ['dark', 'Oscuro']]) {
  test(`mentions-7 · the preview, menu and root states match in ${appearance}`, async (t) => {
    const renderer = await artboardRenderer();
    t.after(() => renderer.close());
    const main = await renderer.render(`${prefix}Main`);
    const editor = await main.page.evaluate(measureEditor);
    const root = await renderer.render(`${prefix}Raiz`);
    const list = await root.page.evaluate(measureRoot);
    const menuBoard = await renderer.render(`${prefix}MenusEscribir`);
    const menu = await menuBoard.page.evaluate(measureMenu);
    const states = await renderer.render(`${prefix}EstadosRaiz`);
    const empty = await states.page.evaluate(measureEmpty);
    const loading = await states.page.evaluate(measureLoading);
    const space = mentionSpace();
    const app = await openMentionApp(space, { appearance });
    t.after(async () => {
      await app.close();
      removeSpace(space);
    });
    const { browser } = app;
    await sizeViewport(browser, 1440, 900);
    await eventually(() => marks(browser), (items) => items.includes('Nora Vance'));
    await useMark(browser, 'Nora Vance', 'mouseover');
    await eventually(() => page(browser, 'find', 'Abrir raíz', 'editor'), (hits) => hits.length > 0);
    compare(await browser.execute(measureEditor), editor, 'The writing view');
    await useMark(browser, 'Nora Vance', 'contextmenu');
    await eventually(() => browser.execute(() => document.activeElement?.matches('.mention-menu [role=menuitem]')), Boolean);
    assert.equal(await browser.execute(() => document.activeElement?.hasAttribute('data-active')), true);
    compare(await browser.execute(measureMenu), menu, 'The focused mention menu');
    await browser.execute(() => {
      const pane = document.querySelector('vv-editor-pane .pane');
      pane.style.maxHeight = '240px';
      pane.scrollTop = 48;
    });
    await eventually(() => browser.execute(() => document.querySelector('.mention-menu') === null), Boolean, { message: 'the menu to close on a pane scroll' });
    await showMentions(browser, 'Nora Vance');
    compare(await browser.execute(measureRoot), list, 'The root mentions');
    await browser.execute(() => {
      const observer = new MutationObserver(() => {
        const section = document.querySelector('.mention-pending[aria-busy=true]');
        if (!section) return;
        const status = section.querySelector('[role=status]');
        const style = getComputedStyle(section.querySelector('.mention-skeleton span'));
        window.mentionedLoading = { label: status.textContent.trim(), color: getComputedStyle(status).color,
          height: style.height, radius: style.borderRadius, fill: style.backgroundColor,
          reserved: section.getBoundingClientRect().height };
        observer.disconnect();
      });
      observer.observe(document.querySelector('main.root-paper'), { childList: true, subtree: true, attributes: true });
    });
    await openRoot(browser, 'Nora e Iris');
    await eventually(() => browser.execute(() => document.querySelector('.mention-empty p')?.textContent), (copy) => copy?.includes('aún no aparece en ninguna rama'));
    compare(await browser.execute(measureEmpty), empty, 'The empty Mentions section');
    const pending = await browser.execute(() => window.mentionedLoading);
    assert.ok(pending?.reserved >= 100, 'the loading state reserves room inside the card');
    compare(pending, loading, 'The recalculating Mentions section');
  });
}
