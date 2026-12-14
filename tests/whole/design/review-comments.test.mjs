// gdd:comments-8
import assert from 'node:assert/strict';
import { writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { launchApp } from '../support/app.mjs';
import { artboardRenderer } from '../support/artboard.mjs';
import { sizeViewport } from '../support/design-page.mjs';
import { PART_2 } from '../support/paths.mjs';
import { makeReviewSpace, openComments, reviewComment, seedComments } from '../support/review-comments.mjs';
import { bytes, removeSpace, splitBranch, text } from '../support/space.mjs';
import { eventually, page } from '../support/ui.mjs';

function measure() {
  const panel = document.querySelector('aside[aria-label="Panel"]');
  const strip = panel.querySelector('.vv-tab-line');
  const tabs = [...strip.querySelectorAll('a')].filter((tab) => getComputedStyle(tab).visibility === 'visible');
  const marks = [...document.querySelectorAll('main .vv-leaf')];
  const badge = [...panel.querySelectorAll('ki-badge')].find((item) => item.textContent.trim() === 'Norma');
  const card = badge.parentElement.parentElement;
  const pick = (node, properties) => properties.map((key) => getComputedStyle(node)[key]);
  return {
    dark: matchMedia('(prefers-color-scheme: dark)').matches,
    width: panel.getBoundingClientRect().width,
    height: panel.getBoundingClientRect().height,
    panel: pick(panel, ['backgroundColor', 'borderLeftWidth']),
    strip: pick(strip, ['paddingLeft', 'paddingRight']),
    tabs: tabs.map((tab) => ({
      name: tab.textContent.trim(),
      disabled: tab.hasAttribute('disabled'),
      left: tab.getBoundingClientRect().left,
      width: tab.getBoundingClientRect().width,
    })),
    card: pick(card, ['backgroundColor', 'borderRadius', 'borderTopWidth', 'paddingTop', 'rowGap']),
    diff: ['.vv-del', '.vv-add'].map((selector) => pick(card.querySelector(selector), ['color', 'backgroundColor', 'textDecorationLine'])),
    marks: marks.map((mark) => [mark.textContent, ...pick(mark, ['backgroundColor', 'borderRadius', 'paddingTop'])]),
  };
}

function measureDetached(selector) {
  const card = document.querySelector(selector);
  const css = getComputedStyle(card);
  return [css.backgroundColor, css.borderTopColor, css.borderTopStyle, css.borderRadius, css.paddingTop,
    css.rowGap, css.fontSize, css.lineHeight];
}

for (const [appearance, artboard, states] of [
  ['light', 'Revision', 'EstadosRevision'], ['dark', 'OscuroRevision', 'OscuroEstadosRevision'],
]) {
  test(`comments-8 · the comments tab, card and highlights match ${artboard}`, async () => {
    const space = makeReviewSpace();
    const voice = 'como hacía su padre';
    const continuity = 'Cuando la campana dio las diez';
    const source = text(space, PART_2).replace('tristeza', 'tristesa');
    writeFileSync(path.join(space, PART_2), `${source}\n${continuity}, Iris se volvió por fin.\n`);
    const { body } = splitBranch(bytes(space, PART_2));
    seedComments(space, [
      reviewComment(body, voice),
      reviewComment(body, 'tristesa', { label: 'norma', proposal: 'tristeza' }),
      reviewComment(body, continuity, { label: 'continuidad', proposal: null }),
      reviewComment(body, continuity, { quote: 'como quien espera un barco', proposal: null, rationale: 'La imagen funciona.' }),
    ]);
    const renderer = await artboardRenderer();
    let app;
    try {
      const drawn = await renderer.render(artboard);
      const expected = await drawn.page.evaluate(measure);
      const drawnStates = await renderer.render(states, { height: 2200 });
      const expectedDetached = await drawnStates.page.evaluate(measureDetached, '.st-card[style*="dashed"]');
      app = await launchApp(space, { appearance });
      await sizeViewport(app.browser, 1440, 900);
      await openComments(app.browser);
      await eventually(() => page(app.browser, 'find', 'Norma', 'panel'), (matches) => matches.length > 0,
        { message: 'the Norma comment card' });
      await app.browser.execute((quote) => {
        [...document.querySelectorAll('.ProseMirror .vv-leaf')].find((mark) => mark.textContent === quote).click();
      }, continuity);
      await eventually(() => app.browser.execute('return document.querySelector(".vv-leaf-on")?.textContent'),
        (quote) => quote === continuity, { message: 'the active continuity highlight' });
      const actual = await app.browser.execute(measure);
      assert.equal(actual.dark, appearance === 'dark');
      assert.ok(Math.abs(actual.width - expected.width) <= 1, 'panel width');
      assert.ok(Math.abs(actual.height - expected.height) <= 1, 'panel height');
      // Comments-8 and versions-3 share the three drawn tab positions.
      // Corrected for the owner decision of 2026-12-12 (Preparar is a tab after the drawn ones, @assumed).
      assert.deepEqual(actual.tabs.map(({ name }) => name.replace(/\d+$/, '')).filter((name) => name !== 'Preparar'), expected.tabs.map(({ name }) => name.replace(/\d+$/, '')), 'tab order');
      for (const [index, tab] of actual.tabs.filter(({ name }) => name !== 'Preparar').entries()) {
        assert.equal(tab.disabled, false, `${tab.name} is enabled`);
        assert.ok(Math.abs(tab.left - expected.tabs[index].left) <= 1, `${tab.name} left edge`);
        assert.ok(Math.abs(tab.width - expected.tabs[index].width) <= 1, `${tab.name} width ${tab.width} vs ${expected.tabs[index].width}`);
      }
      for (const key of ['panel', 'strip', 'card', 'diff', 'marks']) assert.deepEqual(actual[key], expected[key], key);
      await page(app.browser, 'click', '1 comentario suelto: su fragmento ya no está', 'panel');
      const detached = await eventually(() => app.browser.execute(measureDetached, '.review-loose'), Array.isArray,
        { message: 'the detached comment card' });
      assert.deepEqual(detached, expectedDetached, 'the detached card');
    } finally {
      if (app) await app.close();
      await renderer.close();
      removeSpace(space);
    }
  });
}
