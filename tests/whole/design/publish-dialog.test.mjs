// gdd:publish-12 — The publish dialog looks as drawn over the editor, in light and dark.
//
// The drawing is design/canvas/Publicar.dc.html (light) and OscuroPublicar.dc.html (dark), rendered
// in WebKit at 1440×900. The app is opened on a prepared space whose part 2 has two open comments,
// with a 1440×900 web view and the appearance asked through the debug build's setting
// VIVARIUM_DEBUG_APPEARANCE, and the dialog is opened from the title bar. Close-24 adds the cycle
// close line. The drawing’s line about draft facts is removed for this comparison.
import { test } from 'node:test';
import { setTimeout as sleep } from 'node:timers/promises';
import { launchApp } from '../support/app.mjs';
import { artboardRenderer } from '../support/artboard.mjs';
import { sizeViewport } from '../support/design-page.mjs';
import { commentsOf, makePublishSpace, openDialogFromTitleBar, openPart2, publishEnv } from '../support/publish.mjs';
import { dialogDifferences, publishDesign, publishDesignOnDrawing } from '../support/publish-design.mjs';
import { removeSpace } from '../support/space.mjs';
import { eventually } from '../support/ui.mjs';

for (const [appearance, artboard] of [['Light', 'Publicar'], ['Dark', 'OscuroPublicar']]) {
  test(`publish-12 · the publish dialog matches ${artboard}.dc.html in the ${appearance.toLowerCase()} appearance, with this part's reading time and open comments`, async () => {
    const renderer = await artboardRenderer();
    let drawn;
    try {
      const { page } = await renderer.render(artboard);
      await page.evaluate(() => {
        const dialog = document.querySelector('[aria-labelledby="pub-title"]');
        [...dialog.querySelectorAll('span')].find((item) => item.textContent.startsWith('2 hechos que salen')).remove();
      });
      drawn = await publishDesignOnDrawing(page, 'dialog');
    } finally {
      await renderer.close();
    }

    const space = makePublishSpace({ comments: commentsOf(2) });
    const app = await launchApp(space, { appearance: appearance.toLowerCase(), env: publishEnv() });
    try {
      const { browser } = app;
      await sizeViewport(browser, 1440, 900);
      await openPart2(browser);
      await openDialogFromTitleBar(browser);
      await eventually(() => browser.execute('return document.fonts.status'), (status) => status === 'loaded', {
        timeout: 10_000,
        message: 'the fonts finishing loading',
      });
      await sleep(300); // the dialog's own components are on screen by now
      const shown = await publishDesign(browser, 'dialog');
      dialogDifferences(shown, drawn, appearance === 'Dark', `the publish dialog in the ${appearance.toLowerCase()} appearance does not match ${artboard}.dc.html`).assertNone();
    } finally {
      await app.close();
      removeSpace(space);
    }
  });
}
