// gdd:editor-polish — the writing side's polish: tables move with Tab, the «/» menu does not repeat the scene break,
// a scene edit leaves the undo history alone, and the marks reach the text of rich blocks.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { setTimeout as sleep } from 'node:timers/promises';
import { launchApp } from '../support/app.mjs';
import { openPart } from '../support/appearance.mjs';
import { DATA, MEDIA, TEXT, groups, offered } from '../support/insert.mjs';
import { readFileSync } from 'node:fs';
import path from 'node:path';
import { FIXTURES, PART_2 } from '../support/paths.mjs';
import { WORD, openSpellingPart, spellingApp, spellingSpace, waitForMarks } from '../support/spelling.mjs';
import { bytes } from '../support/space.mjs';
import { FIXTURE_OUTLINE, OUTLINE, WORK, authorFiles, inOutline, openEscaleta, outlineSpace, waitForOutline } from '../support/outline.mjs';
import { sizeViewport } from '../support/design-page.mjs';
import { chooseRow, chooseVersionsTab, commitFile, launchVersions, moment, spaceWithIdentity } from '../support/versions.mjs';
import { makeSpace, removeSpace, text } from '../support/space.mjs';
import { eventually, openBranch, openWork, page } from '../support/ui.mjs';

/**
 * A scene started where the author starts it since 16 December (MenusEscribir): the «/» menu's «Cambio de escena», in a new
 * line under the paragraph where the cursor is (the «⋯» of the bar no longer offers it).
 */
async function newScene(browser) {
  await browser.keys('Enter');
  await page(browser, 'insert', '/');
  await eventually(() => page(browser, 'find', 'Cambio de escena', null), (hits) => hits.length > 0, { message: 'the entry «Cambio de escena» of the «/» menu' });
  await page(browser, 'click', 'Cambio de escena', null);
}

const EVERY_KIND = [['space-additions/part-2-every-kind.md', PART_2]];
const blocksOf = (browser) => browser.execute(() => [...document.querySelector('.vv-prose').children].map((el) => ({ tag: el.localName, text: el.textContent, html: el.innerHTML })));
const cells = (browser) => browser.execute(() => [...document.querySelectorAll('.vv-prose td, .vv-prose th')].map((td) => td.textContent));

async function typeKeys(browser, chars) {
  for (const ch of chars) {
    await page(browser, 'insert', ch);
    await sleep(40);
  }
}

async function saved(space, before) {
  const now = await eventually(() => text(space, PART_2), (source) => source !== before, { timeout: 12_000, message: 'the part is saved' });
  await sleep(600);
  return text(space, PART_2) === now ? now : text(space, PART_2);
}

test('polish-5 · Tab and Shift+Tab move between table cells, and Tab in the last cell adds a row, saved with the table as it was', async (t) => {
  const space = makeSpace({ additions: EVERY_KIND });
  t.after(() => removeSpace(space));
  const original = text(space, PART_2);
  const app = await launchApp(space);
  t.after(() => app.close());
  const { browser } = app;
  await openPart(browser);
  const table = (await blocksOf(browser)).findIndex((b) => b.html.includes('<table'));
  assert.ok(table > 0, 'the table is shown as a table');
  await page(browser, 'caretAfterText', table, 'Nombre'.length);
  await sleep(100);
  // Tab selects the whole next cell, as a spreadsheet does: what is typed replaces it.
  await browser.keys('Tab');
  await typeKeys(browser, 'x');
  assert.deepEqual(await cells(browser), ['Nombre', 'x', 'Iris', '30', 'Theo', '41'], 'Tab moved to the next cell');
  await browser.keys(['Shift', 'Tab']);
  await typeKeys(browser, 'y');
  assert.deepEqual(await cells(browser), ['y', 'x', 'Iris', '30', 'Theo', '41'], 'Shift+Tab moved back');
  await page(browser, 'caretAfterText', table, 'yxIris30Theo41'.length);
  await sleep(100);
  await browser.keys('Tab');
  await typeKeys(browser, 'z');
  assert.deepEqual(await cells(browser), ['y', 'x', 'Iris', '30', 'Theo', '41', 'z', ''], 'Tab in the last cell added a row');
  const now = await saved(space, original);
  assert.match(now, /\| y\s*\| x\s*\|/);
  assert.match(now, /\| z\s*\|\s*\|/, 'the new row is saved');
  assert.ok(now.includes('| Iris   | 30   |') && now.includes('| Theo   | 41   |'), 'the rows the author did not touch keep their bytes');
  assert.equal(now.slice(0, now.indexOf('| y')), original.slice(0, original.indexOf('| Nombre')), 'everything before the table is as it was');
});


test('polish-3 · in a kit whose scene break is a rule the «/» menu offers «Cambio de escena» and no «Separador»', async (t) => {
  const space = makeSpace();
  t.after(() => removeSpace(space));
  const app = await launchApp(space);
  t.after(() => app.close());
  const { browser } = app;
  await openPart(browser);
  await page(browser, 'caret', -1, 'end');
  await sleep(100);
  await browser.keys('Enter');
  await typeKeys(browser, '/');
  const all = await eventually(() => offered(browser), (items) => items.length > 0);
  // Since 24 December a part takes every block (P20): first the ones of its kit, under the kit's own words.
  assert.deepEqual(await groups(browser), ['Para la historia', 'Texto', 'Imagen y archivos', 'Datos y gráficas', 'Con ayuda']);
  assert.deepEqual(all, ['Cambio de escena', 'Mencionar una raíz', 'Crear una raíz', 'Enlazar a una parte', 'Comentario para mí', ...TEXT, ...MEDIA, ...DATA,
    'Pedir un borrador aquí (off)', 'Preguntar a la IA (off)', 'Dictar']);
  await typeKeys(browser, 'sep');
  assert.deepEqual(await offered(browser), ['Crear la raíz «sep»…', 'Dejarlo como texto'], 'nothing is called «Separador» there');
});

test('polish-3 · in a kit without scenes the «/» menu keeps «Separador» and offers no «Cambio de escena»', async (t) => {
  const space = makeSpace({ additions: [['space-additions/orillas', 'orillas']] });
  t.after(() => removeSpace(space));
  const app = await launchApp(space);
  t.after(() => app.close());
  const { browser } = app;
  await openWork(browser, 'Orillas');
  await openBranch(browser, 'La orilla');
  await eventually(() => browser.execute(() => document.querySelector('.vv-prose')?.children.length), (count) => count === 3);
  await page(browser, 'caret', -1, 'end');
  await sleep(100);
  await browser.keys('Enter');
  await typeKeys(browser, '/');
  const all = await eventually(() => offered(browser), (items) => items.length > 0);
  assert.ok(all.includes('Separador'), all.join(' | '));
  assert.ok(!all.includes('Cambio de escena'), `a poem has no scene to change: ${all.join(' | ')}`);
});

test('polish-4 · starting a scene is one step of the history: Cmd+Z takes the scene back, and the next Cmd+Z the typing before it', async (t) => {
  const space = makeSpace();
  t.after(() => removeSpace(space));
  const app = await launchApp(space);
  t.after(() => app.close());
  const { browser } = app;
  await openPart(browser);
  const original = text(space, PART_2);
  await page(browser, 'caret', 0, 'end');
  await sleep(100);
  await typeKeys(browser, ' Antes.');
  await eventually(() => text(space, PART_2), (source) => source.includes(' Antes.'), { timeout: 12_000, message: 'the typing is saved' });
  await sleep(500);
  await newScene(browser);
  await eventually(() => text(space, PART_2), (source) => source.includes('* * *'), { timeout: 12_000, message: 'a break in the file' });
  await sleep(500);
  assert.ok((await page(browser, 'editor')).text.includes('Antes.'), 'the typing is still in the editor');
  await browser.keys(['Meta', 'z']);
  await eventually(() => text(space, PART_2), (source) => !source.includes('* * *') && source.includes(' Antes.'), { timeout: 12_000, message: 'the scene is gone and the typing stays' });
  await sleep(800);
  // The scene is one step: Cmd+Shift+Z puts it back at once, and Cmd+Z takes it away again.
  await browser.keys(['Meta', 'Shift', 'z']);
  await eventually(() => text(space, PART_2), (source) => source.includes('* * *') && source.includes(' Antes.'), { timeout: 12_000, message: 'redo puts the scene back' });
  await sleep(800);
  await browser.keys(['Meta', 'z']);
  await eventually(() => text(space, PART_2), (source) => !source.includes('* * *') && source.includes(' Antes.'), { timeout: 12_000, message: 'the scene is gone again' });
  await sleep(800);
  // The line the scene was started from (the «/» menu's new line) is a step of its own; the typing before it is the next.
  await browser.keys(['Meta', 'z']);
  await sleep(800);
  await browser.keys(['Meta', 'z']);
  const undone = await eventually(() => text(space, PART_2), (source) => !source.includes(' Antes.'), { timeout: 12_000, message: 'the typing before the scene is undone' });
  assert.equal(undone.replace(/<!-- scene: \w+ -->\n\n/, ''), original, 'the part is back to the bytes it had, but for the marker of its first scene');
  await sleep(800);
  await browser.keys(['Meta', 'Shift', 'z']);
  await eventually(() => text(space, PART_2), (source) => source.includes(' Antes.') && !source.includes('* * *'), { timeout: 12_000, message: 'redo puts the typing back first' });
});

test('polish-7 · a version with headings, lists, quotes, tables and code is read formatted, not as Markdown source', async (t) => {
  const space = spaceWithIdentity();
  t.after(() => removeSpace(space));
  const everyKind = readFileSync(path.join(FIXTURES, 'space-additions/part-2-every-kind.md'), 'utf8');
  commitFile(space, PART_2, everyKind, 'Con de todo', moment(2026, 12, 8, 10, 0));
  const app = await launchVersions(space, { now: moment(2026, 12, 9, 15, 10) });
  t.after(() => app.close());
  const { browser } = app;
  await openPart(browser);
  await chooseVersionsTab(browser);
  await chooseRow(browser, 'Con nombre');
  const shown = await eventually(() => browser.execute(() => {
    const prose = document.querySelector('.version-prose');
    return prose && prose.children.length > 3 ? {
      tags: [...prose.querySelectorAll('h1, ul, ol, blockquote, table, pre, s, code, a, input[type="checkbox"]')].map((el) => el.localName),
      source: prose.textContent,
    } : null;
  }), Boolean, { message: 'the version read' });
  for (const tag of ['h1', 'ul', 'ol', 'blockquote', 'table', 'pre', 's', 'code', 'a', 'input']) assert.ok(shown.tags.includes(tag), `${tag} is drawn: ${shown.tags}`);
  for (const syntax of ['# Un título', '* uno', '| Nombre', '~~tachado~~', '[un enlace]', '> Una cita']) assert.ok(!shown.source.includes(syntax), `no Markdown source: ${syntax}`);
});

test('polish-6 · the spelling marks reach the words inside headings, lists, quotes and table cells, and marking changes no byte', async (t) => {
  const body = `Un párrafo con ${WORD}.\n\n## Un título con ${WORD}\n\n- una ${WORD} en la lista\n  - y otra ${WORD}\n\n> la ${WORD} en una cita\n\n| Nombre | Nota |\n| --- | --- |\n| ${WORD} | x |\n\n~~~\ncódigo con ${WORD}\n~~~\n`;
  const space = spellingSpace(t, body);
  const before = bytes(space, PART_2);
  const { browser } = await spellingApp(t, space, { env: { VIVARIUM_DEBUG_SPELLING: 'un párrafo con título en la lista una y otra cita nombre nota x código tristeza' } });
  await openSpellingPart(browser);
  // Six places hold prose; the fence is code, which is never spell-checked.
  await waitForMarks(browser, [WORD, WORD, WORD, WORD, WORD, WORD]);
  const where = await browser.execute(() => [...document.querySelectorAll('.vv-prose [data-spelling]')]
    .map((mark) => ['h2', 'li', 'blockquote', 'td', 'pre'].filter((tag) => mark.closest(tag)).join('>') || 'p'));
  assert.deepEqual(where, ['p', 'h2', 'li', 'li', 'blockquote', 'td'], 'one mark in each place that holds prose, and none in the code');
  assert.deepEqual(bytes(space, PART_2), before, 'marking wrote nothing');
  // One edit at the end of a nested list item changes that item's line and no other byte, and its new word is marked in turn.
  const list = (await blocksOf(browser)).findIndex((block) => block.tag === 'ul');
  await page(browser, 'caret', list, 'end');
  await sleep(100);
  await typeKeys(browser, ' tristesa');
  await waitForMarks(browser, [WORD, WORD, WORD, WORD, WORD, WORD, WORD]);
  const now = await eventually(() => bytes(space, PART_2).toString(), (source) => source.includes('y otra tristesa tristesa'), { timeout: 12_000, message: 'the edit is saved' });
  assert.equal(now, before.toString().replace(`  - y otra ${WORD}`, `  - y otra ${WORD} ${WORD}`));
});

/** What a pane shows at the end of its scroll: how far its scrollable height runs past the text column, and the last line in view. */
const atTheEnd = (browser) => browser.execute(() => {
  const pane = document.querySelector('main.pane');
  pane.scrollTop = pane.scrollHeight;
  const view = pane.getBoundingClientRect();
  const column = pane.querySelector('.column').getBoundingClientRect();
  const columnBottom = column.bottom + pane.scrollTop - view.top;
  const last = [...pane.querySelectorAll('.column *')].filter((el) => el.getClientRects().length && el.children.length === 0 && !['absolute', 'fixed'].includes(getComputedStyle(el).position) && !el.closest('[style*="position"], .vv-popover')).reduce((far, el) => (el.getBoundingClientRect().bottom > far.getBoundingClientRect().bottom ? el : far)).getBoundingClientRect();
  return {
    past: pane.scrollHeight - columnBottom, view: view.height, scrollHeight: pane.scrollHeight, lastBottom: last.bottom - view.top,
    padding: parseFloat(getComputedStyle(pane.querySelector('.column')).paddingBottom), overflow: getComputedStyle(pane).overflowY, thumb: getComputedStyle(pane).scrollbarColor,
  };
});

test('polish-1 · a long work document scrolls to its last line and no further, and shows a scrollbar the paper can hold', async (t) => {
  const long = `${readFileSync(FIXTURE_OUTLINE, 'utf8')}\n${Array.from({ length: 220 }, (_, at) => `- Punto ${at + 1} de la escaleta, con unas pocas palabras para que ocupe su línea.`).join('\n')}\n`;
  const space = outlineSpace({ extra: { 'outline.md': long } });
  t.after(() => removeSpace(space));
  await inOutline(space, async ({ browser }) => {
    await sizeViewport(browser, 1440, 900);
    await openEscaleta(browser);
    await waitForOutline(browser);
    await sleep(800);
    const end = await atTheEnd(browser);
    assert.ok(end.scrollHeight > end.view * 4, `a long document: ${JSON.stringify(end)}`);
    assert.ok(Math.abs(end.past) <= 1, `the pane scrolls past the text column by ${end.past}`);
    assert.ok(end.padding <= 96 && end.lastBottom > 0 && end.lastBottom <= end.view, `the last line is in view with at most 96 points of air: ${JSON.stringify(end)}`);
    assert.equal(end.overflow, 'auto');
    assert.match(end.thumb, /^rgb\(\d+, \d+, \d+\)/, `the thumb is an opaque ink, not the faint line colour: ${end.thumb}`);
  });
});

test('polish-1 · the part with the Preparar bar scrolls to its last line and no further, in a short window and a tall one', async (t) => {
  const space = makeSpace();
  t.after(() => removeSpace(space));
  const app = await launchApp(space);
  t.after(() => app.close());
  const { browser } = app;
  await openPart(browser);
  await page(browser, 'caret', -1, 'end');
  for (let at = 0; at < 40; at += 1) {
    await browser.keys('Enter');
    await browser.execute((n) => document.execCommand('insertText', false, `Párrafo ${n}: la marea subía despacio y nadie contestó en el muelle.`), at);
  }
  for (const [width, height] of [[1100, 600], [1440, 1400]]) {
    await sizeViewport(browser, width, height);
    await sleep(400);
    const bar = await browser.execute(() => Boolean(document.querySelector('main.pane vv-prepare-bar')));
    assert.ok(bar, 'the Preparar bar is above the text');
    const end = await eventually(() => atTheEnd(browser), (shown) => shown.scrollHeight > shown.view, { message: 'the part scrolled' });
    assert.ok(Math.abs(end.past) <= 1, `${height} high: the pane scrolls past the text column by ${end.past}`);
    assert.ok(end.lastBottom > 0 && end.lastBottom <= end.view, `${height} high: the last line is in view: ${JSON.stringify(end)}`);
  }
});
