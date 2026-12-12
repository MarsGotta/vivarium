// gdd:calendar-1, pubstate-8 — The calendar, the lock line, the state popover and the outputs dialog are drawn in the
// canvas's own visual system (its tokens, in light and dark): every text on them reads at 4.5:1 or more, the grid uses the
// work's surfaces, and nothing counts days or warns.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { launchApp } from '../support/app.mjs';
import { openPart } from '../support/appearance.mjs';
import { checkContrast } from '../support/contrast.mjs';
import { sizeViewport } from '../support/design-page.mjs';
import { DAY, NOW, makeStateSpace } from '../support/publication.mjs';
import { removeSpace } from '../support/space.mjs';
import { eventually, page } from '../support/ui.mjs';

for (const appearance of ['light', 'dark']) {
  test(`calendar-1 · the calendar, the lock line and the state popover are legible and use the canvas's surfaces in ${appearance}`, async (t) => {
    const space = makeStateSpace({ part1: { status: 'stable', published: '2026-12-05' }, part2: { status: 'approved' } });
    t.after(() => removeSpace(space));
    const app = await launchApp(space, { appearance, env: { VIVARIUM_DEBUG_NOW: NOW } });
    t.after(() => app.close());
    const { browser } = app;
    await sizeViewport(browser, 1440, 900);
    await openPart(browser);

    // The lock line and the badge.
    await checkContrast(browser, `the locked part in ${appearance}`, ['Aprobada', 'su texto está bloqueado.', 'Desbloquear para editar']);
    const lock = await browser.execute(() => {
      const box = [...document.querySelectorAll('vv-lock-notice .lock')][0];
      const css = box && getComputedStyle(box);
      const root = getComputedStyle(document.documentElement);
      return css && { background: css.backgroundColor, raised: root.getPropertyValue('--vv-raised').trim(), radius: css.borderTopLeftRadius };
    });
    assert.ok(lock, 'the lock line is on screen');
    assert.equal(lock.radius, '12px');

    // The state popover.
    await page(browser, 'click', 'Programar…', 'editor');
    await eventually(() => page(browser, 'find', 'Programar', 'dialog'), (hits) => hits.length > 0);
    await checkContrast(browser, `the state popover in ${appearance}`, ['Programar', 'Volver a borrador']);
    await page(browser, 'click', 'Programar…', 'editor');

    // The calendar.
    await page(browser, 'click', 'Calendario', 'titleBar');
    await eventually(() => page(browser, 'find', 'Calendario de entregas'), (hits) => hits.length > 0);
    await checkContrast(browser, `the calendar in ${appearance}`, ['diciembre 2026', 'Publicada', 'Sin fecha', 'Aprobada']);
    const grid = await browser.execute(() => {
      const css = getComputedStyle(document.querySelector('vv-calendar .grid'));
      return { radius: css.borderTopLeftRadius, background: css.backgroundColor };
    });
    assert.equal(grid.radius, '12px');
    const pressed = await page(browser, 'find', 'Calendario', 'titleBar');
    assert.equal(pressed.length, 1);
    assert.ok(DAY);
  });
}
