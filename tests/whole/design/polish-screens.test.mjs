// A polish pass on the screens (author's report of 2026-12-13): what a screen showed raw, cut off or empty now reads as the
// canvas's rules ask: Markdown is drawn as what it means, the trail keeps its levels, a title is not broken in two, every
// caption of the timeline has something under it, the Cuaderno says where it is, and a folder with no file is still a group.
import assert from 'node:assert/strict';
import { mkdirSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { launchApp } from '../support/app.mjs';
import { sizeViewport } from '../support/design-page.mjs';
import { notebookSpace, openNotebook } from '../support/notebook.mjs';
import { commitAt, WHERE, whereWeAreFile } from '../support/resume.mjs';
import { makeSpace, removeSpace, giveViews } from '../support/space.mjs';
import { timelineSpace } from '../support/timeline.mjs';
import { eventually, openBranch, openWork, expandAll, page, openView } from '../support/ui.mjs';

/** Runs `run` on the app opened on `space`, whatever its appearance, and clears the space after it. */
async function within(space, run, { appearance = 'light', width = 1440 } = {}) {
  let app;
  try {
    app = await launchApp(space, { appearance });
    await sizeViewport(app.browser, width, 900);
    return await run(app.browser);
  } finally {
    await app?.close();
    removeSpace(space);
  }
}

test('polish-1 · «Dónde estamos» draws its bold and italic words, and no mark of Markdown shows', () => {
  const space = makeSpace();
  writeFileSync(path.join(space, WHERE), whereWeAreFile('**Publicado.** El capítulo 5 está *entero*, con la víspera de _Mollie_.\n\nSigue la parte (II): **no la sueltes**.'));
  commitAt(space, 'Where we are', new Date(2026, 11, 9, 20, 0, 0));
  return within(space, async (browser) => {
    await openWork(browser);
    const shown = await eventually(() => browser.execute(() => {
      const section = document.querySelector('vv-resume-section .section');
      if (!section) return null;
      return {
        text: section.innerText,
        strong: [...section.querySelectorAll('strong')].map((item) => item.textContent),
        em: [...section.querySelectorAll('em')].map((item) => item.textContent),
        weight: getComputedStyle(section.querySelector('strong')).fontWeight,
      };
    }), Boolean, { message: 'the section with the text' });
    assert.deepEqual(shown.strong, ['Publicado.', 'no la sueltes']);
    assert.deepEqual(shown.em, ['entero', 'Mollie']);
    assert.ok(Number(shown.weight) >= 600, `bold is bold: ${shown.weight}`);
    assert.doesNotMatch(shown.text, /[*_]/, `no Markdown mark is left: ${shown.text}`);
  });
});

/** E161: a space whose every view of «Vistas» has something to show. */
const withViews = (space) => {
  giveViews(space);
  return space;
};

test('polish-2 · the bar carries «Mapa», «Métricas» and the actions of what is open, no other destination, and its trail keeps all its levels', () => within(withViews(timelineSpace()), async (browser) => {
  await openWork(browser);
  await expandAll(browser);
  await openBranch(browser, 'Parte (II)');
  const bar = () => browser.execute(() => {
    const levels = [...document.querySelectorAll('header .trail .level')].map((level) => [level.textContent.trim(), level.scrollWidth <= level.clientWidth]);
    const names = [...document.querySelectorAll('header ki-button, header button')].map((button) => button.textContent.trim()).filter(Boolean);
    return { levels, names };
  });
  const closed = await bar();
  assert.ok(closed.levels.length >= 3, 'the work and the way to the place are in the trail');
  assert.deepEqual(closed.levels.filter(([text, whole]) => !whole && text === 'Tidewater'), [], 'the work is read whole');
  for (const destination of ['Mapa', 'Métricas']) assert.ok(closed.names.includes(destination), `the bar has «${destination}»`);
  for (const destination of ['Cronología', 'Canon', 'Calendario']) assert.ok(!closed.names.includes(destination), `the bar has no «${destination}»: it is in the lateral`);
  await openView(browser, 'Canon');
  const open = await eventually(bar, (now) => now.levels.some(([text]) => text === 'Canon'), { message: 'the canon in the trail' });
  assert.deepEqual(open.levels.filter(([, whole]) => !whole), [], 'no level of the trail is cut');
}));

test('polish-3 · a title stays whole when the column is narrow: the line under it keeps each word whole', () => within(makeSpace(), async (browser) => {
  await openWork(browser);
  await expandAll(browser);
  await openBranch(browser, 'Parte (II)');
  // Narrow the editor by opening the panel wide: at 1100 the column is the narrowest the window allows.
  await sizeViewport(browser, 1100, 720);
  const heading = await eventually(() => browser.execute(() => {
    const title = document.querySelector('main h1');
    const row = document.querySelector('main .heading .meta');
    if (!title || !row) return null;
    return {
      title: [title.textContent.trim(), Math.round(title.getBoundingClientRect().height)],
      lines: [...row.children].filter((item) => item.getClientRects().length).map((item) => [item.textContent.trim().slice(0, 24), Math.round(item.getBoundingClientRect().height)]),
      line: Math.round(parseFloat(getComputedStyle(title).lineHeight)),
    };
  }), Boolean, { message: 'the heading of the part' });
  assert.equal(heading.title[1], heading.line, `the title is one line: ${JSON.stringify(heading.title)}`);
  for (const [text, height] of heading.lines) assert.ok(height <= 28, `${text} is not broken in two (${height} high)`);
}, { width: 1100 }));

test('polish-4 · every caption of the timeline has something under it, and the Cuaderno says where it is', async () => {
  await within(timelineSpace(), async (browser) => {
    await openWork(browser);
    await openView(browser, 'Cronología');
    await eventually(() => browser.execute(() => document.querySelectorAll('vv-timeline .caption').length), (count) => count >= 3, { message: 'the captions' });
    const empty = await browser.execute(() => ({
      threads: document.querySelectorAll('vv-timeline .vv-thread').length,
      scenes: document.querySelectorAll('vv-timeline .vv-scene-chip').length,
      captions: [...document.querySelectorAll('vv-timeline .caption.scenes, vv-timeline .caption.threads')].map((caption) => caption.className),
      notes: [...document.querySelectorAll('vv-timeline .caption-none')].map((note) => note.textContent.trim()),
    }));
    if (empty.threads === 0) assert.ok(empty.notes.some((note) => note.startsWith('Aún no hay hilos')), `a thread-less timeline says so: ${JSON.stringify(empty)}`);
    if (empty.scenes === 0 && empty.captions.some((name) => name.includes('scenes'))) assert.ok(empty.notes.some((note) => note.startsWith('Aún no hay escenas')), `a scene-less timeline says so: ${JSON.stringify(empty)}`);
  });
  await within(notebookSpace(), async (browser) => {
    await openWork(browser);
    await expandAll(browser);
    await openBranch(browser, 'Parte (II)');
    const document_ = await eventually(() => browser.execute(() => document.querySelector('header .crumb')?.textContent.trim()), (crumb) => Boolean(crumb) && crumb !== 'Cuaderno', { message: 'the part in the trail' });
    await openNotebook(browser);
    assert.notEqual(document_, 'Decisiones');
    await eventually(() => browser.execute(() => [...document.querySelectorAll('header .trail .level')].map((level) => level.textContent.trim())), (levels) => levels.slice(-2).join('/') === 'Cuaderno/Decisiones', { message: 'the Cuaderno and its page in the trail, not the document it came from' });
  });
});

test('polish-5 · a folder with no branch.md is a group of the tree: it unfolds, and nothing is written when it is only looked at', () => {
  const space = makeSpace();
  const folder = path.join(space, 'tidewater/branches/notas-sueltas');
  mkdirSync(folder, { recursive: true });
  writeFileSync(path.join(folder, 'idea.md'), '---\ntype: Branch\nx-vivarium-level: part\nstatus: draft\nx-vivarium-order: 1\n---\n\nUna idea suelta.\n');
  commitAt(space, 'A folder with no branch.md', new Date(2026, 11, 9, 20, 0, 0));
  return within(space, async (browser) => {
    await openWork(browser);
    const rows = await eventually(() => page(browser, 'rows'), (now) => now.some((row) => row.label === 'Grupo'), { message: 'the group in the navigator' });
    const group = rows.findIndex((row) => row.label === 'Grupo');
    assert.notEqual(rows[group].expanded, null, 'it holds branches');
    await page(browser, 'clickRowAt', group);
    const after = await eventually(() => page(browser, 'rows'), (now) => now.find((row) => row.label === 'Grupo')?.expanded === 'true', { message: 'the group unfolded' });
    assert.ok(after.some((row) => row.x > rows[group].x && /Parte/.test(row.label)), 'its branch is inside');
    assert.notEqual((await page(browser, 'editor')).title, 'Grupo', 'there is no text of its own to open');
    assert.equal((await page(browser, 'shownWords', null)).some((word) => /No se ha podido/.test(word)), false, 'nothing failed');
  });
});

test('polish-6 · the comments panel says what puts a comment there when it has none', () => within(makeSpace(), async (browser) => {
  await openWork(browser);
  await expandAll(browser);
  await openBranch(browser, 'Parte (II)');
  await page(browser, 'click', 'Comentarios', 'sidePanel', 0);
  const shown = await eventually(() => browser.execute(() => {
    const panel = document.querySelector('vv-comment-panel');
    const state = panel?.querySelector('vv-comments-nothing .nothing');
    if (!state) return null;
    const heading = state.querySelector('h2');
    return { heading: heading?.textContent.trim(), text: panel.innerText, left: getComputedStyle(state).alignItems, tile: Boolean(state.querySelector('.tile')) };
  }), Boolean, { message: 'the empty state of the comments' });
  // R54 of the design review: the panel's own pattern («Escribes sin IA»): a tile, the title said once, left-aligned.
  assert.equal(shown.heading, 'Tus comentarios aparecerán aquí');
  assert.equal(shown.tile, true);
  assert.equal(shown.left, 'flex-start');
  assert.doesNotMatch(shown.text, /Sin comentarios/);
  assert.match(shown.text, /pulsa «Comentar»/);
}));
