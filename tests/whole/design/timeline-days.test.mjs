// gdd:timeline-9 — The day axis of the chronology is drawn as the Cronologia artboard draws it, in light and dark: the lanes, the episode
// bands, the parts, the threads and the cards under them.
import assert from 'node:assert/strict';
import { readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { artboardRenderer } from '../support/artboard.mjs';
import { Differences, sizeViewport } from '../support/design-page.mjs';
import { segmentWords } from '../support/segments.mjs';
import { DISPUTA, EPISODE, inTimeline } from '../support/timeline.mjs';
import { eventually, openView } from '../support/ui.mjs';

function measure(names) {
  const own = (element) => (element ? getComputedStyle(element) : null);
  const first = (selector) => document.querySelector(selector);
  const [lane, band, part, thread, tick, label, heading, card, marker, bar] = names.map((selector) => first(selector));
  const box = (element) => element?.getBoundingClientRect();
  const type = (element) => [own(element)?.fontSize, own(element)?.fontWeight, own(element)?.color].join('|');
  return {
    heading: [own(heading)?.fontFamily.split(',')[0], own(heading)?.fontSize, own(heading)?.lineHeight].join('|'),
    laneHeight: box(lane)?.height,
    laneLine: own(lane)?.borderTopWidth,
    band: [box(band)?.height, own(band)?.borderRadius, own(band)?.backgroundColor, type(band)].join('|'),
    part: [box(part)?.width, box(part)?.height, own(part)?.borderRadius, own(part)?.backgroundColor].join('|'),
    thread: [box(thread)?.height, own(thread)?.borderRadius, type(thread)].join('|'),
    tick: type(tick),
    label: [type(label), box(label)?.width].join('|'),
    card: [own(card)?.borderRadius, own(card)?.padding, own(card)?.backgroundColor].join('|'),
    markerStart: own(marker)?.top,
    // Where the line under the bar stands in the view, as under the Map's.
    barFoot: box(bar)?.bottom - box(bar?.closest('main'))?.top,
  };
}

const BOARD = ['.pt-lane', '.pt-ep', '.pt-part', '.pt-hilo[data-open]', '.pt-tick', '.pt-lab', 'h1', '.vv-card', '.pt-wrap > span[aria-hidden]', 'main > div:first-child'];
const APP = ['vv-timeline-days .lane', 'vv-timeline-days .ep:not(.undated)', 'vv-timeline-days .part', 'vv-timeline-days .hilo.open', 'vv-timeline-days .tick', 'vv-timeline-days .lab', 'vv-timeline-days h1', 'vv-timeline-days .vv-card', 'vv-timeline-days .now-line', 'vv-timeline .bar'];

for (const [appearance, prefix] of [['light', ''], ['dark', 'Oscuro']]) {
  test(`timeline-9 · the day axis of Cronología matches its artboard in ${appearance}`, async () => {
    const renderer = await artboardRenderer();
    try {
      const drawn = await (await renderer.render(`${prefix}Cronologia`)).page.evaluate(measure, BOARD);
      await inTimeline(async (browser, space) => {
        const episode = path.join(space, EPISODE, 'branch.md');
        writeFileSync(episode, `${readFileSync(episode, 'utf8')}\n**Cuándo.** Primera semana de regatas, desde el sábado 28 de noviembre de 1998 hasta el 6 de enero de 1999.\n`);
        await sizeViewport(browser, 1440, 900);
        await openView(browser, 'Cronología', { days: true });
        await eventually(() => browser.execute(() => document.querySelectorAll('vv-timeline-days .ep:not(.undated)').length), (count) => count > 0, { message: 'the dated episode on the axis' });
        const app = await browser.execute(measure, APP);
        const differences = new Differences(`Cronología in ${appearance}`);
        for (const [name, expected] of Object.entries(drawn)) {
          if (typeof expected === 'number') differences.near(name, app[name], expected, 1);
          else differences.equal(name, app[name], expected);
        }
        differences.assertNone();
        // The two orders of the bar and, with the telling, the four scales of a work with a date: whole in the narrowest window too.
        const disputa = path.join(space, DISPUTA);
        writeFileSync(disputa, readFileSync(disputa, 'utf8').replace('hace mucho, antes de todo', 'hacia 1920'));
        await openView(browser, 'Cronología');
        await eventually(() => browser.execute(() => document.querySelectorAll('vv-timeline-bar .scales ki-segment').length), (count) => count === 4, { message: 'the four scales' });
        for (const [width, height] of [[1440, 900], [960, 600]]) {
          await sizeViewport(browser, width, height);
          const { widths, cut, out } = await browser.execute(segmentWords, 'vv-timeline-bar');
          assert.deepEqual({ ways: widths.length, cut, out }, { ways: 6, cut: [], out: [] }, `the words of the bar at ${width}`);
        }
      }, { appearance });
    } finally {
      await renderer.close();
    }
  });
}
