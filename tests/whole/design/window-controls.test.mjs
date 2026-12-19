// gdd:shell-1 — The window's three standard buttons sit on the line the title bar draws (BarraTitulo and Main), in both windows,
// and stay there after the window is resized and after the appearance changes.
//
// The debug build's `debug_window_controls` command reports each button's frame in points from the top left of the window's
// content. The drawing puts the buttons' centres 26 points down (the middle of the 52-point bar, where the panel toggle and the
// work's title are centred) and 24, 44 and 64 points across (18 of padding, 12-point buttons 8 apart).
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { setTimeout as sleep } from 'node:timers/promises';
import { openPart2, sizeViewport } from '../support/design-page.mjs';
import { eventually } from '../support/ui.mjs';

const CENTRES_X = [24, 44, 64];
const names = ['close', 'minimize', 'zoom'];

const controls = (browser) => browser.execute(() => window.__TAURI_INTERNALS__.invoke('debug_window_controls'));

/** Where the bar's content line is in the page: the middle of the panel toggle that BarraTitulo centres in the bar. */
const drawnLine = (browser) => browser.execute(() => {
  const bar = document.querySelector('header');
  const toggle = bar.querySelector('ki-icon-button').getBoundingClientRect();
  return { bar: bar.getBoundingClientRect().height, toggle: toggle.top + toggle.height / 2 };
});

function assertOnTheLine(window, line, what) {
  assert.equal(window.full_screen, false, `${what}: not in full screen`);
  assert.deepEqual(window.buttons.map((button) => button.name), names, `${what}: the three buttons`);
  window.buttons.forEach((button, index) => {
    assert.ok(Math.abs(button.centre_y - line) <= 0.5, `${what}: ${button.name} is centred ${button.centre_y} from the top, the line is ${line}`);
    assert.ok(Math.abs(button.centre_x - CENTRES_X[index]) <= 0.5, `${what}: ${button.name} is centred ${button.centre_x} from the left, the drawing says ${CENTRES_X[index]}`);
    assert.ok(Math.abs(button.y + button.height / 2 - button.centre_y) < 0.01, `${what}: the frame and the centre agree`);
  });
}

for (const appearance of ['Light', 'Dark']) {
  test(`shell-1 · the window buttons are centred on the title bar's line in the main and the Settings windows, in ${appearance}`, async () => {
    const opened = await openPart2(appearance);
    try {
      const { browser } = opened;
      const drawn = await drawnLine(browser);
      assert.equal(drawn.bar, 52, 'the bar is drawn 52 points high');
      assert.equal(drawn.toggle, 26, 'and its content line is 26 down');
      assertOnTheLine((await controls(browser)).main, drawn.toggle, 'main');

      await browser.execute(() => window.__TAURI_INTERNALS__.invoke('open_settings'));
      const both = await eventually(() => controls(browser), (found) => found.settings !== undefined, { message: 'the Settings window opened' });
      assertOnTheLine(both.settings, 26, 'settings');
      assertOnTheLine(both.main, 26, 'main with Settings open');
    } finally {
      await opened.close();
    }
  });
}

test('shell-2 · the buttons stay on the line after the window is resized and after the appearance changes', async () => {
  const opened = await openPart2('Light');
  try {
    const { browser } = opened;
    for (const [width, height] of [[1100, 700], [1280, 820], [1440, 900]]) {
      await sizeViewport(browser, width, height);
      await eventually(() => controls(browser), (found) => Math.abs(found.main.buttons[0].centre_y - 26) <= 0.5, { message: `the buttons on the line at ${width}×${height}` });
      assertOnTheLine((await controls(browser)).main, 26, `main at ${width}×${height}`);
    }
    await browser.execute(() => window.__TAURI_INTERNALS__.invoke('debug_appearance', { appearance: 'dark' }));
    await sleep(500);
    assertOnTheLine((await controls(browser)).main, 26, 'main after the appearance changed');
  } finally {
    await opened.close();
  }
});

// Owner report of 19 December 2026: in full screen macOS hides the three buttons, and the room the bar left for them stayed
// empty. The page reads whether its window is in full screen (a read the window may make) and drops that room only then.
test('shell-3 · the title bar leaves room for the window buttons only outside full screen', async () => {
  const opened = await openPart2('Light');
  try {
    const { browser } = opened;
    const read = () => browser.execute(async () => ({
      full: await window.__TAURI_INTERNALS__.invoke('plugin:window|is_fullscreen', { label: 'main' }),
      marked: document.documentElement.classList.contains('vv-full-screen'),
      room: document.querySelector('header .vv-controls-slot').getBoundingClientRect().width,
    }));
    assert.deepEqual(await read(), { full: false, marked: false, room: 52 }, 'a window that is not in full screen keeps the buttons\' room');
    const room = await browser.execute(() => {
      document.documentElement.classList.add('vv-full-screen');
      const width = document.querySelector('header .vv-controls-slot').getBoundingClientRect().width;
      document.documentElement.classList.remove('vv-full-screen');
      return width;
    });
    assert.equal(room, 0, 'in full screen the room goes');
  } finally {
    await opened.close();
  }
});
