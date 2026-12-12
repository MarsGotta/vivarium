// gdd:canon-8 — No artboard draws Canon, so it is held to the system the canvas draws for the map: the same paper and the
// same top line, read from the Mapa and OscuroMapa artboards, in light and dark, the prose face for what a document says and
// the interface's for the labels, and every text in it keeps the 4.5:1 contrast.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { artboardRenderer } from '../support/artboard.mjs';
import { inCanon, lines, openCanon } from '../support/canon.mjs';
import { checkContrast } from '../support/contrast.mjs';
import { Differences, sizeViewport } from '../support/design-page.mjs';
import { eventually } from '../support/ui.mjs';

function measureSystem() {
  const main = document.querySelector('vv-canon main') ?? document.querySelector('main');
  const style = getComputedStyle(main);
  return { paper: style.backgroundColor, topLine: `${style.borderTopWidth} ${style.borderTopStyle} ${style.borderTopColor}` };
}

function measureType() {
  const own = (element) => getComputedStyle(element);
  const said = own(document.querySelector('vv-canon-reader .said'));
  const who = own(document.querySelector('vv-canon-reader .who'));
  const heading = own(document.querySelector('vv-canon-reader h2'));
  return {
    saidFont: said.fontFamily.split(',')[0], saidSize: said.fontSize,
    whoFont: who.fontFamily.split(',')[0], whoWeight: who.fontWeight, whoTransform: who.textTransform,
    headingFont: heading.fontFamily.split(',')[0], headingSize: heading.fontSize,
  };
}

for (const [appearance, prefix] of [['light', ''], ['dark', 'Oscuro']]) {
  test(`canon-8 · Canon uses the canvas's paper and type in ${appearance}, and every text is readable`, async () => {
    const renderer = await artboardRenderer();
    try {
      const drawn = await (await renderer.render(`${prefix}Mapa`)).page.evaluate(measureSystem);
      await inCanon(async (browser) => {
        await sizeViewport(browser, 1440, 900);
        await openCanon(browser);
        await eventually(() => lines(browser), (shown) => shown.length === 5, { message: 'the document' });
        const scheme = await browser.execute(() => matchMedia('(prefers-color-scheme: dark)').matches);
        assert.equal(scheme, appearance === 'dark', 'the web view is in the asked appearance');
        const app = await browser.execute(measureSystem);
        const differences = new Differences(`Canon in ${appearance}`);
        for (const [name, expected] of Object.entries(drawn)) differences.equal(name, app[name], expected);
        differences.assertNone();
        const type = await browser.execute(measureType);
        assert.equal(type.saidFont, type.headingFont, 'a document says its words in the prose face');
        assert.equal(type.saidSize, '16px');
        assert.equal(type.whoTransform, 'uppercase');
        assert.notEqual(type.whoFont, type.saidFont, 'the labels are in the interface face');
        await checkContrast(browser, 'Canon', ['La noche de las luces', 'Documentos', 'Te dejé la llave en el muelle.', 'Episodio 1', 'Importar transcripción']);
      }, { appearance });
    } finally {
      await renderer.close();
    }
  });
}
