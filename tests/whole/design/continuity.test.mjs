// The groups of Salud and the export row of Ajustes › Voz match the artboards of EstadosContinuidad, in light and dark.
import assert from 'node:assert/strict';
import { mkdtempSync, mkdirSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { test } from 'node:test';
import { launchApp } from '../support/app.mjs';
import { artboardRenderer } from '../support/artboard.mjs';
import { fakeClaude } from '../support/claude-review.mjs';
import { sizeViewport } from '../support/design-page.mjs';
import { decisionSpace } from '../support/plot-decisions.mjs';
import { openSection } from '../support/settings.mjs';
import { removeSpace } from '../support/space.mjs';
import { eventually, openWork, page, waitForLibrary } from '../support/ui.mjs';
import { makeVoiceSpace } from '../support/voice.mjs';

/**
 * How the part of a screen called `which` is drawn, read the same way in the app and on the artboard: the first
 * group of Salud (its heading, hint, list, document line and one finding), or the export line of the Voz panel.
 */
function measure({ which, selector }) {
  const look = (element) => {
    const css = getComputedStyle(element);
    return {
      color: css.color, background: css.backgroundColor, fontSize: css.fontSize, fontWeight: css.fontWeight,
      lineHeight: css.lineHeight, radius: css.borderTopLeftRadius, padding: [css.paddingTop, css.paddingRight, css.paddingBottom, css.paddingLeft],
      border: [css.borderTopWidth, css.borderTopColor], gap: css.columnGap,
      variant: element.getAttribute('variant'), size: element.getAttribute('size'), tone: element.getAttribute('tone'),
    };
  };
  const scope = document.querySelector(selector);
  if (which === 'line') {
    return { line: look(scope), label: look(scope.firstElementChild), hint: look(scope.querySelector('.vv-meta')), button: look(scope.querySelector('ki-button')) };
  }
  const list = scope.querySelector('ki-list');
  const items = list.querySelectorAll('ki-list-item');
  return {
    heading: look(scope.querySelector('h3')), hint: look(scope.querySelector('.vv-meta')), list: look(list),
    name: look(items[0].querySelector('strong')), open: look(items[0].querySelector('ki-button')),
    status: look(items[1].querySelector('ki-status')), count: items.length >= 2,
  };
}

for (const [appearance, prefix] of [['light', ''], ['dark', 'Oscuro']]) {
  test(`continuity-3 · Salud and Ajustes › Voz match the ${appearance} artboard of continuity`, async (t) => {
    const space = decisionSpace();
    mkdirSync(path.join(space, 'escritura'), { recursive: true });
    writeFileSync(path.join(space, 'escritura/guia.md'), '# Guía\n\nUn [archivo perdido](falta.md).\n');
    const claude = fakeClaude({ state: 'connected' });
    const renderer = await artboardRenderer();
    const app = await launchApp(space, { appearance, env: claude.env });
    t.after(async () => {
      await app.close();
      await renderer.close();
      claude.close();
      removeSpace(space);
    });
    const { browser } = app;
    await sizeViewport(browser, 1440, 900);
    const board = (await renderer.render(`${prefix}EstadosContinuidad`, { height: 1180 })).page;
    await openWork(browser);
    await page(browser, 'click', 'Ajustes', 'navigator');
    await eventually(() => browser.getWindowHandles(), (handles) => handles.includes('settings'));
    await browser.switchToWindow('settings');
    await eventually(() => page(browser, 'find', 'Modelos y salud'), (hits) => hits.length > 0);
    await page(browser, 'click', 'Modelos y salud');
    await eventually(() => browser.execute(() => document.querySelectorAll('vv-health-groups ki-list').length), (count) => count > 0, { message: 'the groups' });
    const drawn = await board.evaluate(measure, { which: 'group', selector: '.st-cell:nth-child(1) .st-frame' });
    const actual = await browser.execute(measure, { which: 'group', selector: 'vv-health-groups' });
    assert.deepEqual(actual, drawn, 'the first group of Salud');
    assert.deepEqual(await browser.execute(measure, { which: 'group', selector: 'vv-health-groups:last-of-type' }), await board.evaluate(measure, { which: 'group', selector: '.st-cell:nth-child(2) .st-frame' }), 'a group of the links');
  });

  test(`continuity-4 · the export line of Voz matches the ${appearance} artboard`, async (t) => {
    const space = makeVoiceSpace();
    const renderer = await artboardRenderer();
    const app = await launchApp(space, { appearance });
    t.after(async () => {
      await app.close();
      await renderer.close();
      removeSpace(space);
    });
    const { browser } = app;
    await sizeViewport(browser, 1440, 900);
    const board = (await renderer.render(`${prefix}EstadosContinuidad`, { height: 1180 })).page;
    await waitForLibrary(browser);
    await openSection(browser, 'Voz', 'Exportar tu voz como skill');
    const drawn = await board.evaluate(measure, { which: 'line', selector: '.st-cell:nth-child(3) .st-line' });
    const actual = await browser.execute(measure, { which: 'line', selector: 'vv-voice-settings .line' });
    assert.deepEqual(actual, drawn, 'the export line');
  });
}
