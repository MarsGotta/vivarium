// gdd:part-cover-1 part-cover-3 part-cover-4 — The header image of a part (its figure, its actions, the box of a drop, the card of its
// description and the line of the publish step) has the values of the boards of 25 December 2026 (Cabecera, EstadosCabecera and Publicar),
// which E107 to E111 approve. design/canvas still holds the drawing from before, so the values are written here, the colors as the app's
// own tokens, which hold in the light and in the dark appearance.
import assert from 'node:assert/strict';
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { launchApp } from '../support/app.mjs';
import { sizeViewport } from '../support/design-page.mjs';
import { pngBase64 } from '../support/media.mjs';
import { PART_2 } from '../support/paths.mjs';
import { makePublishSpace, openDialogFromTitleBar, openPart2 } from '../support/publish.mjs';
import { removeSpace } from '../support/space.mjs';
import { eventually } from '../support/ui.mjs';

/** The computed `props` of the first element `selector` names, and of the same properties with the token's value in place of `var(--…)`. */
const styleOf = (browser, selector, wanted) =>
  browser.execute(
    (selector, wanted) => {
      const el = document.querySelector(selector);
      if (!el) return null;
      const probe = document.createElement('div');
      el.parentElement.append(probe);
      const got = {};
      const expected = {};
      for (const [name, value] of Object.entries(wanted)) {
        probe.style[name] = value;
        expected[name] = String(value).includes('var(') ? getComputedStyle(probe)[name] : value;
        got[name] = getComputedStyle(el)[name];
      }
      probe.remove();
      return { got, expected };
    },
    selector,
    wanted,
  );

async function drawn(browser, selector, wanted) {
  const found = await eventually(() => styleOf(browser, selector, wanted), Boolean, { message: selector });
  assert.deepEqual(found.got, found.expected, selector);
}

const press = (browser, words) =>
  browser.execute((words) => [...document.querySelectorAll('vv-part-cover ki-button')].find((button) => button.textContent.trim() === words).click(), words);

for (const appearance of ['light', 'dark']) {
  test(`part-cover-1 part-cover-3 part-cover-4 · in the ${appearance} appearance the header image of a part is drawn as the boards of EstadosCabecera`, async () => {
    const space = makePublishSpace();
    const folder = path.join(space, path.dirname(PART_2), 'part-2.assets');
    mkdirSync(folder, { recursive: true });
    writeFileSync(path.join(folder, 'faro.png'), Buffer.from(pngBase64(), 'base64'));
    const file = path.join(space, PART_2);
    writeFileSync(file, readFileSync(file, 'utf8').replace('\n---\n', '\nx-vivarium-cover: "part-2.assets/faro.png"\n---\n'));
    let app;
    try {
      app = await launchApp(space, { appearance, env: { VIVARIUM_DEBUG_NOW: '2026-12-18T12:00:00Z' } });
      const { browser } = app;
      await sizeViewport(browser, 1440, 900);
      await openPart2(browser);
      await eventually(() => browser.execute(`return Boolean(document.querySelector('.vv-part-cover img')?.naturalWidth)`), Boolean, { message: 'the header image' });
      await drawn(browser, '.vv-part-cover', { marginBottom: '24px' });
      await drawn(browser, '.vv-part-cover img', { maxHeight: '320px', maxWidth: '100%', borderTopLeftRadius: '12px' });
      await drawn(browser, '.vv-part-cover .acts', { position: 'absolute', top: '10px', right: '10px', columnGap: '2px', paddingTop: '4px', borderTopLeftRadius: '10px', backgroundColor: 'var(--vv-raised)' });
      await press(browser, 'Describir');
      await drawn(browser, '.vv-cover-describe', { position: 'absolute', top: '54px', right: '10px', width: '320px', paddingTop: '14px', fontSize: '13px', lineHeight: '20px' });
      await drawn(browser, '.vv-cover-describe textarea', { borderTopColor: 'var(--vv-moss)', borderTopLeftRadius: '8px', paddingTop: '8px', paddingLeft: '10px', backgroundColor: 'var(--vv-paper)' });
      await press(browser, 'Listo');
      await press(browser, 'Cambiar');
      await drawn(browser, '.vv-cover-box', { minHeight: '150px', borderTopStyle: 'dashed', borderTopColor: 'var(--vv-line-2)', borderTopLeftRadius: '12px', backgroundColor: 'var(--vv-panel)', color: 'var(--vv-ink-2)', fontSize: '13px' });
      await browser.execute(`const zone = document.querySelector('.part'); const transfer = new DataTransfer(); transfer.items.add(new File([new Uint8Array([1])], 'a.png', { type: 'image/png' })); zone.dispatchEvent(new DragEvent('dragover', { bubbles: true, cancelable: true, dataTransfer: transfer }));`);
      await drawn(browser, '.vv-cover-box.over', { borderTopColor: 'var(--vv-moss)', backgroundColor: 'var(--vv-moss-tint)', color: 'var(--vv-moss-ink)', fontWeight: '600' });
      await browser.execute(`document.querySelector('.part').dispatchEvent(new DragEvent('dragleave', { bubbles: true }))`);
      await openDialogFromTitleBar(browser);
      await drawn(browser, '.cover-line', { display: 'flex', columnGap: '12px', fontSize: '13px', lineHeight: '20px' });
      await drawn(browser, '.cover-line img', { width: '84px', height: '40px', borderTopLeftRadius: '6px', objectFit: 'cover' });
    } finally {
      await app?.close();
      removeSpace(space);
    }
  });
}
