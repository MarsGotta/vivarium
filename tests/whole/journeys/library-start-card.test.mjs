// The card that starts a tree stays at the top of its column (polish after the author's test): level with the first work, and in
// view while a long list of works scrolls.
import assert from 'node:assert/strict';
import { mkdirSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { launchApp } from '../support/app.mjs';
import { fakeClaude } from '../support/claude-review.mjs';
import { sizeViewport } from '../support/design-page.mjs';
import { makeSpace, removeSpace } from '../support/space.mjs';
import { eventually } from '../support/ui.mjs';

const measure = (browser) => browser.execute(() => {
  const body = document.querySelector('vv-library .body');
  const card = document.querySelector('vv-library .start-together');
  const first = document.querySelector('vv-library vv-tree-card');
  if (!body || !card || !first) return null;
  const top = (element) => element.getBoundingClientRect().top;
  return { body: top(body), card: top(card), first: top(first), cards: document.querySelectorAll('vv-library vv-tree-card').length, scrollable: body.scrollHeight - body.clientHeight, height: card.getBoundingClientRect().height };
});

test('polish-4 · the card that starts a tree is level with the first work and stays in view while many works scroll', async () => {
  const space = makeSpace();
  for (let n = 1; n <= 9; n += 1) {
    mkdirSync(path.join(space, `obra-${n}`), { recursive: true });
    writeFileSync(path.join(space, `obra-${n}`, 'index.md'), `---\nokf_version: "0.3"\ntitle: Obra ${n}\n---\n`);
  }
  const fake = fakeClaude();
  const app = await launchApp(space, { env: fake.env });
  try {
    const { browser } = app;
    await sizeViewport(browser, 1440, 900);
    const start = await eventually(() => measure(browser), (found) => found && found.cards >= 8, { timeout: 30_000, message: 'the library with many works' });
    assert.ok(start.scrollable > 400, `the works make the library scroll: ${JSON.stringify(start)}`);
    assert.ok(Math.abs(start.card - start.first) <= 1, `the card is level with the first work: ${JSON.stringify(start)}`);
    await browser.execute(() => { document.querySelector('vv-library .body').scrollTop = 350; });
    const scrolled = await eventually(() => measure(browser), (found) => found && found.first < found.body, { message: 'the works scrolled past' });
    assert.ok(scrolled.card >= scrolled.body && scrolled.card <= scrolled.body + 120, `the card stays at the top of the view, where the content starts: ${JSON.stringify(scrolled)}`);
  } finally {
    await app.close();
    fake.close();
    removeSpace(space);
  }
});
