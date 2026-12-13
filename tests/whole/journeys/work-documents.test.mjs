// gdd:docs-1 — The navigator lists, above its tabs, the work's documents that exist, as drawn.
// gdd:docs-2 — A work without any of them shows no section and takes no space.
// gdd:docs-5 — The foot of the navigator opens the voice and the settings.
// gdd:docs-6 — The title bar's buttons hide and show the navigator and the panel.
// gdd:docs-3 — Choosing a document opens it in the editor, editable and saved like a branch; "where-we-are.md" keeps the
// resume's rules.
//
// Each test prepares the work with the documents its scenario names, starts the debug build, opens the work from the
// library, and reads the navigator, the editor and the files of the space.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { setTimeout as sleep } from 'node:timers/promises';
import { removeSpace, snapshot, snapshotDiff, splitBranch, text } from '../support/space.mjs';
import { eventually, openWork, page, showsPhrase, type } from '../support/ui.mjs';
import { chooseWork, launchAt, readResume, resumePage, waitForOffer, waitForSection } from '../support/resume.mjs';
import { CHAPTER_5 } from '../support/paths.mjs';
import { DOCUMENTS, TONE, TONE_TEXT, WHERE_TEXT, WORK, sectionInApp, spaceWith } from '../support/work-documents.mjs';

const NAMES = DOCUMENTS.map((document) => document.name);
// Corrected for the owner's decision of 2026-12-12 (notebook-1): the Cuaderno is the last of the fixed documents, whichever files exist.
const WITH_NOTEBOOK = [...NAMES, 'Cuaderno'];
const NOW = new Date(2026, 11, 9, 22, 30, 0);

test('docs-1 · the navigator lists, above its tabs, the documents that exist (Semilla, Tono, Dónde estamos) in order, and no Escaleta, with the tabs 12 points below the last row', async () => {
  const space = spaceWith(['zeed.md', 'tone.md', 'where-we-are.md']);
  const app = await launchAt(space, NOW);
  try {
    const { browser } = app;
    await openWork(browser);
    const section = await eventually(() => sectionInApp(browser, WITH_NOTEBOOK), (now) => now?.heading && now.rows.length > 0, { message: 'docs-1: the navigator showing its section "Árbol"' });
    assert.equal(section.heading.text, 'Árbol', 'docs-1: the section is not headed "Árbol"');
    assert.deepEqual(section.rows.map((row) => row.name), ['Semilla', 'Tono', 'Dónde estamos', 'Cuaderno'], 'docs-1: the rows are not the documents that exist, in order');
    assert.ok(section.heading.top < section.rows[0].top, 'docs-1: the heading is not above the rows');
    assert.ok(section.rows[section.rows.length - 1].bottom <= section.tabTop, 'docs-1: the tabs are not below the last row');
    assert.ok(Math.abs(section.tabsTop - section.rows[section.rows.length - 1].bottom - 12) <= 1, `docs-1: the tabs start ${section.tabsTop - section.rows[section.rows.length - 1].bottom} points below the last row, as the drawing has 12`);
    const words = await page(browser, 'shownWords', 'navigator');
    assert.ok(!showsPhrase(words, 'Escaleta'), 'docs-1: the navigator shows "Escaleta" although the work has no "outline.md"');
    assert.ok(showsPhrase(words, 'Ramas') && showsPhrase(words, 'Raíces'), 'docs-1: the tabs "Ramas" and "Raíces" are not shown');
    const view = await waitForOffer(browser, null, { message: 'docs-1: the offer to follow part 2' });
    assert.deepEqual(view.marked.map((row) => row.label), ['Parte (II)'], 'docs-1: the navigator marks a row of the section, or not part 2');
    assert.ok(section.rows.every((row) => !row.current), 'docs-1: a row of the section is marked');
  } finally {
    await app.close();
    removeSpace(space);
  }
});

test('docs-2 · a work without any of the documents shows the "Árbol" section with only the Cuaderno', async () => {
  const space = spaceWith([]);
  const app = await launchAt(space, NOW);
  try {
    const { browser } = app;
    await openWork(browser);
    const section = await eventually(() => sectionInApp(browser, WITH_NOTEBOOK), (now) => now && now.tabsTop !== null, { message: 'docs-2: the navigator showing its tabs' });
    assert.equal(section.heading?.text, 'Árbol', 'docs-2: the navigator does not show the heading "Árbol"');
    assert.deepEqual(section.rows.map((row) => row.name), ['Cuaderno'], 'docs-2: the navigator shows a row of the documents');
    const words = await page(browser, 'shownWords', 'navigator');
    for (const name of NAMES) assert.ok(!showsPhrase(words, name), `docs-2: the navigator shows "${name}"`);
  } finally {
    await app.close();
    removeSpace(space);
  }
});

const clickDocument = async (browser, name) => {
  await page(browser, 'click', name, 'navigator');
  return eventually(() => page(browser, 'editor'), (editor) => editor.exists && editor.title === name, { message: `docs-3: the editor showing "${name}"` });
};

const savedAt = (space, file, includes) =>
  eventually(() => text(space, file), (source) => source.includes(includes), { timeout: 6000, message: `docs-5: ${file} holding "${includes}"` });

const savedFile = (space, file, includes) =>
  eventually(() => text(space, `${WORK}/${file}`), (source) => source.includes(includes), { timeout: 6000, message: `docs-3: ${file} holding "${includes}"` });

test('docs-3 · choosing Tono opens tone.md under its name without its front matter, typing saves it like a branch with the front matter unchanged, and an edited "Dónde estamos" reads "editado hoy" at the next opening', async () => {
  const space = spaceWith(['tone.md', 'where-we-are.md']);
  const frontMatter = splitBranch(Buffer.from(TONE)).frontMatter;
  const before = snapshot(space);
  const today = new Date();
  let app = await launchAt(space, today);
  try {
    const { browser } = app;
    await openWork(browser);
    await eventually(() => readResume(browser, null), (view) => view.offers.length > 0, { message: 'docs-3: the offer "Seguir en…" at the start' });
    const shown = await clickDocument(browser, 'Tono');
    assert.deepEqual(shown.blocks.map((block) => block.text), [TONE_TEXT], 'docs-3: the editor shows more or less than the paragraph of tone.md');
    assert.ok(!shown.text.includes('type:') && !shown.text.includes('---'), 'docs-3: the editor shows the front matter of tone.md');
    assert.ok(shown.blocks.every((block) => block.editable), 'docs-3: the paragraph of tone.md is not editable');
    const view = await readResume(browser, null);
    assert.deepEqual(view.marked.map((row) => row.label), ['Tono'], `docs-3: the navigator marks ${JSON.stringify(view.marked.map((row) => row.label))}`);
    assert.deepEqual(view.offers, [], 'docs-3: the offer "Seguir en…" is still shown');
    assert.deepEqual(view.headings.filter((hit) => hit.inMain), [], 'docs-3: the "Dónde estamos" section of the resume is still shown');
    assert.ok((await page(browser, 'regionExists', 'panel')), 'docs-3: the panel is not shown beside a document');

    await page(browser, 'caret', -1, 'end');
    await sleep(100);
    await type(browser, ' Voz de Nora.', { gap: 40 });
    const saved = await savedFile(space, 'tone.md', 'Voz de Nora.');
    assert.equal(splitBranch(Buffer.from(saved)).frontMatter, frontMatter, 'docs-3: the front matter of tone.md changed');
    assert.equal(splitBranch(Buffer.from(saved)).body.trim(), `${TONE_TEXT} Voz de Nora.`, 'docs-3: tone.md does not hold the typed text after its paragraph');
    const changed = snapshotDiff(before, snapshot(space)).split('\n').filter((line) => line && !/\.vivarium\//.test(line));
    assert.deepEqual(changed, [`changed ${WORK}/tone.md`], `docs-3: files other than tone.md changed: ${changed.join(' | ')}`);

    await clickDocument(browser, 'Dónde estamos');
    await page(browser, 'caret', -1, 'end');
    await sleep(100);
    await type(browser, ' Iris duda.', { gap: 40 });
    await savedFile(space, 'where-we-are.md', 'Iris duda.');
  } finally {
    await app.close();
  }
  app = await launchAt(space, new Date());
  try {
    const { browser } = app;
    await chooseWork(browser);
    const view = await waitForSection(browser, `${WHERE_TEXT} Iris duda.`, { message: 'docs-3: "Dónde estamos" with the edited text at the next opening' });
    assert.deepEqual(view.days.filter((hit) => hit.inMain).map((hit) => hit.text.replace(/^·\s*/, '')), ['editado hoy'], 'docs-3: "Dónde estamos" does not read "editado hoy"');
    assert.equal(view.paragraphs.filter((hit) => hit.inMain).length, 1, 'docs-3: the section does not show the edited text once');
    assert.equal(await resumePage(browser, 'marked').then((rows) => rows.length), 1, 'docs-3: the navigator marks more than the part to follow');
  } finally {
    await app.close();
    removeSpace(space);
  }
});

test('docs-5 · the foot of the navigator shows the author space and the rows "Tu voz" and "Ajustes" and no "Guía de práctica"; "Tu voz" saves what was just typed, opens the voice, and going back returns to part 2 as it was', async () => {
  const space = spaceWith([]);
  const part2 = `${CHAPTER_5}/part-2.md`;
  const app = await launchAt(space, NOW);
  try {
    const { browser } = app;
    await openWork(browser);
    await waitForOffer(browser, null, { message: 'docs-5: part 2 open below the offer' });
    const foot = await eventually(() => page(browser, 'shownWords', 'navigator'), (words) => showsPhrase(words, 'Tu voz'), { message: 'docs-5: the navigator showing "Tu voz"' });
    assert.ok(showsPhrase(foot, 'Ajustes'), 'docs-5: the foot does not show "Ajustes"');
    // Corrected for the owner's decision of 2026-12-11 (every feature the canvas draws is in the first version): the guide has its
    // screen now (practice-guide-1), so the foot shows "Guía de práctica" between "Tu voz" and "Ajustes".
    assert.ok(showsPhrase(foot, 'Guía de práctica'), 'docs-5: the foot shows "Guía de práctica", as Navegador draws it');
    await page(browser, 'caret', -1, 'end');
    await sleep(100);
    await type(browser, ' Ya.', { gap: 20 });
    await page(browser, 'click', 'Tu voz', 'navigator');
    await eventually(() => page(browser, 'shownWords', null), (words) => showsPhrase(words, 'Pulir mi voz'), { message: 'docs-5: the voice screen' });
    await savedAt(space, part2, ' Ya.');
    await page(browser, 'click', 'Volver a la biblioteca', null);
    await eventually(() => page(browser, 'editor'), (editor) => editor.exists && editor.title === 'Parte (II)' && editor.text.includes('Ya.'), { message: 'docs-5: part 2 back in the editor with its text' });
  } finally {
    await app.close();
    removeSpace(space);
  }
});

test('docs-6 · the buttons of the title bar hide and show the navigator and the panel, and the choice is kept while the work is open', async () => {
  const space = spaceWith(['tone.md']);
  const app = await launchAt(space, NOW);
  try {
    const { browser } = app;
    await openWork(browser);
    await waitForOffer(browser, null, { message: 'docs-6: part 2 open below the offer' });
    const width = async (name) => (await page(browser, 'regionBox', name))?.right - (await page(browser, 'regionBox', name))?.left;
    const shownRegion = (name) => page(browser, 'regionExists', name);
    const editorWidth = await width('editor');
    assert.ok((await shownRegion('navigator')) && (await shownRegion('panel')), 'docs-6: the navigator and the panel are not shown at the start');
    await page(browser, 'click', 'Mostrar u ocultar el navegador', 'titleBar');
    await eventually(() => shownRegion('navigator'), (shown) => shown === false, { message: 'docs-6: the navigator hidden' });
    assert.ok(await shownRegion('panel'), 'docs-6: hiding the navigator hid the panel');
    await page(browser, 'click', 'Mostrar u ocultar el panel', 'titleBar');
    await eventually(() => shownRegion('panel'), (shown) => shown === false, { message: 'docs-6: the panel hidden' });
    assert.ok((await width('editor')) > editorWidth + 500, 'docs-6: the editor did not take the room of the navigator and the panel');
    await page(browser, 'click', 'Mostrar u ocultar el navegador', 'titleBar');
    await eventually(() => shownRegion('navigator'), (shown) => shown === true, { message: 'docs-6: the navigator shown again' });
    await page(browser, 'click', 'Tono', 'navigator');
    await eventually(() => page(browser, 'editor'), (editor) => editor.title === 'Tono', { message: 'docs-6: the document Tono open' });
    assert.equal(await shownRegion('panel'), false, 'docs-6: choosing a document showed the panel again');
    await page(browser, 'click', 'Mostrar u ocultar el panel', 'titleBar');
    await eventually(() => shownRegion('panel'), (shown) => shown === true, { message: 'docs-6: the panel shown again' });
  } finally {
    await app.close();
    removeSpace(space);
  }
});
