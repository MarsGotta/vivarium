// gdd:migration-9 — The alert for a file that cannot be read and the sheet for a file in the way match EstadosMigracion, light and dark.
//
// The artboard EstadosMigracion (or OscuroEstadosMigracion) is rendered in WebKit; the app shows the plan of the legacy space with a
// root of the tree in the way, in the same appearance and with a 1440×900 web view. What the drawing decides of the alert and of the
// sheet (colors, type, corners, shadow, padding, gaps and the buttons' variants and sizes) is read in both and compared.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { artboardRenderer } from '../support/artboard.mjs';
import { openTheFolder, press, withBringIn } from '../support/bring-in.mjs';
import { waitForText } from '../support/claude-review.mjs';
import { sizeViewport } from '../support/design-page.mjs';
import { spaceWithRootInTheWay } from '../support/migration-decisions.mjs';
import { eventually } from '../support/ui.mjs';

/** The alert and the sheet as the page draws them. Sent to the page as plain source: everything it needs is inside it. */
function measure(part) {
  const look = (el) => {
    const css = getComputedStyle(el);
    return {
      color: css.color, background: css.backgroundColor, fontSize: css.fontSize, fontWeight: css.fontWeight, lineHeight: css.lineHeight,
      radius: css.borderTopLeftRadius, shadow: css.boxShadow, padding: [css.paddingTop, css.paddingRight, css.paddingBottom, css.paddingLeft].join(' '),
      gap: css.rowGap,
    };
  };
  const buttons = (root) => [...root.querySelectorAll('ki-button')].map((button) => [button.textContent.trim(), button.getAttribute('variant'), button.getAttribute('size')]);
  const inApp = Boolean(document.querySelector('vv-bring-in'));
  if (part === 'alert') {
    const alert = [...document.querySelectorAll('ki-alert')].find((item) => item.getAttribute('heading') === 'Un archivo no se puede leer');
    const path = alert.querySelector('span');
    return { tone: alert.getAttribute('tone'), buttons: buttons(alert), path: look(path), actions: [...alert.querySelectorAll('[slot="actions"]')].length };
  }
  const sheet = inApp ? document.querySelector('.sheet') : document.querySelector('[role="dialog"][aria-label="Conflicto"]');
  const [title, body, actions] = sheet.children;
  return { sheet: { ...look(sheet), width: Math.min(Math.round(sheet.getBoundingClientRect().width), 460) }, title: look(title), body: look(body), buttons: buttons(actions), gap: getComputedStyle(actions).columnGap };
}

for (const [appearance, prefix] of [['light', ''], ['dark', 'Oscuro']]) {
  test(`migration-9 · the alert and the sheet of the plan match ${prefix}EstadosMigracion`, async () => {
    const renderer = await artboardRenderer();
    const space = spaceWithRootInTheWay();
    try {
      const drawing = await renderer.render(`${prefix}EstadosMigracion`, { width: 1440, height: 1360 });
      await withBringIn({ appearance, space }, async ({ browser }) => {
        await sizeViewport(browser, 1440, 900);
        await openTheFolder(browser);
        await press(browser, 'Ver el plan');
        await waitForText(browser, 'Qué se convierte en qué');
        await eventually(() => browser.execute(() => Boolean(document.querySelector('.sheet'))), Boolean, { message: 'the sheet' });
        for (const part of ['alert', 'sheet']) {
          assert.deepEqual(await browser.execute(measure, part), await drawing.page.evaluate(measure, part), `${part} (${appearance})`);
        }
      });
    } finally {
      await renderer.close();
    }
  });
}
