// gdd:docs-7 docs-8 docs-9 docs-10 docs-11 docs-12 docs-13 docs-15 docs-16
// The Escaleta shows its own text on top and, under «La obra, rama a rama», the work's tree in reading order; the words of
// the text that name a branch are links drawn over it. Each test prepares Tidewater with the fixture "fixtures/outline"
// (a published first episode, episode 3 whose part 2 is where the author resumes), starts the debug build, and reads what
// the author sees.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { setTimeout as sleep } from 'node:timers/promises';
import { removeSpace, snapshotDiff, text } from '../support/space.mjs';
import { eventually, page, type } from '../support/ui.mjs';
import { authorFiles, caretAtEnd, chooseEscaleta, FIXTURE_OUTLINE, inOutline, openEscaleta, openEmptyWork, OUTLINE, outlineSpace, readLinks, readOutline, waitForOutline, WORK } from '../support/outline.mjs';

const PART_2 = 'branches/ep3-harvest-festival/ch-05-iris/part-2.md';
const click = (browser, selector, nth = 0) => browser.execute((selector, nth) => {
  const found = document.querySelectorAll(selector)[nth];
  if (!found) throw new Error(`nothing matches ${selector}`);
  found.click();
}, selector, nth);
const outlineOf = async (space, run, options) => {
  try {
    return await inOutline(space, run, options);
  } finally {
    removeSpace(space);
  }
};

test('docs-7 · the Escaleta keeps its text on top, formatted and editable, and shows the work below it, one section for each branch that holds a plan, writing nothing', async () => {
  const space = outlineSpace();
  const before = authorFiles(space);
  await outlineOf(space, async ({ browser }) => {
    await openEscaleta(browser);
    const view = await waitForOutline(browser);
    await sleep(1500);
    assert.equal(snapshotDiff(before, authorFiles(space)), '', 'docs-7: browsing changed a file');
    const prose = await browser.execute(() => {
      const root = document.querySelector('main .vv-prose');
      return {
        editable: root?.getAttribute('contenteditable'),
        headings: [...(root?.querySelectorAll('h2') ?? [])].map((heading) => heading.textContent),
        items: root?.querySelectorAll('ul li').length ?? 0,
        cells: root?.querySelectorAll('table th, table td').length ?? 0,
        raw: root?.innerText.includes('| --- |') || root?.innerText.includes('**') || root?.innerText.includes('## '),
      };
    });
    assert.equal(prose.editable, 'true', 'docs-7: the outline text is not editable');
    assert.deepEqual(prose.headings, ['Cómo leerla', 'Episodio 3'], 'docs-7: the outline text is not formatted');
    assert.equal(prose.items, 2, 'docs-7: the list of "Cómo leerla" is not a list');
    assert.equal(prose.cells, 6, 'docs-7: the table is not a table');
    assert.ok(!prose.raw, 'docs-7: the outline text shows its Markdown marks');
    assert.equal(view.heading, 'La obra, rama a rama', 'docs-7: the heading of the view');
    assert.ok(view.after, 'docs-7: the view is not below the outline text');
    assert.deepEqual(view.sections.map((section) => section.title), ['1 · Primera marea', 'Episodio 3'], 'docs-7: the sections are not the episodes, in reading order');
    assert.deepEqual(view.sections.map((section) => section.kind), ['Episodio', 'Episodio'], 'docs-7: the sections do not say their type');
    assert.deepEqual(view.sections.map((section) => section.status), ['publicado', null], 'docs-7: the sections do not say their status');
    assert.match(view.sections[1].plan, /^El pueblo prepara la fiesta de la cosecha/, 'docs-7: the section does not quote its own plan');
  });
});

test('docs-8 · a row says its title, type, status with its day, who tells it and its words, and only the resume part says «Sigues en»', async () => {
  await outlineOf(outlineSpace(), async ({ browser }) => {
    await openEscaleta(browser);
    const open = (await waitForOutline(browser)).sections[1];
    assert.deepEqual(open.rows.map((row) => row.label), ['Capítulo 5', 'Parte (I)', 'Parte (II)'], 'docs-8: the rows');
    assert.deepEqual(open.rows.map((row) => row.kind), ['Capítulo', 'Parte', 'Parte'], 'docs-8: the types');
    assert.deepEqual(open.rows.map((row) => row.status), ['', 'publicada', 'borrador'], 'docs-8: the statuses');
    assert.deepEqual(open.rows.map((row) => row.indent), [8, 26, 26], 'docs-8: the rows are not indented by what they sit inside');
    assert.ok(open.rows.every((row) => /^\d+ palabras$/.test(row.words)), 'docs-8: the words');
    assert.deepEqual(open.rows.map((row) => row.resume), [false, false, true], 'docs-8: «Sigues en» is not on part 2 alone');
    assert.ok(open.rows.every((row) => !row.pointOfView), 'docs-8: a row without a point of view of its own says who tells it');
    await click(browser, 'vv-outline-section .toggle', 0);
    const first = (await eventually(() => readOutline(browser), (view) => view.sections[0].rows.length > 0, { message: 'docs-8: the first section unfolded' })).sections[0];
    assert.deepEqual(first.rows.map((row) => [row.label, row.kind, row.status, row.pointOfView]), [
      ['Marta', 'Víspera', 'publicada · vie 20 nov', ''],
      ['Capítulo 1', 'Capítulo', 'publicado', 'Nora'],
      ['Parte (I)', 'Parte', 'publicada · sáb 21 nov', ''],
      ['Parte (II)', 'Parte', 'publicada · dom 22 nov', ''],
    ], 'docs-8: the first episode\'s rows');
    assert.ok(first.rows.every((row) => !row.resume), 'docs-8: «Sigues en» is on a published row');
  });
});

test('docs-9 · a row opens its branch and a section\'s title opens the branch\'s own document', async () => {
  await outlineOf(outlineSpace(), async ({ browser }) => {
    await openEscaleta(browser);
    await waitForOutline(browser);
    await click(browser, `vv-outline-row button[data-branch$="part-2.md"]`);
    await eventually(() => page(browser, 'editor'), (editor) => editor.exists && editor.title === 'Parte (II)', { message: 'docs-9: part 2 open' });
    await eventually(() => page(browser, 'shownText', 'editor'), (shown) => shown.includes('El muelle olía a sal'), { message: 'docs-9: the text of part 2' });
    await chooseEscaleta(browser);
    await waitForOutline(browser);
    await click(browser, 'vv-outline-section .title', 1);
    await eventually(() => page(browser, 'editor'), (editor) => editor.exists && editor.title === 'Episodio 3', { message: 'docs-9: episode 3 open' });
    await eventually(() => page(browser, 'shownText', 'editor'), (shown) => shown.includes('El pueblo prepara la fiesta de la cosecha'), { message: 'docs-9: the document of episode 3' });
  });
});

test('docs-10 · a published section starts folded, the one with «Sigues en» starts open, and each folds and unfolds', async () => {
  await outlineOf(outlineSpace(), async ({ browser }) => {
    await openEscaleta(browser);
    const view = await waitForOutline(browser);
    assert.deepEqual(view.sections.map((section) => section.expanded), ['false', 'true'], 'docs-10: how the sections start');
    assert.equal(view.sections[0].rows.length, 0, 'docs-10: the published section shows its rows');
    assert.equal(view.sections[0].status, 'publicado', 'docs-10: the folded section does not say its status');
    await click(browser, 'vv-outline-section .toggle', 0);
    const unfolded = await eventually(() => readOutline(browser), (now) => now.sections[0].rows.length > 0, { message: 'docs-10: the rows of the first section' });
    assert.deepEqual(unfolded.sections[0].rows.map((row) => row.label), ['Marta', 'Capítulo 1', 'Parte (I)', 'Parte (II)'], 'docs-10: the rows of the first section');
    await click(browser, 'vv-outline-section .toggle', 1);
    const folded = await eventually(() => readOutline(browser), (now) => now.sections[1].rows.length === 0, { message: 'docs-10: the second section folded' });
    assert.equal(folded.sections[1].expanded, 'false');
    assert.ok(folded.sections[1].headResume, 'docs-10: a folded section that holds the resume does not say «Sigues en»');
  });
});

test('docs-11 · the words of the outline that name a branch are links to it, drawn over the text and never written into it, and a reference that matches nothing stays plain', async () => {
  const space = outlineSpace();
  const original = readFileSync(FIXTURE_OUTLINE, 'utf8');
  await outlineOf(space, async ({ browser }) => {
    await openEscaleta(browser);
    const links = await eventually(() => readLinks(browser), (found) => found.length >= 5, { message: 'docs-11: the links of the text' });
    assert.deepEqual(links.map((link) => link.text), ['capítulo 5', 'Primera marea', 'Primera marea', 'Episodio 3', 'parte (II) del capítulo 5'], 'docs-11: the words that are links');
    assert.deepEqual(links.map((link) => link.target), [
      'branches/ep3-harvest-festival/ch-05-iris/branch.md',
      'branches/ep1-first-tide/branch.md',
      'branches/ep1-first-tide/branch.md',
      'branches/ep3-harvest-festival/branch.md',
      `branches/ep3-harvest-festival/ch-05-iris/part-2.md`,
    ], 'docs-11: the branches they name');
    assert.ok(links.every((link) => link.label && link.title === null), 'docs-11: a link does not say where it goes, or says it with a native title');
    assert.ok(!links.some((link) => /capítulo 9/.test(link.text)), 'docs-11: a reference to a chapter that is not there is a link');
    assert.equal(await text(space, OUTLINE), original, 'docs-11: showing the links wrote the outline');
    // Typing in the text keeps the links and writes only what the author typed.
    await caretAtEnd(browser);
    await sleep(100);
    await type(browser, ' Fin.', { gap: 40 });
    const saved = await eventually(() => text(space, OUTLINE), (source) => source.includes('Fin.'), { timeout: 6000, message: 'docs-11: the typed text saved' });
    assert.equal(saved, original.replace(/\n$/, ' Fin.\n'), 'docs-11: the saved file holds anything but what the author typed');
    assert.ok(!/\]\(|vv-outline|data-outline/.test(saved), 'docs-11: the links were written into the file');
    await commandClick(browser, 4);
    await eventually(() => page(browser, 'editor'), (editor) => editor.exists && editor.title === 'Parte (II)', { message: 'docs-11: the link opens part 2' });
  });
});

/** A click on the nth link with ⌘ held, as the author makes it. */
const commandClick = (browser, nth) => browser.execute((nth) => {
  const link = document.querySelectorAll('main .vv-prose a.vv-outline-link')[nth];
  link.dispatchEvent(new MouseEvent('click', { bubbles: true, cancelable: true, metaKey: true }));
}, nth);

const WHO_TABLE = '\n| Parte | Quién sale |\n| --- | --- |\n| 5 (II) | Nora e Iris |\n| 6 | Nora y alguien más |\n';
const IRIS = '---\ntype: Character\ntitle: Iris Calloway\nx-vivarium-alias:\n  - Iris\n---\n\nIris espera en el muelle.\n';

test('docs-11 · the names a table row lists («Nora e Iris») are links to those characters, drawn only in the cells and never written, and ⌘-click opens the root', async () => {
  const original = readFileSync(FIXTURE_OUTLINE, 'utf8');
  const space = outlineSpace({ extra: { 'outline.md': original + WHO_TABLE, 'roots/characters/iris-calloway.md': IRIS } });
  await outlineOf(space, async ({ browser }) => {
    await openEscaleta(browser);
    const people = await eventually(() => readLinks(browser), (found) => found.filter((link) => link.kind === 'root').length >= 2, { message: 'docs-11: the people of the table' });
    const roots = people.filter((link) => link.kind === 'root');
    assert.deepEqual(roots.map((link) => [link.text, link.target]), [['Nora', 'roots/characters/nora.md'], ['Iris', 'roots/characters/iris-calloway.md']], 'docs-11: Nora e Iris; a cell that holds anything else («Nora y alguien más») links nothing');
    assert.ok(people.filter((link) => link.kind === 'branch').length >= 5, 'docs-11: the branches are still linked');
    assert.equal(await text(space, OUTLINE), original + WHO_TABLE, 'docs-11: drawing the people wrote the outline');
    const at = (await readLinks(browser)).findIndex((link) => link.target === 'roots/characters/iris-calloway.md');
    await commandClick(browser, at);
    await eventually(() => browser.execute(() => document.querySelector('vv-root-head, vv-root-pane') && (document.querySelector('main h1')?.textContent.trim() ?? '')), (title) => title === 'Iris Calloway', { message: 'docs-11: the link opens the root' });
  });
});

test('docs-15 · a plain click on a link places the caret and keeps editing in place, the pointer over it says «⌘ clic para abrir…», and the caret inside it offers «Abrir»', async () => {
  const space = outlineSpace();
  await outlineOf(space, async ({ browser }) => {
    await openEscaleta(browser);
    await eventually(() => readLinks(browser), (found) => found.length >= 5, { message: 'docs-15: the links of the text' });
    const link = await browser.$('main .vv-prose a.vv-outline-link');
    await browser.execute(() => document.querySelector('main .vv-prose a.vv-outline-link').dispatchEvent(new MouseEvent('mouseover', { bubbles: true })));
    const tip = await eventually(() => browser.execute(() => document.querySelector('vv-outline-hint ki-tooltip')?.label ?? null), Boolean, { message: 'docs-15: the tooltip over a link' });
    assert.equal(tip, '⌘ clic para abrir Capítulo 5', 'docs-15: what the tooltip says');
    await link.click();
    await sleep(300);
    assert.equal((await page(browser, 'editor')).title, 'Escaleta', 'docs-15: a plain click left the Escaleta');
    const asked = await eventually(() => browser.execute(() => document.querySelector('vv-outline-hint ki-icon-button')?.label ?? null), Boolean, { message: 'docs-15: the affordance «Abrir» while the caret is in the link' });
    assert.equal(asked, 'Abrir Capítulo 5', 'docs-15: the affordance');
    await type(browser, 'X', { gap: 40 });
    const saved = await eventually(() => text(space, OUTLINE), (source) => source.includes('X'), { timeout: 6000, message: 'docs-15: the typed letter saved' });
    assert.equal(saved.replace('X', ''), readFileSync(FIXTURE_OUTLINE, 'utf8'), 'docs-15: anything but the typed letter changed');
  });
});

test('docs-16 · ⌘-click on a link opens its branch, and so does the «Abrir» button of the caret inside it', async () => {
  await outlineOf(outlineSpace(), async ({ browser }) => {
    await openEscaleta(browser);
    await eventually(() => readLinks(browser), (found) => found.length >= 5, { message: 'docs-16: the links of the text' });
    await commandClick(browser, 3);
    await eventually(() => page(browser, 'editor'), (editor) => editor.exists && editor.title === 'Episodio 3', { message: 'docs-16: ⌘-click opens episode 3' });
    await chooseEscaleta(browser);
    const link = await browser.$('main .vv-prose a.vv-outline-link');
    await link.click();
    await eventually(() => browser.execute(() => document.querySelector('vv-outline-hint ki-icon-button') !== null), Boolean, { message: 'docs-16: the affordance' });
    await browser.execute(() => document.querySelector('vv-outline-hint ki-icon-button').click());
    await eventually(() => page(browser, 'editor'), (editor) => editor.exists && editor.title === 'Capítulo 5', { message: 'docs-16: «Abrir» opens chapter 5' });
  });
});

test('docs-12 · a work with no branch yet says what will appear and how to add branches', async () => {
  const space = outlineSpace({ branches: false });
  await outlineOf(space, async ({ browser }) => {
    await openEmptyWork(browser);
    await chooseEscaleta(browser);
    const view = await waitForOutline(browser, { none: true });
    assert.equal(view.heading, 'La obra, rama a rama');
    assert.match(view.empty, /Aún no hay ramas/, 'docs-12: the empty view');
    assert.match(view.empty, /orden en que se leen/, 'docs-12: what will appear');
    assert.match(view.empty, /«\+» junto a «Ramas»/, 'docs-12: how to add branches');
    assert.deepEqual(view.sections, [], 'docs-12: sections in a work with no branch');
  });
});

test('docs-13 · a work of texts with no plan, type or point of view shows one section of rows and no column it does not use', async () => {
  const poem = (order, title, body) => `---\ntype: Branch\nstatus: draft\nx-vivarium-order: ${order}\ntitle: "${title}"\n---\n\n${body}\n`;
  const space = outlineSpace({ branches: false, extra: { 'branches/marea.md': poem(1, 'Marea', 'Sal y luz.'), 'branches/faro.md': poem(2, 'Faro', 'Una vez, y otra más.') } });
  await outlineOf(space, async ({ browser }) => {
    await openEscaleta(browser);
    const view = await waitForOutline(browser);
    assert.equal(view.sections.length, 1, 'docs-13: the texts are not one section');
    const [section] = view.sections;
    assert.equal(section.title, null, 'docs-13: a section with no branch has a title');
    assert.equal(section.plan, null);
    assert.deepEqual(section.rows.map((row) => row.label), ['Marea', 'Faro'], 'docs-13: the rows');
    assert.deepEqual(section.rows.map((row) => row.words), ['3 palabras', '5 palabras'], 'docs-13: the words of the rows');
    assert.ok(section.rows.every((row) => row.kind === null && row.pointOfView === null), 'docs-13: a row shows a type or a point of view that its kit does not have');
  });
});
