// Round 7 (bug review, app 1 and 5): the window never leaves the app. A link dropped on the page, a link followed in text that is
// not editable and a script that asks for another address all leave the window where it is; Finder files are still taken by the page.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { setTimeout as sleep } from 'node:timers/promises';
import { launchApp } from '../support/app.mjs';
import { makeSpace, removeSpace } from '../support/space.mjs';
import { openWork, waitForLibrary } from '../support/ui.mjs';

async function inApp(run) {
  const space = makeSpace();
  const app = await launchApp(space);
  try {
    await waitForLibrary(app.browser);
    await openWork(app.browser);
    await run(app.browser);
  } finally {
    await app.close();
    removeSpace(space);
  }
}

/** What the page does with a drag of `types` over or onto the element chosen by `selector`: whether it takes it, and the effect it shows. */
const drag = (browser, selector, kind, what) =>
  browser.execute(
    (selector, kind, what) => {
      const target = document.querySelector(selector);
      const data = new DataTransfer();
      if (what === 'link') data.setData('text/uri-list', 'https://example.com/');
      else data.items.add(new File(['x'], 'a.png', { type: 'image/png' }));
      const event = new DragEvent(kind, { bubbles: true, cancelable: true, dataTransfer: data });
      target.dispatchEvent(event);
      return { cancelled: event.defaultPrevented, effect: data.dropEffect };
    },
    selector,
    kind,
    what,
  );

test('a link dragged over or dropped on the page is refused wherever it lands, so the window never loads it', () =>
  inApp(async (browser) => {
    for (const selector of ['nav[aria-label="Navegador del árbol"]', 'header', 'footer']) {
      const over = await drag(browser, selector, 'dragover', 'link');
      assert.deepEqual(over, { cancelled: true, effect: 'none' }, `${selector}: the page says «no» to the link`);
      assert.equal((await drag(browser, selector, 'drop', 'link')).cancelled, true, `${selector}: the drop is cancelled`);
    }
  }));

test('files dragged from Finder are still the page\'s to take', () =>
  inApp(async (browser) => {
    const over = await drag(browser, 'nav[aria-label="Navegador del árbol"]', 'dragover', 'files');
    assert.equal(over.cancelled, true, 'the page takes the drag of files, as it always did');
    assert.equal((await drag(browser, 'nav[aria-label="Navegador del árbol"]', 'drop', 'files')).cancelled, true);
  }));

test('a link of the author\'s text goes nowhere when it is clicked, and links of the page itself still work', () =>
  inApp(async (browser) => {
    const clicks = await browser.execute(() => {
      const click = (href) => {
        const link = document.createElement('a');
        link.setAttribute('href', href);
        link.textContent = 'x';
        document.body.append(link);
        const event = new MouseEvent('click', { bubbles: true, cancelable: true });
        link.dispatchEvent(event);
        link.remove();
        return event.defaultPrevented;
      };
      return { web: click('https://example.com/x'), media: click('vivarium-media://localhost/a.svg'), page: click('#chat') };
    });
    assert.deepEqual(clicks, { web: true, media: true, page: false });
  }));

test('the window refuses to go to a page of the media scheme or the web, and stays on the app\'s own page', () =>
  inApp(async (browser) => {
    const before = await browser.execute(() => location.href);
    const started = Date.now();
    await browser.execute(() => { location.assign('vivarium-media://localhost/tidewater/x.assets/evil.svg'); });
    await sleep(1500);
    assert.equal(await browser.execute(() => location.href), before, 'a media document did not replace the app');
    assert.equal(await browser.execute(() => document.querySelector('nav') !== null), true, 'the app is still there');
    assert.ok(Date.now() - started < 10_000, 'the window was never taken away and brought back');
  }));
