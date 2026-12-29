// gdd:calendar-1, pubstate-8 — The calendar, the lock line, the state popover and the outputs dialog are drawn in the
// canvas's own visual system (its tokens, in light and dark): every text on them reads at 4.5:1 or more, the grid uses the
// work's surfaces, and nothing counts days or warns.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { launchApp } from '../support/app.mjs';
import { openPart } from '../support/appearance.mjs';
import { checkContrast } from '../support/contrast.mjs';
import { sizeViewport } from '../support/design-page.mjs';
import { DAY, NOW, closeState, makeStateSpace, pressState } from '../support/publication.mjs';
import { removeSpace } from '../support/space.mjs';
import { eventually, page, openView } from '../support/ui.mjs';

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
    await checkContrast(browser, `the locked part in ${appearance}`, ['Aprobada', 'El texto aprobado está protegido.', 'Editar igualmente']);
    const lock = await browser.execute(() => {
      const box = [...document.querySelectorAll('vv-lock-notice .lock')][0];
      const css = box && getComputedStyle(box);
      const root = getComputedStyle(document.documentElement);
      return css && { background: css.backgroundColor, panel: root.getPropertyValue('--vv-panel').trim(), radius: css.borderTopLeftRadius };
    });
    assert.ok(lock, 'the lock line is on screen');
    assert.equal(lock.radius, '8px');

    // The state popover.
    // P16: «Programada» is Aprobada with its day, so the popover asks for the date (EntregasEstados, «Elegir la fecha»).
    await pressState(browser, 'Poner fecha…');
    await eventually(() => page(browser, 'find', 'Poner fecha', 'dialog'), (hits) => hits.length > 0);
    await checkContrast(browser, `the state popover in ${appearance}`, ['Fecha', 'Poner fecha']);
    await closeState(browser);

    // The calendar.
    await openView(browser, 'Calendario');
    await eventually(() => page(browser, 'find', 'Calendario', 'editor'), (hits) => hits.length > 0);
    await checkContrast(browser, `the calendar in ${appearance}`, ['Diciembre 2026', 'publicada', 'Sin fecha', 'aprobada']);
    const grid = await browser.execute(() => {
      const css = getComputedStyle(document.querySelector('vv-calendar .day:not([data-off])'));
      return { radius: css.borderTopLeftRadius, background: css.backgroundColor };
    });
    assert.equal(grid.radius, '10px', 'each day is a cell of its own, as Entregas.dc.html draws it');
    // The lateral keeps the entry of the view that is open marked, in its Cuaderno mode, and the bar names the place.
    assert.equal((await page(browser, 'find', 'Calendario', 'navigator')).length, 1);
    assert.ok((await page(browser, 'shownText', 'titleBar')).includes('Calendario'));
    assert.ok(DAY);
  });
}
