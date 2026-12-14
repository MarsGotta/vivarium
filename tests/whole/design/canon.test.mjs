// gdd:canon-8 — Canon is held to what the Canon artboard draws (Raíces › Canon, PropCanon): the same paper, in light and dark, the
// interface face at 14 px for a transcript's lines and the prose face for the episode's heading, no capitals on who speaks, and every
// text in it keeps the 4.5:1 contrast. Decided on 13 December: the December proposal wins over the earlier boards.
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
  return { paper: style.backgroundColor };
}

function measureType() {
  const own = (element) => getComputedStyle(element);
  const said = own(document.querySelector('vv-canon-reader .said'));
  const who = own(document.querySelector('vv-canon-reader .who'));
  const heading = own(document.querySelector('vv-canon h1'));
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
      const drawn = await (await renderer.render(`${prefix}Canon`)).page.evaluate(measureSystem);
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
        assert.notEqual(type.saidFont, type.headingFont, 'a transcript is read in the interface face, the heading in the prose face');
        assert.equal(type.saidFont, type.whoFont, 'what is said and who says it share the interface face');
        assert.equal(type.saidSize, '14px');
        assert.equal(type.whoTransform, 'none', 'who speaks is no longer in capitals');
        await checkContrast(browser, 'Canon', ['La noche de las luces', 'Documentos', 'Te dejé la llave en el muelle.', 'Episodio 1', 'Importar transcripción']);
      }, { appearance });
    } finally {
      await renderer.close();
    }
  });
}
