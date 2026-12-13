// gdd:models-1 — The «Modelos por tarea» section of Ajustes is drawn in AjustesSecciones (and its dark twin): its title, its words,
// each task's row with its name, its hint and its two selects, and the words of every option the drawing offers.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { launchApp } from '../support/app.mjs';
import { artboardRenderer } from '../support/artboard.mjs';
import { sizeViewport } from '../support/design-page.mjs';
import { openSection } from '../support/settings.mjs';
import { makeSpace, removeSpace } from '../support/space.mjs';
import { eventually, waitForLibrary } from '../support/ui.mjs';

// Read on the drawing's frame and on the app's section, by what each element carries, so that what the app must have comes from the drawing.
function measure(rootSelector) {
  const root = rootSelector === 'frame'
    ? [...document.querySelectorAll('.st-frame')].find((frame) => frame.querySelector('h2')?.textContent.trim() === 'Modelos por tarea')
    : document.querySelector(rootSelector);
  const norm = (text) => text.replace(/\s+/g, ' ').trim();
  const style = (element) => {
    const css = getComputedStyle(element);
    return [css.fontFamily, css.fontSize, css.lineHeight, css.fontWeight, css.color].join('|');
  };
  const box = (element) => element.getBoundingClientRect();
  const heading = root.querySelector('h2');
  const rows = [...root.querySelectorAll('.task, .st-task')];
  const intro = [...root.querySelectorAll('*')].find((element) => !element.children.length && norm(element.textContent).startsWith('Qué modelo hace cada tarea'));
  const first = rows[0];
  const name = first.querySelector('span');
  const rowStyle = getComputedStyle(first);
  const selects = (row) => [...row.querySelectorAll('ki-select')];
  return {
    heading: [norm(heading.textContent), style(heading)],
    intro: [norm(intro.textContent), style(intro)],
    rows: rows.map((row) => [norm(row.querySelector('span').textContent), norm(row.querySelector('.vv-meta').textContent)]),
    selects: rows.map((row) => selects(row).map((select) => [
      select.getAttribute('label') ?? select.label,
      select.getAttribute('size') ?? select.size,
      [...select.querySelectorAll('ki-option')].map((option) => norm(option.textContent)),
    ])),
    name: style(name),
    meta: [style(first.querySelector('.vv-meta')), first.querySelector('.vv-meta').className.includes('vv-meta')],
    row: [rowStyle.display, rowStyle.gridTemplateColumns, rowStyle.alignItems, rowStyle.columnGap],
    gaps: [box(intro).top - box(heading).bottom, box(first).top - box(intro).bottom, box(rows[1]).top - box(first).bottom].map(Math.round),
  };
}

for (const [appearance, prefix] of [['light', ''], ['dark', 'Oscuro']]) {
  test(`models-1 · the Modelos por tarea section matches AjustesSecciones in ${appearance}`, async (t) => {
    const renderer = await artboardRenderer();
    const space = makeSpace();
    const app = await launchApp(space, { appearance });
    t.after(async () => {
      await app.close();
      await renderer.close();
      removeSpace(space);
    });
    const { browser } = app;
    await sizeViewport(browser, 1440, 900);
    await waitForLibrary(browser);
    const board = (await renderer.render(`${prefix}AjustesSecciones`, { height: 2400 })).page;
    const drawn = await board.evaluate(measure, 'frame');
    await openSection(browser, 'Modelos por tarea', 'Qué modelo hace cada tarea y cuánto piensa');
    await eventually(() => browser.execute(() => document.querySelectorAll('vv-task-models-settings .task').length), (count) => count === 6, { message: 'the six tasks' });
    const actual = await browser.execute(measure, 'vv-task-models-settings section');
    for (const part of ['heading', 'intro', 'rows', 'selects', 'name', 'meta', 'gaps']) assert.deepEqual(actual[part], drawn[part], `Modelos por tarea: ${part} in ${appearance}`);
    assert.deepEqual(actual.row.slice(0, 1).concat(actual.row.slice(2)), drawn.row.slice(0, 1).concat(drawn.row.slice(2)), `Modelos por tarea: a task's row in ${appearance}`);
  });
}
