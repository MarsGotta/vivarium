// gdd:models-1 — «Qué modelo hace cada tarea», the one place for the model of each task (P15; «Una sola fuente», 13
// December), is drawn in Ajustes (and its dark twin): its title and words, each task's row with its name, its hint and its two
// selects, and the words of every option the drawing offers, with Codex connected as the drawing has it.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { launchApp } from '../support/app.mjs';
import { artboardRenderer } from '../support/artboard.mjs';
import { fakeClaude } from '../support/claude-review.mjs';
import { sizeViewport } from '../support/design-page.mjs';
import { installCodex, loadedModels, openSection } from '../support/settings.mjs';
import { makeSpace, removeSpace } from '../support/space.mjs';
import { waitForLibrary } from '../support/ui.mjs';

// Read on the drawing and on the app's section, by what each element carries, so that what the app must have comes from the drawing.
function measure(rowSelector) {
  const norm = (text) => text.replace(/\s+/g, ' ').trim();
  const style = (element) => {
    const css = getComputedStyle(element);
    return [css.fontFamily, css.fontSize, css.lineHeight, css.fontWeight, css.color].join('|');
  };
  const rows = [...document.querySelectorAll(rowSelector)];
  const section = rows[0].closest('section');
  const heading = section.querySelector('h2');
  const hint = heading.nextElementSibling;
  const box = (element) => element.getBoundingClientRect();
  const first = rows[0];
  const rowStyle = getComputedStyle(first);
  const selects = (row) => [...row.querySelectorAll('ki-select')];
  const value = (select) => select.shadowRoot?.querySelector('[part~="value"]');
  return {
    heading: [norm(heading.textContent), style(heading)],
    hint: [norm(hint.textContent), style(hint)],
    rows: rows.map((row) => [norm(row.querySelector('span').textContent), norm(row.querySelector('.vv-meta').textContent)]),
    selects: rows.map((row) => selects(row).map((select) => [
      select.getAttribute('label') ?? select.label,
      select.getAttribute('size') ?? select.size,
      [...select.querySelectorAll('ki-option')].map((option) => norm(option.textContent)),
    ])),
    // R40: the value of a select stays on one line, from the left.
    values: rows.flatMap((row) => selects(row).map((select) => {
      const shown = value(select);
      const css = shown && getComputedStyle(shown);
      return css ? [css.whiteSpace, css.textAlign === 'left' ? 'start' : css.textAlign, Math.round(box(select).height)] : null;
    })),
    name: style(first.querySelector('span')),
    meta: style(first.querySelector('.vv-meta')),
    row: [rowStyle.display, rowStyle.alignItems, rowStyle.columnGap, rowStyle.gridTemplateColumns.split(' ').slice(1).join(' ')],
    gaps: [box(rows[0]).top - box(hint).bottom, box(rows[1]).top - box(rows[0]).bottom].map(Math.round),
  };
}

for (const [appearance, prefix] of [['light', ''], ['dark', 'Oscuro']]) {
  test(`models-1 · the models of every task match Ajustes in ${appearance}`, async (t) => {
    const renderer = await artboardRenderer();
    const space = makeSpace();
    const claude = fakeClaude();
    installCodex(claude);
    const app = await launchApp(space, { appearance, env: claude.env });
    t.after(async () => {
      await app.close();
      await renderer.close();
      claude.close();
      removeSpace(space);
    });
    const { browser } = app;
    await sizeViewport(browser, 1440, 900);
    await waitForLibrary(browser);
    const board = (await renderer.render(`${prefix}Ajustes`)).page;
    const drawn = await board.evaluate(measure, 'main .aj-task');
    await openSection(browser, 'Modelos y salud', 'Qué modelo hace cada tarea');
    await loadedModels(browser);
    const actual = await browser.execute(measure, 'vv-models-settings .task');
    for (const part of ['heading', 'hint', 'rows', 'selects', 'values', 'name', 'meta', 'row', 'gaps']) {
      assert.deepEqual(actual[part], drawn[part], `Qué modelo hace cada tarea: ${part} in ${appearance}`);
    }
    assert.ok(actual.values.every((entry) => entry?.[0] === 'nowrap'), 'every value on one line');
  });
}
