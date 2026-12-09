// gdd:writing-15 — The workspace matches the design canvas exactly: writing without AI looks as drawn,
// in light and dark.
//
// A machine does not judge this scenario yet (the brief's Gates: a pixel comparison waits for the
// backlog item visual-gate). The reviewer and the person judge it from the screenshots this capture
// writes: for each appearance, the app with part 2 open at 1440×900, the artboard rendered at the same
// size (design/canvas/SinIA.dc.html, OscuroSinIA.dc.html), and both side by side. The folder is
// GDD_EVIDENCE_DIR, or a new temporary folder named in the test's output. The test itself only fails
// when part 2 is not what the app shows, or a screenshot cannot be taken.
import assert from 'node:assert/strict';
import { mkdirSync, mkdtempSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { test } from 'node:test';
import { artboardRenderer } from '../support/artboard.mjs';
import { openPart2 } from '../support/design-page.mjs';
import { page } from '../support/ui.mjs';

const FIRST_SENTENCE = 'El muelle olía a sal y a gasóleo frío de la noche.';
const OUT = process.env.GDD_EVIDENCE_DIR ? path.resolve(process.env.GDD_EVIDENCE_DIR) : mkdtempSync(path.join(tmpdir(), 'vivarium-writing-15-'));

for (const [appearance, artboard] of [['Light', 'SinIA'], ['Dark', 'OscuroSinIA']]) {
  test(`writing-15 · capture part 2 in the ${appearance.toLowerCase()} appearance beside ${artboard} for the reviewer and the person`, async (t) => {
    mkdirSync(OUT, { recursive: true });
    const name = appearance.toLowerCase();
    const renderer = await artboardRenderer();
    try {
      const { page: drawing } = await renderer.render(artboard);
      const drawn = await drawing.screenshot({ type: 'png' });
      writeFileSync(path.join(OUT, `writing-15-${name}-artboard.png`), drawn);

      const opened = await openPart2(appearance);
      let shot;
      try {
        const editor = await page(opened.browser, 'editor');
        assert.equal(editor.title, 'Parte (II)', 'the editor does not show part 2 under its title');
        assert.ok(editor.text?.startsWith(FIRST_SENTENCE), `the editor does not show part 2's prose; it shows: ${editor.text}`);
        shot = Buffer.from(await opened.browser.takeScreenshot(), 'base64');
      } finally {
        await opened.close();
      }
      assert.ok(shot.length > 0, 'the app gave no screenshot');
      writeFileSync(path.join(OUT, `writing-15-${name}-app.png`), shot);

      const { page: pair } = await renderer.render('SinIA', { width: 2900, height: 940 });
      await pair.setContent(
        `<body style="margin:0;display:flex;gap:20px;background:#888;align-items:flex-start">` +
          `<figure style="margin:0"><figcaption style="font:13px sans-serif;height:20px">Vivarium (${name})</figcaption><img style="width:1440px" src="data:image/png;base64,${shot.toString('base64')}"></figure>` +
          `<figure style="margin:0"><figcaption style="font:13px sans-serif;height:20px">${artboard}.dc.html</figcaption><img style="width:1440px" src="data:image/png;base64,${drawn.toString('base64')}"></figure>` +
          `</body>`,
      );
      writeFileSync(path.join(OUT, `writing-15-${name}-side-by-side.png`), await pair.screenshot({ type: 'png', fullPage: true }));
      t.diagnostic(`screenshots for the reviewer and the person: ${OUT}`);
    } finally {
      await renderer.close();
    }
  });
}
