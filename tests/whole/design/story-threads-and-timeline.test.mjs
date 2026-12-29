// gdd:timeline-8 — Cronología says what it shares with "Cronologia.dc.html" as that board draws it, light and dark, and every text
// in it keeps the 4.5:1 contrast, with an event chosen and its card open.
import assert from 'node:assert/strict';
import { checkContrast } from '../support/contrast.mjs';
import { sizeViewport } from '../support/design-page.mjs';
import { boards } from '../support/same-words.mjs';
import { detail, eventNames, inTimeline, openTimeline, pick } from '../support/timeline.mjs';
import { launchAt } from '../support/resume.mjs';
import { NOW, serialSpace } from '../support/outline-views.mjs';
import { removeSpace } from '../support/space.mjs';
import { eventually, openView, openWork } from '../support/ui.mjs';

const withTimeline = (appearance, run) => inTimeline(async (browser) => {
  await sizeViewport(browser, 1440, 900);
  await run({ browser });
}, { appearance });

const inStory = (browser, words) => browser.execute((said) => [...document.querySelectorAll('vv-timeline .modes button')].find((button) => button.textContent.trim() === said).click(), words);

/** What the drawing says nothing about, on «Por orden de lectura», where the events are. */
async function readable({ browser }) {
  await inStory(browser, 'Por orden de lectura');
  await pick(browser, 'La tormenta');
  await eventually(() => detail(browser), Boolean, { message: 'the event card' });
  assert.deepEqual(await eventNames(browser), ['El naufragio', 'La tormenta', 'La verbena', 'La disputa']);
  await checkContrast(browser, 'Cronología', ['Por fecha', 'Por orden de lectura', 'Hilos', 'El naufragio', 'La tormenta', 'Cuándo: invierno del año 2']);
}

boards('timeline-8 · Cronología', withTimeline, [
  {
    go: async ({ browser }) => {
      await openTimeline(browser);
      await inStory(browser, 'Por fecha');
      await eventually(() => browser.execute(() => Boolean(document.querySelector('vv-timeline .days'))), Boolean, { message: 'the days of the story' });
    },
    // The board in design/ still writes «En la historia» and «En el relato»; the canvas of 28 December, «Por fecha» and «Por orden
    // de lectura», so the two tabs and the line under the title are not among the shared words.
    board: 'Cronologia', within: 'vv-timeline', drawnWithin: 'main', least: 4,
  },
  { go: readable },
]);

// A serial whose outline says the days of its episodes: the days, the episodes and the parts the board draws.
const withDays = async (appearance, run) => {
  const space = serialSpace();
  const app = await launchAt(space, NOW, { appearance });
  try {
    await sizeViewport(app.browser, 1440, 900);
    await openWork(app.browser);
    await openView(app.browser, 'Cronología');
    await eventually(() => app.browser.execute(() => Boolean(document.querySelector('vv-timeline .modes'))), Boolean, { message: 'Cronología' });
    await run({ browser: app.browser });
  } finally {
    try {
      await app.close();
    } finally {
      removeSpace(space);
    }
  }
};

boards('timeline-8 · Cronología of a serial with days', withDays, [
  {
    go: async ({ browser }) => {
      await inStory(browser, 'Por fecha');
      await eventually(() => browser.execute(() => Boolean(document.querySelector('vv-timeline .days .ep'))), Boolean, { message: 'the episodes on their days' });
    },
    board: 'Cronologia', within: 'vv-timeline', drawnWithin: 'main', least: 9,
  },
]);
