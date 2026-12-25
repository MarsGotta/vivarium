// gdd:writing-19 — The workspace matches the design canvas exactly: the regions and the text measure
// as drawn in light appearance.
// gdd:writing-20 — The workspace matches the design canvas exactly: the regions and the text measure
// as drawn in dark appearance.
//
// Each test first measures the artboard (design/canvas/Main.dc.html, or OscuroMain.dc.html: the writing screen, whose column starts
// 36 below the top and whose title is 32 points; SinIA of 24 December draws 56 and 30, and the full writing screen wins) rendered
// in WebKit at 1440×900, and checks that the drawing agrees with the scenario's numbers, so that a
// contradiction between the scenario and the drawing is reported as such. Then it opens part 2 in the
// app with a 1440×900 web view, in the light or dark appearance asked through the debug build's
// setting VIVARIUM_DEBUG_APPEARANCE, and measures the same things.
// Widths come from the drawing (within 1 point); the other numbers are the scenario's own.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { artboardRenderer } from '../support/artboard.mjs';
import { checkColors, checkSizesAndType, drawnMeasures, openPart2 } from '../support/design-page.mjs';

// writing-19: the sizes and fonts, the same in both appearances (writing-20: "every size and font is
// as in the light appearance").
const SIZES = {
  viewport: { width: 1440, height: 900 },
  titleBar: 52,
  row: 820,
  statusBar: 28,
  widthTolerance: 1,
  column: { width: 640, top: 36 },
  title: { text: 'Parte (II)', family: 'Literata', size: 32, lineHeight: 40, weight: 500 },
  prose: { family: 'Literata', size: 18, lineHeight: 1.7 },
  statusText: { size: 12 },
};
const LIGHT = { editor: '#FDFDFB', navigator: '#F3F2EE', panel: '#F3F2EE', prose: '#1E201C', statusText: '#646860' };
const DARK = { editor: '#161714', navigator: '#1B1C19', panel: '#1B1C19', prose: '#E6E5DD', statusText: '#9A9C91' };

async function drawing(name) {
  const renderer = await artboardRenderer();
  try {
    return (await drawnMeasures(renderer, name)).measure;
  } finally {
    await renderer.close();
  }
}

async function measureAppearance({ artboard, appearance, colors, id }) {
  const drawn = await drawing(artboard);
  // The board has part (III) open.
  checkSizesAndType(drawn, { ...SIZES, title: { ...SIZES.title, text: 'Parte (III)' } }, drawn, { what: `the artboard ${artboard} rendered at 1440×900 disagrees with ${id}'s sizes`, fontsMustLoad: false });
  checkColors(drawn, colors, { what: `the artboard ${artboard} disagrees with ${id}'s colors` });

  const opened = await openPart2(appearance);
  try {
    const measure = await opened.screen.design('measure');
    assert.equal(
      measure.dark,
      appearance === 'Dark',
      `the app's web view does not take the ${appearance.toLowerCase()} appearance asked through VIVARIUM_DEBUG_APPEARANCE (prefers-color-scheme is ${measure.dark ? 'dark' : 'light'})`,
    );
    checkSizesAndType(measure, SIZES, drawn, { what: `part 2 in the ${appearance.toLowerCase()} appearance does not measure as drawn` });
    checkColors(measure, colors, { what: `part 2 in the ${appearance.toLowerCase()} appearance does not have the drawn colors` });
  } finally {
    await opened.close();
  }
}

test('writing-19 · in the light appearance at 1440×900, part 2 measures as drawn: regions 52/820/28, widths of Main, a 640-point column 36 below the top, Literata 32/40/500 and 18/1.7, and the light colors', async () => {
  await measureAppearance({ artboard: 'Main', appearance: 'Light', colors: LIGHT, id: 'writing-19' });
});

test('writing-20 · in the dark appearance at 1440×900, part 2 keeps every light size and font and takes the dark colors of OscuroMain', async () => {
  await measureAppearance({ artboard: 'OscuroMain', appearance: 'Dark', colors: DARK, id: 'writing-20' });
});
