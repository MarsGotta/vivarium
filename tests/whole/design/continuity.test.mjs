// A file's links that lead nowhere are an item of Salud drawn as Ajustes draws its items, and the export row of Ajustes › Voz
// matches EstadosContinuidad, in light and dark. The phrases a decision retired are not in Salud: they live in Cuaderno › Decisiones
// (owner's design of 13 December).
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
import { eventually, openWork, page, waitForLibrary, chooseFromSpaceMenu } from '../support/ui.mjs';
import { makeVoiceSpace } from '../support/voice.mjs';

/**
 * How the part of a screen called `which` is drawn, read the same way in the app and on the artboard: an item of Salud
 * (its status, its heading, its line and its button), or the export line of the Voz panel.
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
  if (which === 'line') {
    const scope = document.querySelector(selector);
    return { line: look(scope), label: look(scope.firstElementChild), hint: look(scope.querySelector('.vv-meta')), button: look(scope.querySelector('ki-button')) };
  }
  // An item of Salud: the row whose heading starts with `selector`, in the list of «Salud del proyecto».
  const item = [...document.querySelectorAll('ki-list-item')].find((row) => row.textContent.trim().startsWith(selector));
  return {
    item: look(item), status: look(item.querySelector('ki-status')), line: look(item.querySelector('[slot="secondary"]')),
    button: look(item.querySelector('ki-button')),
  };
}

for (const [appearance, prefix] of [['light', ''], ['dark', 'Oscuro']]) {
  test(`continuity-3 · a file's links that lead nowhere are an item of Salud drawn as Ajustes in ${appearance}`, async (t) => {
    const space = decisionSpace();
    mkdirSync(path.join(space, 'tidewater/branches/ep3-harvest-festival'), { recursive: true });
    writeFileSync(path.join(space, 'tidewater/branches/ep3-harvest-festival/notes.md'),
      '---\ntype: Reference\ntitle: Notas de la cala\n---\n\nVer [nada](nada.md) y [otro](otro.md).\n');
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
    const board = (await renderer.render(`${prefix}Ajustes`)).page;
    await openWork(browser);
    await chooseFromSpaceMenu(browser, 'Ajustes');
    await eventually(() => browser.getWindowHandles(), (handles) => handles.includes('settings'));
    await browser.switchToWindow('settings');
    await eventually(() => page(browser, 'find', 'Modelos y salud'), (hits) => hits.length > 0);
    await page(browser, 'click', 'Modelos y salud');
    const heading = 'Enlaces que no llevan a ningún sitio';
    await eventually(() => browser.execute((text) => [...document.querySelectorAll('vv-health-settings ki-list-item')].some((row) => row.textContent.includes(text)), heading),
      Boolean, { message: 'the item of the notes' });
    const shown = await browser.execute(() => document.querySelector('vv-health-settings').innerText);
    assert.match(shown, /«Notas de la cala» tiene 2 enlaces que no llevan a ningún sitio\./);
    assert.ok(!/notes\.md|\.md\b|siguen contando/.test(shown), 'no file name, no retired phrases in Salud');
    // Ajustes.dc.html draws no item for links that lead nowhere; «Un enlace roto» is its item of the same kind: a warning with a button.
    const drawn = await board.evaluate(measure, { which: 'item', selector: 'Un enlace roto' });
    // The board leaves the line under the item at 12 points; Ajustes reads at 13 everywhere (settings-9, the author's design round).
    Object.assign(drawn.line, { fontSize: '13px', lineHeight: '18px' });
    assert.deepEqual(await browser.execute(measure, { which: 'item', selector: heading }), drawn, 'the item of Salud');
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
    const drawn = await board.evaluate(measure, { which: 'line', selector: '.st-cell:nth-child(1) .st-line' });
    const actual = await browser.execute(measure, { which: 'line', selector: 'vv-voice-settings .line:has(.export-hint)' });
    assert.deepEqual(actual, drawn, 'the export line');
  });
}
