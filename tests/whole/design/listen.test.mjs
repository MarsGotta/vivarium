// gdd:listen-6
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { artboardRenderer } from '../support/artboard.mjs';
import { sizeViewport } from '../support/design-page.mjs';
import { FIFTH, LISTEN_BODY, PLAYER, listenApp, makeListenSpace, openListenPart, startListening, waitForHighlight } from '../support/listen.mjs';
import { removeSpace } from '../support/space.mjs';
import { eventually, page } from '../support/ui.mjs';

function measure(playerSelector) {
  const player = document.querySelector(playerSelector);
  const mark = document.querySelector('.vv-reading');
  const past = document.querySelector('.vv-read-done');
  const main = document.querySelector('main');
  const title = main.querySelector('h1');
  // In the app the title sits in its own element, inside the heading row; on the drawing its parent is the row.
  const row = title.closest('.heading') ?? title.parentElement;
  const badge = row.querySelector('ki-badge');
  const readingTime = row.querySelector('.vv-meta');
  const trail = main.querySelector('p.vv-meta');
  const region = (element) => {
    const { x, y, width, height } = element.getBoundingClientRect();
    return { x, y, width, height };
  };
  const styles = (element, names) => names.map((name) => getComputedStyle(element).getPropertyValue(name));
  return {
    player: region(player),
    editor: region(main),
    header: region(document.querySelector('header')),
    trail: region(trail),
    trailText: trail.textContent.trim(),
    title: region(title),
    titleText: title.textContent.trim(),
    badge: region(badge),
    badgeText: badge.textContent.trim(),
    readingTime: readingTime && region(readingTime),
    readingTimeText: readingTime?.textContent.trim(),
    playbackHeadphones: main.querySelectorAll('ki-icon-button[label="Escuchar la parte"]').length,
    status: region(document.querySelector('footer')),
    navigator: region(document.querySelector('vv-navigator')?.firstElementChild ?? main.previousElementSibling),
    progress: region(player.querySelector('ki-progress')),
    progressLabel: player.querySelector('ki-progress').label,
    playerStyle: styles(player, ['background-color', 'border-color', 'border-radius', 'padding', 'gap', 'box-shadow']),
    markStyle: styles(mark, ['background-color', 'border-radius', 'box-shadow']),
    pastStyle: styles(past, ['color']),
    controls: [...player.querySelectorAll('ki-icon-button')].map((element) => [
      element.getAttribute('label'), element.getAttribute('variant'), element.getAttribute('size'),
      element.querySelector('ki-icon').name,
    ]),
    panel: Boolean(document.querySelector('aside')?.getClientRects().length),
  };
}

function headphones() {
  const button = document.querySelector('ki-icon-button[label="Escuchar la parte"]');
  const { width, height } = button.getBoundingClientRect();
  return {
    width, height,
    variant: button.getAttribute('variant'),
    size: button.getAttribute('size'),
    icon: button.querySelector('ki-icon').getAttribute('name'),
    tooltip: button.closest('ki-tooltip').label,
  };
}

for (const [appearance, artboard] of [['light', 'Escuchar'], ['dark', 'OscuroEscuchar']]) {
  test(`listen-6 · the player, highlight and regions match ${artboard}.dc.html`, async (t) => {
    const renderer = await artboardRenderer();
    t.after(() => renderer.close());
    const drawing = (await renderer.render(artboard)).page;
    // Load the bundled face for this artboard's title so its fallback does not shift the badge.
    const literata = readFileSync(new URL('../../../ui/dist/vivarium/browser/fonts/literata-latin-opsz-normal.woff2', import.meta.url));
    await drawing.addStyleTag({
      content: `@font-face { font-family: Literata; font-weight: 200 900; src: url(data:font/woff2;base64,${literata.toString('base64')}); }`,
    });
    await drawing.evaluate(() => document.fonts.load('500 30px Literata'));
    const drawn = await drawing.evaluate(measure, PLAYER);
    // Escuchar imports BarraTitulo, while the actual headphones control is drawn in Main's editor header.
    const drawnHeadphones = await (await renderer.render('Main')).page.evaluate(headphones);
    // The sample excerpt is short. Extend the part below the excerpt so the estimate is seven minutes.
    const space = makeListenSpace(`${LISTEN_BODY}\n${'Sobre el agua quedan las luces del puerto. '.repeat(165)}\n`);
    t.after(() => removeSpace(space));
    const app = await listenApp(space, { appearance });
    t.after(() => app.close());
    const { browser } = app;
    await sizeViewport(browser, 1440, 900);
    await openListenPart(browser);
    await eventually(() => browser.execute(() => document.fonts.status), (status) => status === 'loaded');
    await eventually(() => page(browser, 'find', 'Escuchar la parte'), (hits) => hits.length > 0);
    assert.deepEqual(await browser.execute(headphones), drawnHeadphones);
    await startListening(browser);
    await waitForHighlight(browser, FIFTH);
    const shown = await browser.execute(measure, PLAYER);
    // Where the breadcrumb, the title and its state stand follows the words of the part and of its branch, which the board
    // draws of another part (redrawn on 24 December 2026): what is held here is the frame and the player.
    for (const key of ['player', 'editor', 'header', 'status', 'navigator', 'progress']) {
      assert.ok(shown[key], `${key} is visible during playback`);
      for (const edge of ['x', 'y', 'width', 'height']) {
        assert.ok(Math.abs(shown[key][edge] - drawn[key][edge]) <= 1, `${key}.${edge}: expected ${drawn[key][edge]}, got ${shown[key][edge]}`);
      }
    }
    for (const key of ['playerStyle', 'markStyle', 'pastStyle', 'controls', 'panel', 'progressLabel', 'playbackHeadphones']) {
      assert.deepEqual(shown[key], drawn[key], key);
    }
    assert.ok((await page(browser, 'shownText', 'statusBar')).includes('Leyendo en voz alta · sin IA'));
    // The speed and voice choices are Kimen menus opening above their buttons, which keep the drawn down chevron.
    assert.deepEqual(await browser.execute((selector) => {
      const player = document.querySelector(selector);
      return {
        menus: [...player.querySelectorAll('ki-menu')].map((menu) => [menu.getAttribute('anchor'), menu.getAttribute('placement')]),
        handBuilt: player.querySelectorAll('.vv-menu, .vv-mi').length,
        chevrons: [...player.querySelectorAll('ki-button ki-icon')].map((icon) => icon.getAttribute('name')),
      };
    }, PLAYER), { menus: [['listen-speed', 'top-end'], ['listen-voice', 'top-end']], handBuilt: 0, chevrons: ['chevron-down', 'chevron-down'] });
  });
}
