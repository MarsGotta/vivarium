// The library after the design round (PropBiblioteca): the tree in progress is one large card under «Seguir escribiendo», with the way
// back in at its side; the other trees follow in a grid and the library scrolls as a whole when they are many.
import assert from 'node:assert/strict';
import { cpSync, mkdirSync, readdirSync, readFileSync, statSync, utimesSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { launchApp } from '../support/app.mjs';
import { fakeClaude } from '../support/claude-review.mjs';
import { sizeViewport } from '../support/design-page.mjs';
import { makeSpace, removeSpace } from '../support/space.mjs';
import { eventually, page } from '../support/ui.mjs';

const measure = (browser) => browser.execute(() => {
  const body = document.querySelector('vv-library .body');
  const featured = document.querySelector('vv-library vv-tree-card .vv-work.featured');
  const cards = [...document.querySelectorAll('vv-library vv-tree-card .vv-work')];
  if (!body || !featured || cards.length === 0) return null;
  const label = [...document.querySelectorAll('vv-library p')].find((item) => item.textContent.trim() === 'Seguir escribiendo');
  const button = featured.querySelector('ki-button');
  return {
    cards: cards.length, featuredFirst: cards[0] === featured, featuredCount: document.querySelectorAll('vv-library .vv-work.featured').length,
    label: Boolean(label), button: button ? button.textContent.trim() : null, variant: button?.getAttribute('variant'),
    scrollable: body.scrollHeight - body.clientHeight, wide: featured.getBoundingClientRect().width,
    other: cards[1] ? cards[1].getBoundingClientRect().width : 0,
  };
});

test('polish-4 · the tree in progress is one large card, the others follow in a grid and a long list scrolls', async () => {
  const space = makeSpace();
  for (let n = 1; n <= 15; n += 1) {
    mkdirSync(path.join(space, `obra-${n}`), { recursive: true });
    writeFileSync(path.join(space, `obra-${n}`, 'index.md'), `---\nokf_version: "0.3"\ntitle: Obra ${n}\n---\n`);
  }
  const fake = fakeClaude();
  const app = await launchApp(space, { env: fake.env });
  try {
    const { browser } = app;
    await sizeViewport(browser, 1440, 900);
    const found = await eventually(() => measure(browser), (now) => now && now.cards >= 15, { timeout: 30_000, message: 'the library with many works' });
    assert.equal(found.featuredCount, 1, 'only one tree is in progress');
    assert.ok(found.featuredFirst && found.label, `the large card comes first under «Seguir escribiendo»: ${JSON.stringify(found)}`);
    assert.match(found.button, /^Seguir en /, 'the card holds the way back in');
    assert.equal(found.variant, 'primary');
    assert.ok(found.wide > found.other * 2.5, `the card is large next to the others: ${JSON.stringify(found)}`);
    assert.ok(found.scrollable > 0, `the works make the library scroll: ${JSON.stringify(found)}`);
    await page(browser, 'click', found.button, 'library');
    const editor = await eventually(() => page(browser, 'editor'), (now) => now.exists, { timeout: 30_000, message: 'the tree open from its card' });
    assert.ok(editor.exists);
  } finally {
    await app.close();
    fake.close();
    removeSpace(space);
  }
});

/** Every file under a folder, with the day it was last saved set to `seconds`. */
function saved(folder, seconds) {
  for (const entry of readdirSync(folder, { withFileTypes: true })) {
    const file = path.join(folder, entry.name);
    if (entry.isDirectory()) saved(file, seconds);
    else utimesSync(file, seconds, seconds);
  }
}

// library-recency: the tree in progress is where she wrote last, by the saves of its files, whatever else rewrote an index cache.
test('library-recency · «Seguir escribiendo» features the tree whose files were saved last, not the one whose index cache is newest', async () => {
  const space = makeSpace();
  cpSync(path.join(space, 'tidewater'), path.join(space, 'norte'), { recursive: true });
  const index = path.join(space, 'norte', 'index.md');
  writeFileSync(index, readFileSync(index, 'utf8').replace('title: Tidewater', 'title: Norte'));
  saved(path.join(space, 'tidewater', 'branches'), Date.parse('2026-01-01T10:00:00Z') / 1000);
  saved(path.join(space, 'norte', 'branches'), Date.parse('2026-06-01T10:00:00Z') / 1000);
  // The older tree was read last: anything that opens or indexes a tree rewrites its cache.
  mkdirSync(path.join(space, 'tidewater', '.vivarium'), { recursive: true });
  const cache = path.join(space, 'tidewater', '.vivarium', 'index.sqlite');
  writeFileSync(cache, '');
  const late = Date.parse('2026-12-01T10:00:00Z') / 1000;
  utimesSync(cache, late, late);
  assert.ok(statSync(cache).mtimeMs / 1000 > Date.parse('2026-06-02T00:00:00Z') / 1000);
  const fake = fakeClaude();
  const app = await launchApp(space, { env: fake.env });
  try {
    const title = await eventually(() => app.browser.execute(() => {
      const card = document.querySelector('vv-library vv-tree-card .vv-work.featured');
      return card ? card.textContent.replace(/\s+/g, ' ') : null;
    }), Boolean, { timeout: 30_000, message: 'the featured tree' });
    assert.match(title, /Norte/);
    assert.doesNotMatch(title, /Tidewater/);
  } finally {
    await app.close();
    fake.close();
    removeSpace(space);
  }
});
