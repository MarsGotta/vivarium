// gdd:E163 — «Material» (boards Material, MaterialAnadir and EstadosVistas): the box, the view with a line chosen and the
// question before removing keep every text readable, in light and in dark.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { handFiles, press } from '../support/canon.mjs';
import { checkContrast } from '../support/contrast.mjs';
import { sizeViewport } from '../support/design-page.mjs';
import { chooseLine, inMaterial, INTERVIEW, openMaterial, shown } from '../support/material.mjs';
import { eventually } from '../support/ui.mjs';

for (const appearance of ['light', 'dark']) {
  test(`E163 · every text of Material is readable in ${appearance}`, () => inMaterial(async (browser) => {
    await sizeViewport(browser, 1440, 900);
    assert.equal(await browser.execute(() => matchMedia('(prefers-color-scheme: dark)').matches), appearance === 'dark');
    await openMaterial(browser);
    await press(browser, 'Añadir material');
    await handFiles(browser, [['Iris en el muelle.txt', Buffer.from(INTERVIEW), 'text/plain']]);
    await eventually(() => browser.execute(() => document.querySelector('vv-material-add')?.textContent ?? ''), (now) => now.includes('hablan 2 personas'), { message: 'what it would be' });
    await checkContrast(browser, 'MaterialAnadir', ['Lo que consultas para escribir. No se publica ni cambia tu texto.']);
    await press(browser, 'Añadir', 'vv-material-add');
    await eventually(() => shown(browser), (now) => now.title === 'Iris en el muelle', { message: 'the interview' });
    await chooseLine(browser, 'llave');
    // Canon.dc.html:56 and :64: the field ends where the lines under it end, with who speaks to choose in it too.
    const ends = await browser.execute(() => ['vv-canon-finder ki-input', 'vv-canon-reader .row'].map((one) => Math.round(document.querySelector(one).getBoundingClientRect().right)));
    assert.equal(ends[0], ends[1], 'the field ends where the lines end');
    await checkContrast(browser, 'Material', ['Iris en el muelle', 'Entrevistas', 'Dejé la llave bajo la red.', 'Quién habla']);
  }, { appearance }));
}
