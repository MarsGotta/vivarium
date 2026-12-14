// gdd:second-3, second-8 — The second reading is drawn in the visual system of the review panel and of the state
// popover, in light and dark: calm, no warning color, every text at 4.5:1 or more, and the setting is a switch of
// «Modelos y salud» like «Pulir mi voz».
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { launchApp } from '../support/app.mjs';
import { openPart } from '../support/appearance.mjs';
import { fakeClaude, waitForText } from '../support/claude-review.mjs';
import { checkContrast } from '../support/contrast.mjs';
import { LEAVES, makeReviewSpace } from '../support/review-comments.mjs';
import { closeState, pressState } from '../support/publication.mjs';
import { openSection } from '../support/settings.mjs';
import { removeSpace } from '../support/space.mjs';
import { eventually, page, waitForLibrary } from '../support/ui.mjs';

const READ = 'Segunda lectura hecha con Claude: 1 comentario.';

for (const appearance of ['light', 'dark']) {
  test(`second-3 · the second reading in the state popover and in the review panel is calm and legible in ${appearance}`, async (t) => {
    const space = makeReviewSpace();
    const claude = fakeClaude({ review: 'second' });
    t.after(() => { claude.close(); removeSpace(space); });
    const app = await launchApp(space, { appearance, env: claude.env });
    t.after(() => app.close());
    const { browser } = app;
    await waitForLibrary(browser);
    await openPart(browser);
    await pressState(browser, 'Aprobar…');
    await waitForText(browser, READ, 'dialog');
    await checkContrast(browser, `the state popover in ${appearance}`, [READ, 'Aprobar']);
    const drawn = await browser.execute(() => {
      const popover = document.querySelector('vv-publication-state [role="dialog"]');
      const block = popover.querySelector('.reading');
      const css = getComputedStyle(block);
      const root = getComputedStyle(document.documentElement);
      return {
        width: popover.getBoundingClientRect().width,
        radius: css.borderTopLeftRadius,
        radiusToken: root.getPropertyValue('--vv-r-sm').trim(),
        alerts: popover.querySelectorAll('ki-alert, ki-status, [tone="warning"], [tone="error"]').length,
        buttons: [...popover.querySelectorAll('ki-button')].map((button) => button.getAttribute('variant')),
      };
    });
    assert.equal(drawn.width, 318, 'the popover keeps the width the state board draws');
    assert.equal(drawn.radius, drawn.radiusToken, 'the block takes the small radius of the system');
    assert.equal(drawn.alerts, 0, 'no alert, no warning: the reading is told, not announced');
    // S33 of the second design review: one ink action per screen, the bar's «Marcar como publicada»; the popover's is not ink.
    assert.deepEqual(drawn.buttons, ['secondary']);
    await closeState(browser);

    // The review panel carries the same fact as one line of its summary.
    await page(browser, 'click', 'Comentarios', 'panel');
    await waitForText(browser, 'Segunda lectura · Claude · 1 comentario', 'panel');
    await checkContrast(browser, `the review panel in ${appearance}`, ['Segunda lectura · Claude · 1 comentario']);
    const line = await browser.execute(() => {
      const meta = [...document.querySelectorAll('vv-comment-panel .vv-meta')].find((item) => item.textContent.includes('Segunda lectura'));
      const sibling = document.querySelector('vv-comment-panel .review-summary .vv-meta:not(.second-reading)');
      const css = getComputedStyle(meta);
      const ref = getComputedStyle(sibling ?? meta);
      return { size: css.fontSize, refSize: ref.fontSize, color: css.color, refColor: ref.color };
    });
    assert.equal(line.size, line.refSize, 'the line is set like the review description');
    assert.equal(line.color, line.refColor);
    assert.ok(LEAVES);
  });

  test(`second-8 · the setting is a switch, and «Pulir mi voz» is not in Modelos, in ${appearance}`, async (t) => {
    const space = makeReviewSpace();
    const claude = fakeClaude({});
    t.after(() => { claude.close(); removeSpace(space); });
    const app = await launchApp(space, { appearance, env: claude.env });
    t.after(() => app.close());
    const { browser } = app;
    await waitForLibrary(browser);
    await openSection(browser, 'Modelos y salud', 'Segunda lectura antes de aprobar');
    // The one list of the tasks (P15) puts the health below the window: a row of it fades in once it is looked at, so the
    // panel is measured once its rows have been in view.
    await browser.execute(() => document.querySelector('vv-health-settings').scrollIntoView({ block: 'start' }));
    await eventually(() => page(browser, 'shownText', null), (shown) => /Modelo (sin descargar|descargado)\./.test(shown), { message: 'the health rows' });
    await checkContrast(browser, `the models panel in ${appearance}`, ['Segunda lectura antes de aprobar']);
    const shape = await browser.execute(() => {
      const switches = [...document.querySelectorAll('vv-models-settings ki-switch')];
      const reading = switches.find((item) => item.textContent.includes('Segunda lectura antes de aprobar'));
      return {
        count: switches.length,
        help: reading.getAttribute('help-text') ?? reading.helpText,
        display: getComputedStyle(reading).display,
        padding: getComputedStyle(reading).paddingTop,
        sameClass: reading.className,
      };
    });
    assert.match(shape.help, /otro modelo la lee de nuevo/);
    assert.equal(shape.display, 'block');
    assert.match(shape.sameClass, /polish/, 'it is set like the switches of the panels');
    assert.equal(shape.count, 1, '«Pulir mi voz» lives only in Ajustes › Voz (PropEstados cell 8)');
  });
}
