// gdd:docs-1 — The lateral lists the work's documents that exist in the mode each belongs to (Semilla and Tono in Raíces, Dónde
// estamos in Cuaderno), and Escaleta heads Ramas when the work has one.
// gdd:docs-2 — A work without any of them shows no group for them and takes no space.
// gdd:docs-5 — The menu of the author space at the foot of the lateral opens the voice, the guide and the settings.
// gdd:docs-6 — The title bar's buttons hide and show the lateral and the panel.
// gdd:docs-3 — Choosing a document opens it in the editor, editable and saved like a branch; "where-we-are.md" keeps the
// resume's rules.
//
// Each test prepares the work with the documents its scenario names, starts the debug build, opens the work from the
// library, and reads the navigator, the editor and the files of the space.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { setTimeout as sleep } from 'node:timers/promises';
import { removeSpace, snapshot, snapshotDiff, splitBranch, text } from '../support/space.mjs';
import { eventually, openWork, page, showsPhrase, togglePanel, type } from '../support/ui.mjs';
import { chooseWork, launchAt, readResume, resumePage, waitForOffer, waitForSection } from '../support/resume.mjs';
import { CHAPTER_5 } from '../support/paths.mjs';
import { DOCUMENTS, TONE, TONE_TEXT, WHERE_TEXT, WORK, spaceWith } from '../support/work-documents.mjs';
import { showText } from '../support/document-views.mjs';

const NAMES = DOCUMENTS.map((document) => document.name);
const NOW = new Date(2026, 11, 9, 22, 30, 0);

/** The words the lateral shows in a mode, after choosing it. */
async function inMode(browser, mode) {
  await page(browser, 'click', mode, 'navigator');
  await sleep(200);
  return page(browser, 'shownWords', 'navigator');
}

test('docs-1 · the lateral lists the documents that exist where they belong: Semilla and Tono in Raíces, Dónde estamos in Cuaderno, and no Escaleta when there is none', async () => {
  const space = spaceWith(['zeed.md', 'tone.md', 'where-we-are.md']);
  const app = await launchAt(space, NOW);
  try {
    const { browser } = app;
    await openWork(browser);
    await eventually(() => page(browser, 'shownWords', 'navigator'), (words) => showsPhrase(words, 'Ramas') && showsPhrase(words, 'Raíces') && showsPhrase(words, 'Cuaderno'), { message: 'docs-1: the three modes of the lateral' });
    const branches = await page(browser, 'shownWords', 'navigator');
    for (const name of [...NAMES, 'Árbol']) assert.ok(!showsPhrase(branches, name), `docs-1: Ramas shows "${name}" above the tree`);
    const roots = await inMode(browser, 'Raíces');
    for (const name of ['La obra', 'Semilla', 'Tono', 'Vistas', 'Mapa', 'Fuente de la verdad']) assert.ok(showsPhrase(roots, name), `docs-1: Raíces does not show "${name}"`);
    assert.ok(!showsPhrase(roots, 'Dónde estamos'), 'docs-1: Raíces shows "Dónde estamos"');
    const notebook = await inMode(browser, 'Cuaderno');
    for (const name of ['Dónde estamos', 'Decisiones', 'Revisiones', 'Entregas', 'Métricas']) assert.ok(showsPhrase(notebook, name), `docs-1: Cuaderno does not show "${name}"`);
    assert.ok(!showsPhrase(notebook, 'Semilla') && !showsPhrase(notebook, 'Tono'), 'docs-1: Cuaderno shows Semilla or Tono');
    await page(browser, 'click', 'Ramas', 'navigator');
    assert.ok(!showsPhrase(await page(browser, 'shownWords', 'navigator'), 'Escaleta'), 'docs-1: the lateral shows "Escaleta" although the work has no "outline.md"');
    const view = await waitForOffer(browser, null, { message: 'docs-1: the offer to follow part 2' });
    assert.deepEqual(view.marked.filter((row) => row.label === 'Parte (II)').map((row) => row.label), ['Parte (II)'], 'docs-1: the lateral marks a row of the tree, or not part 2');
  } finally {
    await app.close();
    removeSpace(space);
  }
});

test('docs-2 · a work without any of the documents shows no group for them: Raíces has no «La obra» and Cuaderno has no «Dónde estamos»', async () => {
  const space = spaceWith([]);
  const app = await launchAt(space, NOW);
  try {
    const { browser } = app;
    await openWork(browser);
    await eventually(() => page(browser, 'shownWords', 'navigator'), (words) => showsPhrase(words, 'Cuaderno'), { message: 'docs-2: the lateral' });
    const roots = await inMode(browser, 'Raíces');
    for (const name of ['La obra', ...NAMES]) assert.ok(!showsPhrase(roots, name), `docs-2: Raíces shows "${name}"`);
    const notebook = await inMode(browser, 'Cuaderno');
    assert.ok(!showsPhrase(notebook, 'Dónde estamos') && showsPhrase(notebook, 'Decisiones'), 'docs-2: Cuaderno shows a document that does not exist, or no Decisiones');
  } finally {
    await app.close();
    removeSpace(space);
  }
});

const clickDocument = async (browser, name) => {
  await page(browser, 'click', name === 'Dónde estamos' ? 'Cuaderno' : 'Raíces', 'navigator');
  await sleep(200);
  await page(browser, 'click', name, 'navigator');
  // P19: a document of the work opens in its Vista; docs-3 edits its text, which «Texto» shows once the document is the one open.
  // Dónde estamos draws its own head in the Vista (DocDonde), so the document is known by the title bar's trail, not by a heading.
  await eventually(() => page(browser, 'shownText', 'titleBar'), (trail) => (trail ?? '').includes(name), { message: `docs-3: "${name}" open` });
  await showText(browser);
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
    assert.deepEqual(view.marked.map((row) => row.label).filter((label) => label !== 'Raíces'), ['Tono'], `docs-3: the navigator marks ${JSON.stringify(view.marked.map((row) => row.label))}`);
    assert.deepEqual(view.offers, [], 'docs-3: the offer "Seguir en…" is still shown');
    assert.deepEqual(view.headings.filter((hit) => hit.inMain), [], 'docs-3: the "Dónde estamos" section of the resume is still shown');
    assert.equal(await page(browser, 'regionExists', 'panel'), false, 'docs-3: the panel opens folded beside a document (PropDocumento)');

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
    assert.equal(await resumePage(browser, 'marked').then((rows) => rows.filter((row) => row.label === 'Parte (II)').length), 1, 'docs-3: the navigator marks more than the part to follow');
  } finally {
    await app.close();
    removeSpace(space);
  }
});

test('docs-5 · the author space menu at the foot of the lateral offers the library, "Tu voz", "Guía de práctica" and "Ajustes"; "Tu voz" saves what was just typed, opens the voice, and going back returns to part 2 as it was', async () => {
  const space = spaceWith([]);
  const part2 = `${CHAPTER_5}/part-2.md`;
  const app = await launchAt(space, NOW);
  try {
    const { browser } = app;
    await openWork(browser);
    await waitForOffer(browser, null, { message: 'docs-5: part 2 open below the offer' });
    await eventually(() => browser.execute(() => Boolean(document.querySelector('#space-menu'))), Boolean, { message: 'docs-5: the author space menu at the foot' });
    await browser.execute(() => document.querySelector('#space-menu').click());
    const menu = await eventually(() => page(browser, 'shownWords', null), (words) => showsPhrase(words, 'Tu voz'), { message: 'docs-5: the menu showing "Tu voz"' });
    for (const entry of ['Biblioteca', 'Guía de práctica', 'Ajustes']) assert.ok(showsPhrase(menu, entry), `docs-5: the menu does not show "${entry}"`);
    await browser.execute(() => document.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true })));
    await page(browser, 'caret', -1, 'end');
    await sleep(100);
    await type(browser, ' Ya.', { gap: 20 });
    await browser.execute(() => document.querySelector('#space-menu').click());
    await page(browser, 'click', 'Tu voz', null);
    // R37 of the design review: «Pulir mi voz» lives in Ajustes › Voz only, so the voice screen is known by its own words.
    await eventually(() => page(browser, 'shownWords', null), (words) => showsPhrase(words, 'Voz actual'), { message: 'docs-5: the voice screen' });
    await savedAt(space, part2, ' Ya.');
    await page(browser, 'click', 'Atrás', 'titleBar');
    await eventually(() => page(browser, 'editor'), (editor) => editor.exists && editor.title === 'Parte (II)' && editor.text.includes('Ya.'), { message: 'docs-5: part 2 back in the editor with its text' });
  } finally {
    await app.close();
    removeSpace(space);
  }
});

test('docs-6 · the buttons of the title bar hide and show the lateral and the panel, and the choice is kept while the work is open', async () => {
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
    await page(browser, 'click', 'Mostrar u ocultar el lateral (⌃⌘S)', 'titleBar');
    await eventually(() => shownRegion('navigator'), (shown) => shown === false, { message: 'docs-6: the navigator hidden' });
    assert.ok(await shownRegion('panel'), 'docs-6: hiding the navigator hid the panel');
    await togglePanel(browser);
    await eventually(() => shownRegion('panel'), (shown) => shown === false, { message: 'docs-6: the panel hidden' });
    assert.ok((await width('editor')) > editorWidth + 500, 'docs-6: the editor did not take the room of the navigator and the panel');
    await page(browser, 'click', 'Mostrar u ocultar el lateral (⌃⌘S)', 'titleBar');
    await eventually(() => shownRegion('navigator'), (shown) => shown === true, { message: 'docs-6: the navigator shown again' });
    await page(browser, 'click', 'Raíces', 'navigator');
    await sleep(200);
    await page(browser, 'click', 'Tono', 'navigator');
    // The Tono's Vista draws its own head (DocTono, tone-view-1): the document is open once its Vista is on screen.
    await eventually(() => browser.execute(() => Boolean(document.querySelector('vv-doc-tone-view'))), Boolean, { message: 'docs-6: the document Tono open' });
    assert.equal(await shownRegion('panel'), false, 'docs-6: choosing a document showed the panel again');
    await togglePanel(browser);
    await eventually(() => shownRegion('panel'), (shown) => shown === true, { message: 'docs-6: the panel shown again' });
  } finally {
    await app.close();
    removeSpace(space);
  }
});
