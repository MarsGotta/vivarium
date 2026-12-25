// gdd:mentions-1 mentions-2 mentions-3 mentions-4 mentions-5 mentions-6 listen-2
import assert from 'node:assert/strict';
import { existsSync, rmSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { FIRST, listenApp, makeListenSpace, openListenPart, startListening, waitForHighlight, waitForSpeech } from '../support/listen.mjs';
import { CHAPTER_6, DISMISSALS, INDEX, marks, mentionSpace, openMentionApp, openMentionBranch, showMentions, useMark } from '../support/mentions.mjs';
import { PART_2 } from '../support/paths.mjs';
import { ROOTS, openRootView } from '../support/roots.mjs';
import { git, removeSpace, text } from '../support/space.mjs';
import { choose } from '../support/text-menu.mjs';
import { closeWork, eventually, page, type, typeAtEnd } from '../support/ui.mjs';

async function fixture(t, prepare = () => {}) {
  const space = mentionSpace();
  let app;
  t.after(async () => {
    try {
      await app?.close();
    } finally {
      removeSpace(space);
    }
  });
  prepare(space);
  app = await openMentionApp(space);
  return {
    space,
    browser: app.browser,
    async reopen() {
      await app.close();
      for (const suffix of ['', '-wal', '-shm', '-journal']) {
        rmSync(path.join(space, INDEX + suffix), { force: true });
      }
      app = await openMentionApp(space);
      return app.browser;
    },
  };
}

test('mentions-1 and mentions-2 · a name and alias open the root, while other words do not count', async (t) => {
  const { browser } = await fixture(t);
  await eventually(() => marks(browser), (items) => items.includes('Nora Vance'));
  // mentions-1 and mentions-6: the first range crosses the UTF-16 boundary after the emoji.
  const first = await browser.execute(() => document.querySelector('.tiptap .vv-mention').textContent);
  assert.equal(first, 'Nora Vance');
  assert.ok(!(await marks(browser)).some((word) => ['Vance', 'Noral'].includes(word)));
  await useMark(browser, 'Nora Vance', 'mouseover');
  await eventually(() => page(browser, 'find', 'Abrir raíz', 'editor'), (hits) => hits.length > 0);
  await useMark(browser, 'Nora Vance', 'click');
  await openRootView(browser, 'Nora Vance');
  const mentions = await showMentions(browser, 'Nora Vance');
  // mentions-1: the chapter branch itself also contains the declared alias. Fix pass S49: each row names its part in short.
  assert.equal(mentions.rows.filter((row) => row.includes('Capítulo 5')).length, 3);
  assert.ok(!mentions.rows.some((row) => row.includes('Vance y Noral')));
});

// backlog shown-text-order: the shown-text walk reads in document order, so a phrase that crosses a mark reads as written.
test('mentions-1 · the shown text reads a phrase that crosses an underlined name in the order of the page', async (t) => {
  const { browser } = await fixture(t);
  await eventually(() => marks(browser), (items) => items.includes('Nora Vance'));
  const shown = await page(browser, 'shownText', 'editor');
  assert.ok(shown.includes('Nora Vance miró la bahía. Vance y Noral eran nombres del cuaderno.'), `the editor reads: ${shown}`);
});

test('listen-2 · clicking an underlined mention jumps to its sentence and keeps reading', async (t) => {
  const first = 'Al amanecer, Nora Vance miró la bahía.';
  const space = makeListenSpace(`${first} ${FIRST} En el bar silbaban una canción.\n`, { additions: [['roots', ROOTS]] });
  t.after(() => removeSpace(space));
  const app = await listenApp(space);
  t.after(() => app.close());
  const { browser } = app;
  await openListenPart(browser, first);
  await eventually(() => marks(browser), (items) => items.includes('Nora Vance'));
  await startListening(browser);
  const initial = await waitForSpeech(app, ({ text }) => text === first);
  await waitForHighlight(browser, FIRST);
  await useMark(browser, 'Nora Vance', 'click');
  await waitForHighlight(browser, first);
  await waitForSpeech(app, ({ id, text }) => id !== initial.id && text === first);
  assert.equal((await page(browser, 'editor')).title, 'Parte (II)');
});

test('mentions-edges · a letter typed and taken back leaves the paragraph\'s links drawn', async (t) => {
  const first = 'Al amanecer, Nora Vance miró la bahía.';
  const space = makeListenSpace(`${first} ${FIRST}\n`, { additions: [['roots', ROOTS]] });
  t.after(() => removeSpace(space));
  const app = await listenApp(space);
  t.after(() => app.close());
  const { browser } = app;
  await openListenPart(browser, first);
  await eventually(() => marks(browser), (items) => items.includes('Nora Vance'));
  await typeAtEnd(browser, 0, 'x', { gap: 0 });
  assert.equal(await browser.execute(() => document.execCommand('delete')), true);
  await new Promise((resolve) => setTimeout(resolve, 600));
  assert.ok((await marks(browser)).includes('Nora Vance'), 'the link was not drawn again');
});

test('mentions-3 and mentions-6 · a dismissal survives a restart and cache rebuild', async (t) => {
  const space = await fixture(t);
  const before = text(space.space, PART_2);
  let browser = space.browser;
  const initial = await eventually(() => marks(browser), (items) => items.includes('el papel'));
  assert.deepEqual(initial, ['Nora Vance', 'El papel', 'el papel', 'LA VIGÍA']);
  await useMark(browser, 'el papel', 'contextmenu');
  await eventually(() => page(browser, 'find', 'Esta no es La nota', null), (hits) => hits.length > 0);
  await page(browser, 'click', 'Esta no es La nota', null);
  const remaining = await eventually(() => marks(browser), (items) => items.length === 3);
  assert.deepEqual(remaining, initial.filter((item) => item !== 'el papel'));
  const listed = await showMentions(browser, 'La nota');
  assert.deepEqual(listed.rows.filter((row) => row.includes('Capítulo 5')).map((row) => row.trim().split('(II)')[1].trim()), ['El papel estaba seco.']);
  assert.ok(existsSync(path.join(space.space, INDEX)));
  await closeWork(browser);
  const tracked = git(space.space, 'ls-tree', '-r', '--name-only', 'HEAD').split('\n');
  assert.ok(tracked.includes(DISMISSALS));
  assert.ok(!tracked.some((file) => file.startsWith(INDEX)));
  assert.equal(git(space.space, 'check-ignore', INDEX).trim(), INDEX);
  assert.equal(text(space.space, PART_2), before);
  browser = await space.reopen();
  assert.deepEqual(await eventually(() => marks(browser), (items) => items.length === 3), remaining);
  // mentions-6: reopening the work rebuilds the cache before a report or preview is requested.
  await eventually(() => existsSync(path.join(space.space, INDEX)), Boolean, { message: 'the index to rebuild on reopening' });
  assert.deepEqual(await showMentions(browser, 'La nota'), listed);

  // mentions-3: editing one side of the alias preserves the dismissal.
  await openMentionBranch(browser);
  await eventually(() => marks(browser), (items) => items.length === 3);
  const last = 'y salió.';
  await page(browser, 'selectBetween', last, 2, last, last.length);
  await type(browser, 'entró.', { gap: 0 });
  assert.deepEqual(await eventually(() => marks(browser), (items) => items.length === 3), remaining);
  assert.deepEqual(await showMentions(browser, 'La nota'), listed);
  assert.equal(text(space.space, PART_2), before.replace('y salió.', 'y entró.'));
});

test('mentions-4 and mentions-5 · live typing adds the latest occurrence and its sentence', async (t) => {
  const { browser, space } = await fixture(t);
  const file = `${CHAPTER_6}/part-3.md`;
  const source = text(space, file);
  const before = await showMentions(browser, 'Nora Vance');
  await openMentionBranch(browser, 'Parte (III)', 'Capítulo 6');
  await typeAtEnd(browser, -1, ' Nora volvió.', { gap: 0 });
  await eventually(() => marks(browser), (items) => items.includes('Nora'), { message: 'the live underline' });
  await useMark(browser, 'Nora', 'mouseover');
  const preview = await eventually(() => browser.execute(() => {
    const pop = document.querySelector('.mention-preview');
    return pop && {
      totals: [...pop.querySelectorAll('.mention-totals span')].map((item) => item.textContent.trim()),
      latest: pop.querySelector('.mention-latest')?.textContent,
    };
  }), (value) => value?.latest?.includes('Nora volvió.'), {
    interval: 30, message: 'the preview to show the unsaved latest appearance',
  });
  assert.equal(text(space, file), source, 'the preview reports on the draft before autosave');
  assert.deepEqual(preview.totals, [`${before.rows.length + 1} menciones`, 'Aparece en 3 capítulos']);
  // The part is named as everywhere else, by its short name in the tree («18 · Aida (III)»), never «Ep. 9 · Cap. 18 · (III)».
  assert.match(preview.latest, /\(III\).*Nora volvió\./s);
  assert.doesNotMatch(preview.latest, /Ep\. |Cap\. /);
  await useMark(browser, 'Nora', 'click');
  await openRootView(browser, 'Nora Vance');
  const after = await showMentions(browser, 'Nora Vance');
  assert.equal(after.rows.length, before.rows.length + 1);
  // mentions-5: the episode's own prose counts, and its location is outside the chapters. Fix pass S45 and S49: the page says one
  // tally «N en 3 capítulos», and each row names its part in short so it never wraps.
  assert.match(after.summary, /^por nombre y alias · \d+ en 3 capítulos y 1 plan$/, 'fix pass T3: the episode\'s own text is said apart');
  assert.match(after.rows[0], /6 \(III\).*Nora volvió\./s);
  await browser.execute(() => document.querySelector('.root-mentions a').click());
  await eventually(() => page(browser, 'editor'), (editor) => editor.title === 'Parte (III)');
});

const IRIS = `${ROOTS}/characters/iris-calloway.md`;

test('mentions-1 and mentions-3 · a shared alias can open and dismiss either candidate', async (t) => {
  const { browser } = await fixture(t, (space) => {
    const iris = text(space, IRIS).replace('  - La vigía', '  - La vigía\n  - Nora Vance');
    writeFileSync(path.join(space, IRIS), iris);
  });
  await eventually(() => marks(browser), (items) => items.includes('Nora Vance'));
  await useMark(browser, 'Nora Vance', 'click');
  await eventually(() => page(browser, 'find', 'Abrir Nora Vance', null), (hits) => hits.length > 0);
  await choose(browser, 'Abrir Iris Calloway');
  await openRootView(browser, 'Iris Calloway');
  await openMentionBranch(browser);
  await eventually(() => marks(browser), (items) => items.includes('Nora Vance'));
  await useMark(browser, 'Nora Vance', 'contextmenu');
  await eventually(() => page(browser, 'find', 'Esta no es Iris Calloway', null), (hits) => hits.length > 0);
  await choose(browser, 'Esta no es Iris Calloway');
  await eventually(() => browser.execute(() => document.querySelector('[role="menu"]') === null), Boolean);
  // Nora still owns the same range after the dismissal.
  await eventually(async () => {
    await useMark(browser, 'Nora Vance', 'mouseover');
    return browser.execute(() => document.querySelector('.mention-title')?.textContent);
  }, (title) => title === 'Nora Vance');
});

test('mentions-1 and mentions-2 · an outside alias edit refreshes open prose', async (t) => {
  const { browser, space } = await fixture(t);
  await eventually(() => marks(browser), (items) => items.includes('LA VIGÍA'));
  const iris = text(space, IRIS).replace('  - La vigía', '  - La barca');
  writeFileSync(path.join(space, IRIS), iris);
  await eventually(() => marks(browser), (items) => items.includes('la barca') && !items.includes('LA VIGÍA'));
});

test('mentions-6 · an ignore override cannot stage the appearance cache', async (t) => {
  const { browser, space } = await fixture(t, (space) => {
    writeFileSync(path.join(space, '.gitignore'), '!**/.vivarium/*\n');
  });
  const report = await showMentions(browser, 'Nora Vance');
  assert.ok(report.rows.length > 0);
  git(space, 'add', '-A');
  assert.ok(!git(space, 'ls-files').split('\n').some((file) => file.startsWith(INDEX)));
  assert.ok(!existsSync(path.join(space, INDEX)));
});
