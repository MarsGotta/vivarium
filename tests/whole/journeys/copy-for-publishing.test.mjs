// gdd:copy-1, copy-2, copy-3, copy-4, copy-5, copy-6, copy-7, copy-8
import assert from 'node:assert/strict';
import { appendFileSync, chmodSync, existsSync, mkdirSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { launchApp } from '../support/app.mjs';
import { appendTo, assertSameBytes } from '../support/bytes.mjs';
import { pressReview, waitForSlips } from '../support/norm.mjs';
import { clipboard, saveClipboard, seedClipboard } from '../support/pasteboard.mjs';
import { CHAPTER_5, PART_2 } from '../support/paths.mjs';
import { bytes, git, makeSpace, removeSpace, splitBranch } from '../support/space.mjs';
import { eventually, expandAll, openRow, openWork, page, rowsInside, statusBar, typeAtEnd } from '../support/ui.mjs';

const CHAPTER_6 = path.join(path.dirname(CHAPTER_5), 'ch-06-lantern');
const PART_6 = `${CHAPTER_6}/part-2.md`;
const LOG = 'tidewater/.vivarium/decisions.jsonl';
const MENU = 'Más acciones del ciclo';
const COPY = 'Copiar el texto para publicar';
const SUCCESS = 'Parte (II) copiada · unos 2 min de lectura';
const UNRECORDED = 'Parte (II) copiada, pero no se ha podido anotar en el registro';
const OUTSIDE = 'No se ha copiado: la parte ha cambiado fuera de Vivarium';
// On 24 December 2026 «Revisar» and «Comprobar» became one (documento.md, P8): a check is opening that panel, and it
// counts the slips of the norm on one row. The counts the checks wait for.
const CLEAN = 0;
const ONE = 1;
const DATE = '2026-12-09';
const REVIEW = '{"kind":"review","date":"2026-12-08","decision":"accepted"}\n';
const EARLIER = REVIEW + '{"kind":"review","date":"2026-12-08","decision":"rejected"}\n';

async function session({ chapter = 5, earlier, usesClipboard = true, prepare } = {}, run) {
  const space = makeSpace({ additions: [
    ['copy-for-publishing/part-2.md', PART_2],
    ['copy-for-publishing/ch-06-lantern', CHAPTER_6],
  ] });
  let app;
  let restore;
  const log = path.join(space, LOG);
  const open = async (number) => {
    await app?.close();
    app = await launchApp(space, { env: { VIVARIUM_DEBUG_NOW: `${DATE}T12:00:00Z` } });
    await openWork(app.browser);
    const rows = await expandAll(app.browser);
    const part = rowsInside(rows, `Capítulo ${number}`).find((row) => row.label === 'Parte (II)');
    assert.ok(part, `chapter ${number} has a part (II)`);
    await openRow(app.browser, part.index);
    return app.browser;
  };
  try {
    prepare?.(space);
    if (usesClipboard) restore = await saveClipboard();
    if (earlier) {
      mkdirSync(path.dirname(log), { recursive: true });
      writeFileSync(log, earlier);
    }
    await run({ browser: await open(chapter), space, log, reopen: open });
  } finally {
    try {
      try {
        await app?.close();
      } finally {
        await restore?.();
      }
    } finally {
      removeSpace(space);
    }
  }
}

async function see(browser, phrase, region = null) {
  return eventually(() => page(browser, 'shownText', region), (text) => text?.includes(phrase), { message: phrase });
}

async function menu(browser) {
  await page(browser, 'click', MENU, 'titleBar');
  await see(browser, COPY);
}

async function copy(browser, notice = SUCCESS) {
  await menu(browser);
  await page(browser, 'click', COPY, null);
  await see(browser, notice);
}

async function check(browser, slips) {
  await pressReview(browser);
  await waitForSlips(browser, slips);
}

const prose = (source) => splitBranch(source).body.replace('*nunca*', 'nunca').replace('**Vance**', 'Vance').replace('*¿Piensas*', '¿Piensas');

async function assertClipboard(browser, source, { marks = false, italic = ['nunca'] } = {}) {
  const { plain, html } = clipboard();
  const expected = prose(source);
  assert.equal(plain, expected, 'plain text preserves the prose and its spacing without the front matter');
  assert.ok(html, 'the clipboard also has an HTML flavor');
  const actual = await browser.execute((markup) => {
    const doc = new DOMParser().parseFromString(markup, 'text/html');
    const preview = document.createElement('div');
    preview.style.cssText = 'position:fixed;left:-10000px;top:0;width:800px';
    preview.append(...doc.body.children);
    document.body.append(preview);
    try {
      // Copy-1 and copy-2 require the same characters in both flavors after HTML renders them.
      return {
        paragraphs: [...preview.children].map((element) => [element.tagName, element.innerText]),
        italic: [...preview.querySelectorAll('em, i')].map((element) => element.textContent),
        bold: [...preview.querySelectorAll('strong, b')].map((element) => element.textContent),
      };
    } finally {
      preview.remove();
    }
  }, html);
  assert.deepEqual(actual.paragraphs, expected.trim().split('\n\n').map((paragraph) => ['P', paragraph]));
  if (marks) {
    assert.deepEqual(actual.italic, italic);
    assert.deepEqual(actual.bold, ['Vance']);
  }
}

function entries(source, count) {
  assert.ok(source.endsWith('\n'), 'each log entry ends in a newline');
  const lines = source.slice(0, -1).split('\n').map((line) => JSON.parse(line));
  assert.equal(lines.length, count);
  for (const entry of lines) assert.match(entry.date, /^\d{4}-\d{2}-\d{2}$/);
  return lines;
}

function checkEntry(entry, count) {
  assert.deepEqual(entry, { date: DATE, kind: 'check', branch: PART_6.replace('tidewater/', ''), normWarnings: count, consistency: false });
}

function copyEntry(entry, branch) {
  assert.deepEqual(entry, { date: DATE, kind: 'copy', branch: branch.replace('tidewater/', '') });
}

function appendFin(original) {
  return appendTo(original, splitBranch(original).body.trim().split('\n\n').at(-1), ' Fin.');
}

function addUnfixedFormatting(space) {
  const source = bytes(space, PART_2).toString()
    .replace('olía a sal', 'olía a  sal')
    .replace('de la noche. Iris', 'de la noche.  \nIris')
    .replace('- ¿Piensas', '- *¿Piensas*');
  writeFileSync(path.join(space, PART_2), source);
  git(space, 'add', '--', PART_2);
  git(space, 'commit', '-q', '-m', 'Prepare publishing whitespace and marked dialogue');
}

test('copy-1 · the fixed part is copied in both formats with its reading time', async () => {
  await session({}, async ({ browser, space }) => {
    const original = bytes(space, PART_2);
    const fixed = Buffer.from(original.toString().replace('\n-Esta', '\n—Esta')
      .replace('\n- ¿Piensas', '\n—¿Piensas').replace('"el Faro"', '«el Faro»'));
    await check(browser, 3);
    await page(browser, 'click', 'Arreglar los 3', null);
    // The panel's clean line comes once the editor holds the fixed text and the part is checked again.
    // Corrected citing copy-1: the paragraph with the quotes lies below what the editor shows of this
    // part in a 1440 by 900 window, so the editor's shown text never holds «el Faro» to wait for.
    await waitForSlips(browser, CLEAN);
    await copy(browser);
    assertSameBytes(bytes(space, PART_2), fixed, 'the part holds the three accepted fixes');
    await assertClipboard(browser, fixed, { marks: true });
  });
});

test('copy-2 · the shortcut saves the latest typing and copies each slip as written', async () => {
  // Copy-2 preserves the unfixed dash, inline emphasis, repeated spaces and a hard break.
  await session({ prepare: addUnfixedFormatting }, async ({ browser, space }) => {
    const original = bytes(space, PART_2);
    const typed = await typeAtEnd(browser, -1, ' Fin.', { gap: 0 });
    assertSameBytes(bytes(space, PART_2), original, 'typing has yet to reach the file');
    await browser.keys(['Shift', 'Meta', 'c']);
    assert.ok(Date.now() - typed < 2000, 'the shortcut happened before the autosave pause');
    await see(browser, SUCCESS);
    const expected = appendFin(original);
    assertSameBytes(bytes(space, PART_2), expected, 'only the typed word was appended');
    await assertClipboard(browser, expected, { marks: true, italic: ['nunca', '¿Piensas'] });
  });
});

test('copy-3 · a clean check appends its date, branch and zero warnings without a consistency pass', async () => {
  await session({ chapter: 6, usesClipboard: false }, async ({ browser, space }) => {
    assert.match(await statusBar(browser), /Sin IA/);
    await check(browser, CLEAN);
    checkEntry(entries(bytes(space, LOG).toString(), 1)[0], 0);
  });
});

test('copy-4 · a copy appends its own branch and survives reopening the work', async () => {
  await session({ earlier: REVIEW }, async ({ browser, space, reopen }) => {
    await copy(browser);
    const before = bytes(space, LOG);
    assert.ok(before.toString().startsWith(REVIEW));
    copyEntry(entries(before.toString(), 2)[1], PART_2);

    const reopened = await reopen(6);
    await copy(reopened);
    // Copy-4 copies the other chapter's part, as well as recording that part in the log.
    await assertClipboard(reopened, bytes(space, PART_6));
    const after = bytes(space, LOG);
    assertSameBytes(after.subarray(0, before.length), before, 'earlier entries stay in place');
    copyEntry(entries(after.toString(), 3)[2], PART_6);
    await reopen(6);
    assertSameBytes(bytes(space, LOG), after, 'the three dated entries survive reopening');
  });
});

test('copy-5 · an outside edit preserves the file, the unsaved typing, the clipboard and the log', async () => {
  await session({}, async ({ browser, space, log }) => {
    seedClipboard('anterior');
    const original = bytes(space, PART_2);
    await typeAtEnd(browser, -1, ' Fin.', { gap: 0 });
    assertSameBytes(bytes(space, PART_2), original, 'typing has yet to reach the file');
    await menu(browser);
    const change = '\nNota del margen.\n';
    appendFileSync(path.join(space, PART_2), change);
    await page(browser, 'click', COPY, null);
    await see(browser, OUTSIDE);
    assert.equal(clipboard().plain, 'anterior');
    assertSameBytes(bytes(space, PART_2), Buffer.concat([original, Buffer.from(change)]), 'only the outside edit reached disk');
    assert.match((await page(browser, 'editor')).text.trimEnd(), / Fin\.$/);
    assert.equal(existsSync(log), false);
  });
});

test('copy-6 · a new slip is marked and its check appends a new count', async () => {
  await session({ chapter: 6, usesClipboard: false }, async ({ browser, space }) => {
    await check(browser, CLEAN);
    const before = bytes(space, LOG);
    checkEntry(entries(before.toString(), 1)[0], 0);

    await typeAtEnd(browser, -1, ' Y entonces...', { gap: 0 });
    await check(browser, ONE);
    const marked = await browser.execute(() => [...document.querySelectorAll('main [contenteditable] *')]
      .some((element) => element.textContent.includes('...') && element.classList.contains('vv-norm')));
    assert.ok(marked, 'the editor marks the three dots as a leaf highlight');
    const after = bytes(space, LOG);
    assertSameBytes(after.subarray(0, before.length), before, 'the clean entry is byte-identical');
    checkEntry(entries(after.toString(), 2)[1], 1);
  });
});

test('copy-7 · a read-only log leaves both clipboard flavors available and reports the failed entry', async () => {
  await session({ earlier: EARLIER }, async ({ browser, space, log }) => {
    chmodSync(log, 0o444);
    await copy(browser, UNRECORDED);
    await assertClipboard(browser, bytes(space, PART_2), { marks: true });
    assertSameBytes(bytes(space, LOG), Buffer.from(EARLIER), 'the read-only log is byte-identical');
  });
});

test('copy-8 · retrying after the log becomes writable appends exactly one entry', async () => {
  await session({ earlier: EARLIER }, async ({ browser, space, log }) => {
    chmodSync(log, 0o444);
    await copy(browser, UNRECORDED);
    chmodSync(log, 0o644);
    await copy(browser);
    const after = bytes(space, LOG);
    assertSameBytes(after.subarray(0, Buffer.byteLength(EARLIER)), Buffer.from(EARLIER), 'the first two entries are byte-identical');
    copyEntry(entries(after.toString(), 3)[2], PART_2);
  });
});

test('copy-1 · ⇧⌘C copies with the key that has a C on it, whatever place the layout gives that key', async () => {
  await session({}, async ({ browser }) => {
    await see(browser, 'Parte (II)');
    // Dvorak: the C is where an «I» stands on the layout of the United States.
    await browser.execute(() => document.body.dispatchEvent(new KeyboardEvent('keydown', { key: 'c', code: 'KeyI', metaKey: true, shiftKey: true, bubbles: true, cancelable: true })));
    await see(browser, SUCCESS);
  });
});
