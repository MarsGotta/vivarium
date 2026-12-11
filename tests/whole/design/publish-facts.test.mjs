// gdd:publish-facts-1 — the dialog with the line about facts that go from draft to firm matches
// design/canvas/Publicar.dc.html (light) and OscuroPublicar.dc.html (dark), at 1440×900. The drawing's sentence names
// facts of an invented chapter; the check puts the sentence the app shows for its own roots there, so what is compared
// is where the line sits, its type and what it pushes down, as in publish-12.
import { test } from 'node:test';
import { setTimeout as sleep } from 'node:timers/promises';
import { launchApp } from '../support/app.mjs';
import { artboardRenderer } from '../support/artboard.mjs';
import { sizeViewport } from '../support/design-page.mjs';
import { commentsOf, openDialogFromTitleBar, openPart2, publishEnv } from '../support/publish.mjs';
import { makeFactsSpace } from '../support/publish-facts.mjs';
import { dialogDifferences, publishDesign, publishDesignOnDrawing } from '../support/publish-design.mjs';
import { removeSpace } from '../support/space.mjs';
import { eventually } from '../support/ui.mjs';

const SENTENCE = '2 hechos que salen de esta parte pasan de borrador a firmes: Nora Vance sabe de Las cartas; Las cartas.';

for (const [appearance, artboard] of [['Light', 'Publicar'], ['Dark', 'OscuroPublicar']]) {
  test(`publish-facts-1 · the facts line of the publish dialog matches ${artboard}.dc.html in the ${appearance.toLowerCase()} appearance`, async () => {
    const renderer = await artboardRenderer();
    let drawn;
    try {
      const { page } = await renderer.render(artboard);
      await page.evaluate((sentence) => {
        const dialog = document.querySelector('[aria-labelledby="pub-title"]');
        const line = [...dialog.querySelectorAll('span')].find((item) => item.textContent.startsWith('2 hechos que salen'));
        const text = [...line.childNodes].filter((node) => node.nodeType === 3).at(-1);
        text.data = sentence;
      }, SENTENCE);
      drawn = await publishDesignOnDrawing(page, 'dialog');
    } finally {
      await renderer.close();
    }
    const space = makeFactsSpace({ comments: commentsOf(2) });
    const app = await launchApp(space, { appearance: appearance.toLowerCase(), env: publishEnv() });
    try {
      const { browser } = app;
      await sizeViewport(browser, 1440, 900);
      await openPart2(browser);
      await openDialogFromTitleBar(browser);
      await eventually(() => browser.execute('return document.fonts.status'), (status) => status === 'loaded', { timeout: 10_000, message: 'fonts' });
      await sleep(300);
      const shown = await publishDesign(browser, 'dialog');
      dialogDifferences(shown, drawn, appearance === 'Dark', `the publish dialog with facts in the ${appearance.toLowerCase()} appearance does not match ${artboard}.dc.html`, { facts: true }).assertNone();
    } finally {
      await app.close();
      removeSpace(space);
    }
  });
}
