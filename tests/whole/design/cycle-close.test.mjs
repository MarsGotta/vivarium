// gdd:close-13 — Compare the close of part 2 with both of its 1440 × 900 artboards.
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { test } from 'node:test';
import { artboardRenderer } from '../support/artboard.mjs';
import { waitForText } from '../support/claude-review.mjs';
import { Differences, sizeViewport } from '../support/design-page.mjs';
import { publish, ready, withClose } from '../support/cycle-close.mjs';
import { eventually } from '../support/ui.mjs';

function measures(selector) {
  const title = [...document.querySelectorAll('h1')].find((item) => item.textContent === 'Cerrar el ciclo');
  const main = title?.closest('main');
  if (!main) return null;
  const screen = selector ? document.querySelector(selector) : main.parentElement;
  const section = [...main.querySelectorAll('section')].slice(0, 2);
  const card = [section[0].querySelector('.vv-prop:last-child'), section[1].querySelector('.vv-prop')];
  const footer = main.nextElementSibling;
  const titleBar = screen.querySelector('header');
  const statusBar = screen.querySelector('footer');
  const buttons = [...footer.querySelectorAll('ki-button')];
  const control = (name) => [...titleBar.querySelectorAll('ki-button, ki-icon-button')]
    .find((button) => (button.getAttribute('label') ?? button.textContent.trim()) === name);
  const status = (name) => [...statusBar.querySelectorAll('span')].find((item) => item.textContent.trim() === name);
  const measureItem = (element) => {
    const { x, y, width, height } = element.getBoundingClientRect();
    const style = getComputedStyle(element);
    return {
      box: { x, y, width, height },
      style: [style.backgroundColor, style.color, style.fontSize, style.lineHeight, style.fontWeight,
        style.fontFamily, style.paddingTop, style.paddingBottom, style.columnGap, style.borderTopWidth],
    };
  };
  const trail = selector ? titleBar.querySelector('.trail') : titleBar.children[4]; // lights, the lateral's button, «Atrás», «Adelante», then the trail
  const chrome = [
    titleBar.querySelector('.vv-controls-slot, .vv-lights'), trail, ...trail.children,
    ...['Revisar', 'Comprobar', 'Más acciones del ciclo'].map(control),
    ...['Guardado', '1 falta', 'Claude · listo'].map(status),
  ];
  const elements = [main, title.parentElement, title, title.nextElementSibling, ...section, ...card,
    card[0].querySelector('.vv-add'), card[1].querySelector('.vv-del'), card[1].querySelector('.vv-add'),
    footer, titleBar, statusBar];

  return {
    words: screen.innerText,
    footerButtons: buttons.map((button) => {
      const { x, y, width, height } = button.getBoundingClientRect();
      return { label: button.textContent.trim(), box: { x, y, width, height } };
    }),
    barIcons: [...chrome.map((item) => item?.querySelector('ki-icon')?.getAttribute('name') ?? null),
      (status('Claude · listo')?.querySelector('ki-status')?.getAttribute('tone') ?? null)],
    buttons: card.map((item) => [...item.querySelectorAll('ki-button')].map((button) => button.textContent.trim())),
    trail: [...trail.children].map((item) => item.textContent.trim()),
    elements: elements.map(measureItem),
    chrome: chrome.map((item) => item ? measureItem(item) : null),
    futureStatus: ['Salud: todo en orden', '⌥ Espacio'].map((name) => Boolean(status(name))),
  };
}

function pruneDrawing() {
  const title = [...document.querySelectorAll('h1')].find((item) => item.textContent === 'Cerrar el ciclo');
  const main = title.closest('main');
  const [roots, state, ...later] = main.querySelectorAll('section');
  // Close-13 corrected for the design audit: the group heading keeps its "Aceptar el grupo" button, and
  // "Dónde estamos" carries no count, as drawn.
  roots.querySelector('.vv-prop').remove();
  roots.querySelector('h2 span').textContent = '1';
  for (const section of later) section.remove();
  main.nextElementSibling.querySelector('.vv-meta').textContent = '0 de 2 aceptadas · lo que dejes pendiente sigue aquí la próxima vez';
}

const measure = `(${measures.toString()})`;
for (const [appearance, drawing] of [['light', 'Cierre'], ['dark', 'OscuroCierre']]) {
  test(`close-13 · the ${appearance} close matches the canvas`, async () => {
    const renderer = await artboardRenderer();
    let expected;
    try {
      const { page } = await renderer.render(drawing);
      await page.evaluate(pruneDrawing);
      const font = await readFile(new URL('../../../ui/dist/vivarium/browser/fonts/literata-latin-opsz-normal.woff2', import.meta.url));
      await page.evaluate(async (source) => {
        const face = new FontFace('Literata', `url(data:font/woff2;base64,${source})`, { weight: '200 900' });
        document.fonts.add(await face.load());
      }, font.toString('base64'));
      expected = await page.evaluate(`${measure}()`);
    } finally {
      await renderer.close();
    }
    await withClose({ appearance, branchBody: 'Una tristesa.\n', env: { VIVARIUM_DEBUG_SPELLING: 'una' } }, async ({ browser }) => {
      await sizeViewport(browser, 1440, 900);
      await publish(browser);
      await ready(browser);
      await waitForText(browser, '1 falta', 'statusBar');
      await eventually(() => browser.execute(() => document.fonts.check('500 32px Literata')), Boolean, { message: 'Literata reaching the close' });
      const shown = await browser.execute(`return ${measure}('vv-cycle-close');`);
      assert.ok(shown && expected);
      assert.match(shown.words, /Raíces\s+1/);
      assert.match(shown.words, /Aceptar el grupo/);
      assert.match(shown.words, /Dónde estamos\n/);
      assert.doesNotMatch(shown.words, /Dónde estamos\s+1/);
      assert.match(shown.words, /0 de 2 aceptadas/);
      assert.doesNotMatch(shown.words, /Plan del episodio|Bitácora de práctica|\bborrador\b|\bfirme\b/);
      assert.deepEqual(shown.buttons, expected.buttons);
      assert.deepEqual(shown.trail, expected.trail);
      assert.deepEqual(shown.barIcons, expected.barIcons);
      // Salud shows only when something asks to be put right (the December proposal), so neither the drawing nor the app has it
      // here. Corrected for dictate-6 ("the bottom bar's button ... match the artboards"): the dictation button and its shortcut
      // are shown, so the bar no longer reserves their room.
      assert.deepEqual(expected.futureStatus, [false, true]);
      assert.deepEqual(shown.futureStatus, [false, true]);
      assert.deepEqual(shown.footerButtons.map((button) => button.label), expected.footerButtons.map((button) => button.label));
      const differences = new Differences(drawing);
      shown.elements.forEach(({ box, style }, i) => {
        for (const edge of Object.keys(box)) differences.near(`element ${i} ${edge}`, box[edge], expected.elements[i].box[edge], 1);
        differences.equal(`element ${i} computed style`, style.join('|'), expected.elements[i].style.join('|'));
      });
      shown.footerButtons.forEach(({ label, box }, i) => {
        for (const edge of Object.keys(box)) differences.near(`${label} ${edge}`, box[edge], expected.footerButtons[i].box[edge], 1);
      });
      assert.ok(shown.chrome.every(Boolean));
      shown.chrome.forEach(({ box }, i) => {
        for (const edge of Object.keys(box)) differences.near(`shared bar item ${i} ${edge}`, box[edge], expected.chrome[i].box[edge], 1);
      });
      differences.assertNone();
    });
  });
}
