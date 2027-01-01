// gdd:canon-1 canon-2 canon-3 canon-4 canon-5 canon-6 canon-9 canon-versions-1
import assert from 'node:assert/strict';
import { readFileSync, renameSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import {
  chooseFile, DOCUMENT, documents, fillField, hits, inCanon, lines, openCanon, press, transcript,
} from '../support/canon.mjs';
import { openRoot } from '../support/roots.mjs';
import { snapshot, snapshotDiff, text } from '../support/space.mjs';
import { sizeViewport } from '../support/design-page.mjs';
import { eventually, page } from '../support/ui.mjs';

const authorFiles = (space) => Object.fromEntries(Object.entries(snapshot(space)).filter(([file]) => !file.includes('/.vivarium/')));

// E163 moved what is added to material/: the transcripts already in canon/ stay, and a new one is a thing of the material.
test('canon-1 · E163 · a transcript is added as material, the original is kept as it came and nothing else changes', () => inCanon(async (browser, space) => {
  await openCanon(browser);
  const before = authorFiles(space);
  await chooseFile(browser, 'Cena en el faro.html', transcript(), 'text/html');
  await eventually(() => documents(browser), (names) => names.length === 2, { message: 'the added transcript' });
  const added = snapshotDiff(before, authorFiles(space)).split('\n').filter((line) => !line.endsWith('/'));
  const document = added.map((line) => line.match(/^added (tidewater\/material\/[0-9-]+\.md)$/)?.[1]).find(Boolean);
  assert.ok(document, added.join('\n'));
  const original = document.replace(/\.md$/, '.assets/') + path.basename(document, '.md') + '.html';
  assert.deepEqual(added.map((line) => line.replace('added ', '')).sort(), [original, document].sort(), 'only the thing and its file are new');
  assert.deepEqual(readFileSync(path.join(space, original)), transcript());
  const made = text(space, document);
  assert.match(made, /^type: Material$/m);
  assert.match(made, /\*\*NORA\*\*: Te dejé la llave en el muelle\. \^l0001/);
  assert.match(made, /\*\*IRIS\*\* → \*\*NORA\*\*: ¿Qué llave\? Yo no he visto ninguna\. \^l0002/);
  assert.match(made, /^La marea subía despacio y nadie contestó\. \^l0003$/m);
  const shown = await eventually(() => lines(browser), (rows) => rows.length === 5, { message: 'the added lines' });
  assert.equal(shown[2].who, '¿Quién?');
}));

/** The one search field asks when the author presses Enter in it (PropCanon draws no «Buscar» button). */
const search = (browser) => browser.execute(() => document.querySelector('vv-canon-finder ki-input').dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', bubbles: true })));
/** Takes every filter off, with the small button at the end of the field. */
const clearSearch = (browser) => browser.execute(() => [...document.querySelectorAll('vv-canon-finder ki-icon-button')].find((button) => button.label === 'Quitar filtros').click());

test('canon-2 · the author asks who said what to whom and where, and each answer says where it is', () => inCanon(async (browser) => {
  await openCanon(browser);
  await fillField(browser, 'Qué dice', 'habla:iris a:NORA');
  await search(browser);
  await eventually(() => hits(browser), (found) => found.length === 1, { message: 'the line Iris says to Nora' });
  const [hit] = await hits(browser);
  assert.equal(hit.who, 'IRIS → NORA');
  assert.match(hit.said, /Qué llave/);
  assert.equal(hit.where, 'La noche de las luces · Episodio 1');
  await clearSearch(browser);
  await fillField(browser, 'Qué dice', 'en:«seccion 2» BARCA');
  await search(browser);
  await eventually(() => hits(browser), (found) => found.length === 1 && found[0].where.endsWith('Sección 2'), { message: 'the line in the second section' });
  await press(browser, 'Abrir en el documento');
  await eventually(() => lines(browser), (shown) => shown.length === 5, { message: 'the document with its lines' });
}));

test('canon-3 · correcting who speaks a line changes only that line', () => inCanon(async (browser, space) => {
  await openCanon(browser);
  await eventually(() => lines(browser), (shown) => shown.length === 5, { message: 'the open document' });
  const before = text(space, DOCUMENT);
  // Each line takes the keyboard: a screen reader is told what it is and which one is chosen.
  await browser.execute(() => document.querySelector('vv-canon-reader .line').click());
  await eventually(() => browser.execute(() => [...document.querySelectorAll('vv-canon-reader .line')].slice(0, 2).map((line) => [line.getAttribute('role'), line.getAttribute('aria-label'), line.getAttribute('aria-current')])),
    (lines) => JSON.stringify(lines) === JSON.stringify([['group', 'Línea 0001', 'true'], ['group', 'Línea 0002', null]]), { message: 'the lines named, the first one current' });
  await browser.execute(() => [...document.querySelectorAll('vv-canon-reader .row')][2].querySelector('ki-button').shadowRoot.querySelector('button').click());
  await fillField(browser, 'Quién habla', 'Narradora');
  await fillField(browser, 'A quién habla', 'Iris');
  await press(browser, 'Guardar');
  await eventually(() => lines(browser), (shown) => shown[2].who === 'Narradora → Iris', { message: 'the corrected line' });
  const after = text(space, DOCUMENT);
  const changed = before.split('\n').flatMap((line, at) => (line === after.split('\n')[at] ? [] : [at]));
  assert.equal(changed.length, 1);
  assert.match(after, /^\*\*Narradora\*\* → \*\*Iris\*\*: La marea subía despacio y nadie contestó\. \^l0003$/m);
}));

test('canon-4 · the AI proposes who speaks the lines nobody marks and the author confirms one and leaves one aside', () => inCanon(async (browser, space, claude) => {
  await openCanon(browser);
  const before = text(space, DOCUMENT);
  await press(browser, 'Atribuir con la IA');
  await eventually(() => lines(browser), (shown) => shown[2]?.proposal?.includes('La IA propone: Narradora'), { message: 'the proposal beside its line', timeout: 30_000 });
  assert.equal(text(space, DOCUMENT), before, 'a proposal writes nothing in the document');
  assert.equal((await lines(browser)).filter((line) => line.proposal).length, 1, 'the line the document does not have is not kept');
  assert.equal(JSON.parse(claude.read('canon-read')).length, 5);
  await press(browser, 'Confirmar');
  await eventually(() => lines(browser), (shown) => shown[2].who === 'Narradora' && !shown[2].proposal, { message: 'the confirmed line' });
  assert.match(text(space, DOCUMENT), /^\*\*Narradora\*\*: La marea subía despacio y nadie contestó\. \^l0003$/m);
}, { review: 'canon-attribute' }));

test('canon-5 · a root links to its canon lines and the link opens Canon with them', () => inCanon(async (browser) => {
  await page(browser, 'click', 'Raíces', 'navigator');
  await eventually(() => page(browser, 'find', 'Nora Vance', 'navigator'), (found) => found.length > 0, { message: 'the roots' });
  await openRoot(browser, 'Nora Vance');
  await eventually(() => browser.execute(() => [...document.querySelectorAll('vv-root-canon ki-button')].map((item) => item.textContent.trim())), (labels) => labels[0] === 'Canon · 3 líneas', { message: 'the root\'s canon link' });
  await browser.execute(() => document.querySelector('vv-root-canon ki-button').shadowRoot.querySelector('button').click());
  await eventually(() => hits(browser), (found) => found.length === 3, { message: 'the lines of Nora Vance' });
  assert.ok((await hits(browser)).every((hit) => hit.who.includes('NORA')));
}));

const LONG_LINES = 1400;
const longTranscript = () => Buffer.from(Array.from({ length: LONG_LINES }, (_, index) => `${index % 2 ? 'IRIS' : 'NORA'}: Línea número ${index + 1} de la transcripción larga.`).join('\n'));

const boxOf = (browser, selector) => browser.execute((query) => {
  const box = document.querySelector(query)?.getBoundingClientRect();
  return box ? { top: Math.round(box.top), bottom: Math.round(box.bottom), left: Math.round(box.left), right: Math.round(box.right), height: Math.round(box.height) } : null;
}, selector);

// canon-9 (assumed): a long document scrolls on its own, the open document is marked as the navigator marks its row, and the
// column of documents shows all of its text, at the window's size.
test('canon-9 · a long transcript scrolls to its line 1000 while the search and the header stay, and the left column is whole', () => inCanon(async (browser) => {
  await sizeViewport(browser, 1440, 900);
  await openCanon(browser);
  await chooseFile(browser, 'Larga.txt', longTranscript(), 'text/plain');
  await eventually(() => documents(browser), (names) => names.length === 2, { message: 'the imported document' });
  await eventually(() => lines(browser), (shown) => shown.length > 0 && shown[0].said.startsWith('Línea número 1 '), { message: 'the long document' });

  // Drawn in steps: the first screen never builds all the lines.
  const drawn = (await lines(browser)).length;
  assert.ok(drawn < LONG_LINES / 2, `${drawn} lines are drawn at first`);

  // The lines scroll on their own; the search bar and the header keep their place.
  const finderBefore = await boxOf(browser, 'vv-canon-finder .finder');
  const headBefore = await boxOf(browser, 'vv-canon .head');
  const scroller = await browser.execute(() => {
    const lines = document.querySelector('vv-canon-reader .lines');
    return { scrolls: lines.scrollHeight > lines.clientHeight, clips: getComputedStyle(lines).overflowY };
  });
  assert.equal(scroller.scrolls, true, 'the lines area is taller than its window');
  assert.equal(scroller.clips, 'auto');
  await eventually(() => browser.execute(() => {
    const lines = document.querySelector('vv-canon-reader .lines');
    const target = document.getElementById('canon-l1000');
    if (!target) {
      lines.scrollTop = lines.scrollHeight;
      return null;
    }
    target.scrollIntoView({ block: 'center' });
    const box = target.getBoundingClientRect();
    const view = lines.getBoundingClientRect();
    return box.top >= view.top && box.bottom <= view.bottom ? target.textContent : null;
  }), (shown) => shown?.includes('Línea número 1000 '), { message: 'line 1,000 in view' });
  assert.deepEqual(await boxOf(browser, 'vv-canon-finder .finder'), finderBefore, 'the search bar stays in place');
  assert.deepEqual(await boxOf(browser, 'vv-canon .head'), headBefore, 'the document header stays in place');
  const outside = await browser.execute(() => [document.scrollingElement.scrollTop, document.querySelector('main.canon').scrollTop]);
  assert.deepEqual(outside, [0, 0], 'only the lines moved');

  // The reader uses the width the window gives it, to a readable maximum, and leaves no empty band: only the column's own
  // padding (32 px on each side, as PropCanon draws it) and the scroll bar of its lines.
  const width = await browser.execute(() => {
    const rows = document.querySelector('vv-canon-reader .rows').getBoundingClientRect();
    const column = document.querySelector('.reading');
    const lines = document.querySelector('vv-canon-reader .lines');
    const style = getComputedStyle(column);
    const room = column.getBoundingClientRect().width - parseFloat(style.paddingLeft) - parseFloat(style.paddingRight) - (lines.offsetWidth - lines.clientWidth);
    return { rows: rows.width, room, padding: [style.paddingLeft, style.paddingRight], measure: parseFloat(getComputedStyle(document.documentElement).getPropertyValue('--vv-canon-measure')) };
  });
  assert.deepEqual(width.padding, ['32px', '32px'], 'the column keeps PropCanon\'s padding');
  assert.ok(width.rows >= Math.min(width.room, width.measure) - 1, JSON.stringify(width));

  // The open document is marked as the navigator marks its selected row.
  const marked = await browser.execute(() => {
    const on = [...document.querySelectorAll('vv-canon-list .document[aria-current]')];
    const style = getComputedStyle(on[0]);
    const probe = document.createElement('a');
    probe.className = 'vv-row';
    probe.setAttribute('aria-current', 'page');
    document.body.append(probe);
    const row = getComputedStyle(probe);
    const same = { background: style.backgroundColor === row.backgroundColor, color: style.color === row.color, weight: style.fontWeight === row.fontWeight };
    probe.remove();
    return { titles: on.map((item) => item.querySelector('.title').textContent.trim()), current: on.map((item) => item.getAttribute('aria-current')), same };
  });
  assert.deepEqual(marked.titles, ['Larga']);
  assert.deepEqual(marked.current, ['page']);
  assert.deepEqual(marked.same, { background: true, color: true, weight: true });
  await browser.execute(() => document.querySelector('vv-canon-list .document:not([aria-current])').click());
  await eventually(() => browser.execute(() => document.querySelector('vv-canon-list .document[aria-current] .title')?.textContent.trim()),
    (title) => title === 'La noche de las luces', { message: 'the mark follows the chosen document' });

  // The left column shows every character of its text: nothing is cut at its edges.
  const clipped = await browser.execute(() => {
    const column = document.querySelector('vv-canon-list').getBoundingClientRect();
    const cut = [];
    const walker = document.createTreeWalker(document.querySelector('vv-canon-list'), NodeFilter.SHOW_TEXT);
    for (let node = walker.nextNode(); node; node = walker.nextNode()) {
      if (!node.textContent.trim()) continue;
      const range = document.createRange();
      range.selectNodeContents(node);
      for (const box of range.getClientRects()) {
        if (box.width && (box.left < column.left - 0.5 || box.right > column.right + 0.5)) cut.push(node.textContent.trim().slice(0, 24));
      }
    }
    const scrolled = document.querySelector('vv-canon-list').scrollLeft + document.querySelector('.documents').scrollLeft;
    const labels = ['.vv-eyebrow', '.import ki-button'].map((query) => document.querySelector(`vv-canon-list ${query}`).getBoundingClientRect().left - column.left);
    return { cut, scrolled, labels };
  });
  assert.deepEqual(clipped.cut, [], 'text outside the column');
  assert.equal(clipped.scrolled, 0);
  assert.ok(clipped.labels.every((gap) => gap >= 8), `the text keeps its padding: ${clipped.labels}`);
}));

const inList = (browser, script, ...args) => browser.execute(script, ...args);

// canon-versions-1: the canon documents are in versions like the rest of the work, listed and put back over what the file holds.
test('canon-versions-1 · a canon document changed outside keeps its earlier version, which is read exactly and put back without touching anything else', () => inCanon(async (browser, space) => {
  await openCanon(browser);
  const original = readFileSync(path.join(space, DOCUMENT));
  const before = authorFiles(space);
  const theirs = Buffer.from(original.toString('utf8').replace('Te dejé la llave en el muelle.', 'Dejé la llave donde siempre.'));
  const temp = path.join(path.dirname(path.join(space, DOCUMENT)), '.canon.otro-programa~');
  writeFileSync(temp, theirs);
  renameSync(temp, path.join(space, DOCUMENT));
  await press(browser, 'Versiones');
  const hint = await eventually(() => inList(browser, () => document.querySelector('vv-canon-versions .head .vv-meta')?.textContent), Boolean, { message: 'the hint' });
  assert.match(hint, /^Se guardan al cambiar el documento/);
  assert.doesNotMatch(hint, /ciclo/, 'canon documents have no cycle close');
  const rows = await eventually(() => inList(browser, () => [...document.querySelectorAll('vv-canon-versions ki-list-item')].map((item) => item.getAttribute('value'))),
    (ids) => ids.length >= 2, { message: 'Ahora and an earlier version in the list' });
  const earlier = rows.at(-1);
  await inList(browser, (id) => document.querySelector('vv-canon-versions ki-list').dispatchEvent(new CustomEvent('ki-change', { detail: { value: id }, bubbles: true })), earlier);
  const shown = await eventually(() => inList(browser, () => document.querySelector('vv-canon-versions .exact')?.textContent), Boolean, { message: 'the exact text of the version' });
  assert.equal(shown, original.toString('utf8'), 'the version is shown exactly as the file held it');
  assert.deepEqual(readFileSync(path.join(space, DOCUMENT)), theirs, 'reading it writes nothing');
  await press(browser, 'Recuperar esta versión');
  await eventually(() => readFileSync(path.join(space, DOCUMENT)), (now) => now.equals(original), { message: 'the file with the earlier bytes' });
  const after = authorFiles(space);
  assert.equal(snapshotDiff(before, after), '', 'nothing else in the space changed');
  await eventually(() => lines(browser), (rows) => rows.some((row) => row.said.includes('Te dejé la llave en el muelle.')), { message: 'the screen reading the restored document' });
}));
