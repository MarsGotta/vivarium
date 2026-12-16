// gdd:map-edit-7 — the panel of a line, the panel that asks for the words of a new line, and the way scenes are corrected look
// as MapaLinea, EstadosMapaLineas and Presencia (and their Oscuro twins) draw them.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { artboardRenderer } from '../support/artboard.mjs';
import { Differences, sizeViewport } from '../support/design-page.mjs';
import { inMaps, openMap } from '../support/maps.mjs';
import { eventually } from '../support/ui.mjs';

/** What a floating panel of the map is made of: its box, its first line and its title, read the same on the drawing and on the app. */
function measure(selector) {
  const panel = document.querySelector(selector);
  if (!panel) return null;
  const css = (element) => {
    const style = getComputedStyle(element);
    return [style.fontSize, style.fontFamily.split(',')[0], style.fontWeight, style.lineHeight, style.color].join('|');
  };
  const style = getComputedStyle(panel);
  const eyebrow = panel.querySelector('.vv-eyebrow');
  const head = eyebrow.parentElement;
  const title = head === panel ? null : head.nextElementSibling;
  return {
    width: Math.round(panel.getBoundingClientRect().width),
    padding: style.padding,
    gap: style.gap,
    radius: style.borderRadius,
    background: style.backgroundColor,
    shadow: style.boxShadow,
    eyebrow: css(eyebrow),
    title: title && title.localName === 'span' ? css(title) : null,
    buttons: [...panel.querySelectorAll('ki-button')].filter((button) => !button.closest('ki-details')).map((button) => `${button.getAttribute('variant')}/${button.getAttribute('size')}`).join(','),
  };
}

function compare(app, drawing, description) {
  const differences = new Differences(description);
  for (const [name, expected] of Object.entries(drawing)) {
    if (typeof expected === 'number') differences.near(name, app[name], expected, 1);
    else differences.equal(name, app[name], expected);
  }
  differences.assertNone();
}

for (const [appearance, prefix] of [['light', ''], ['dark', 'Oscuro']]) {
  test(`map-edit-7 · the panel of a line and the panel of its words match the drawings in ${appearance}`, async () => {
    const renderer = await artboardRenderer();
    try {
      const line = (await renderer.render(`${prefix}MapaLinea`)).page;
      const states = (await renderer.render(`${prefix}EstadosMapaLineas`, { height: 1700 })).page;
      const drawnLine = await line.evaluate(measure, 'aside[aria-label="Línea seleccionada"]');
      const drawnWords = await states.evaluate(measure, '[role="dialog"][aria-label^="Vincular Casa de Nora"]');
      assert.ok(drawnLine && drawnWords, 'the drawings hold both panels');
      await inMaps(async (browser) => {
        await sizeViewport(browser, 1440, 900);
        await openMap(browser);
        await browser.execute(() => {
          const hit = [...document.querySelectorAll('vv-map svg [data-from]')].find((edge) => edge.getAttribute('class').startsWith('relationship'));
          document.querySelector(`vv-map [data-hit="${hit.id}"]`).dispatchEvent(new MouseEvent('click', { bubbles: true }));
        });
        // PropMapa «Detalle de la línea»: «Abrir la relación» and «Cambiar un extremo», and at its foot the two quiet buttons that archive and delete the relation (no «⋯» in the header, T30).
        await eventually(() => browser.execute(() => [...document.querySelectorAll('vv-map-edge aside ki-button')].filter((button) => !button.closest('ki-details')).length), (count) => count === 4, { message: 'the panel of the line, with what it comes from' });
        compare(await browser.execute(measure, 'vv-map-edge aside'), drawnLine, 'The panel of a line');
        await browser.execute(() => document.querySelector('vv-map-edge ki-icon-button.close').click());
        await browser.execute(() => {
          const node = (name) => [...document.querySelectorAll('vv-map .vv-node button')].find((button) => button.textContent.trim() === name);
          const centre = (name) => {
            const box = node(name).getBoundingClientRect();
            return { clientX: box.left + box.width / 2, clientY: box.top + box.height / 2 };
          };
          const init = (name) => ({ bubbles: true, cancelable: true, pointerId: 9, isPrimary: true, button: 0, buttons: 1, pointerType: 'mouse', ...centre(name) });
          node('Casa de Nora').dispatchEvent(new PointerEvent('pointerdown', init('Casa de Nora')));
          document.dispatchEvent(new PointerEvent('pointermove', init('Iris')));
          document.dispatchEvent(new PointerEvent('pointerup', init('Iris')));
        });
        await eventually(() => browser.execute(() => Boolean(document.querySelector('vv-map-link .link'))), Boolean, { message: 'the panel of the words' });
        compare(await browser.execute(measure, 'vv-map-link .link'), drawnWords, 'The panel of the words of a new line');
      }, { appearance });
    } finally {
      await renderer.close();
    }
  });
}
