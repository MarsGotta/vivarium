// The blocks Vivarium draws inside a text (P20, board InsertarBloques): the words of the file are the truth, a change in the
// drawing changes only its line, and what cannot be drawn stays as its words.
import assert from 'node:assert/strict';
import { appendFileSync, existsSync, readFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { setTimeout as sleep } from 'node:timers/promises';
import { launchApp } from '../support/app.mjs';
import { BARS, DIAGRAM, FIGURE, FORM, HBARS, LINES, RING, TONE, drawnSpace, fill, openPart, openTone, viewOf, written } from '../support/drawn.mjs';
import { CHAPTER_5, PART_2 } from '../support/paths.mjs';
import { git, removeSpace, text } from '../support/space.mjs';
import { eventually, openBranch, page, type } from '../support/ui.mjs';
import { chooseRow, chooseVersionsTab, commitFile, moment } from '../support/versions.mjs';

const PART_1 = `${CHAPTER_5}/part-1.md`;

async function started(t, seeds, open = openPart) {
  const space = drawnSpace(seeds);
  t.after(() => removeSpace(space));
  const app = await launchApp(space);
  t.after(() => app.close());
  await open(app.browser);
  return { space, browser: app.browser };
}

const count = (browser, selector) => browser.execute((selector) => document.querySelectorAll(selector).length, selector);
const drawn = (browser, selector, many = 1) => eventually(() => count(browser, selector), (found) => found >= many, { message: `${many} of ${selector}` });
const press = (browser, selector) => browser.execute((selector) => document.querySelector(selector).click(), selector);
/** What a Kimen element draws, inside its shadow root. */
const inShadow = (browser, host) => browser.execute((host) => document.querySelector(host)?.shadowRoot?.textContent ?? '', host);
const PNG = Buffer.from('iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg==', 'base64');

/** The picker the system would show, held so the test can say what was chosen. */
const holdPicker = (browser) => browser.execute(() => {
  window.__picker = null;
  HTMLInputElement.prototype.click = function click() {
    if (this.type === 'file') window.__picker = this;
  };
});
const choose = (browser, name, mime, words) => browser.execute((name, mime, words) => {
  const transfer = new DataTransfer();
  transfer.items.add(new File([words], name, { type: mime }));
  Object.defineProperty(window.__picker, 'files', { value: transfer.files });
  window.__picker.dispatchEvent(new Event('change'));
}, name, mime, words);

async function insert(browser, words) {
  await page(browser, 'caret', -1, 'end');
  await sleep(100);
  await browser.keys('Enter');
  await type(browser, `/${words}`);
  await eventually(() => count(browser, '.slash-menu [role="option"]'), (found) => found > 0, { message: `the menu finds ${words}` });
  await browser.keys('Enter');
}

test('E65 · «/graf» and ↵ leave a bar chart ready to fill in, and the file keeps it as a block of text', async (t) => {
  const { space, browser } = await started(t, {});
  const original = text(space, PART_2);
  await insert(browser, 'graf');
  await eventually(() => browser.execute(() => document.activeElement?.hasAttribute('data-first-field') ?? false), Boolean, { message: 'the keys in the first field' });
  await fill(browser, '.vv-drawn ki-input', 'Visitas', 0);
  await fill(browser, '.vv-drawn ki-input', 'Lunes', 1);
  await fill(browser, '.vv-drawn ki-input', '12', 2);
  const now = await written(space, PART_2, (source) => source.includes('Lunes: 12'));
  assert.equal(now, `${original}\n\`\`\`grafica\ntipo: barras\ntitulo: Visitas\ndatos:\n  Lunes: 12\n\`\`\`\n`);
  await drawn(browser, '.vv-drawn ki-chart');
});

test('charts and figure · each of the four charts and the figure is drawn, a change writes only its line and undo takes back one field', async (t) => {
  const { space, browser } = await started(t, { part: [BARS, HBARS, LINES, RING, FIGURE] });
  const original = text(space, PART_2);
  await drawn(browser, '.vv-drawn ki-chart', 4);
  await drawn(browser, '.vv-drawn ki-stat');
  assert.match(await inShadow(browser, '.vv-drawn ki-stat'), /14/);
  assert.equal(text(space, PART_2), original, 'drawing writes nothing');
  await press(browser, '.vv-drawn ki-chart');
  await fill(browser, '.vv-drawn ki-input', '2500', 2);
  await written(space, PART_2, (source) => source === original.replace('Uno: 2100', 'Uno: 2500'));
  await page(browser, 'caret', -1, 'end');
  await page(browser, 'shortcut', 'z');
  await written(space, PART_2, (source) => source === original);
});

test('charts and figure · what a chart cannot read stays in sight as its words', async (t) => {
  const bad = '```grafica\ntipo: barras\ndatos:\n  Uno: muchas\n  Dos: 3\nnota de la autora\n```';
  const { space, browser } = await started(t, { part: [bad, '```grafica\ntipo: radar\n```'] });
  const original = text(space, PART_2);
  await drawn(browser, '.vv-drawn pre', 2);
  const words = await browser.execute(() => [...document.querySelectorAll('.vv-drawn pre')].map((el) => el.textContent));
  assert.ok(words[0].includes('Uno: muchas') && words[0].includes('nota de la autora'));
  assert.ok(words[1].includes('tipo: radar'));
  assert.equal(text(space, PART_2), original);
});

test('view of the roots · it shows the roots of the type, and a value changed in the table changes the root and nothing else', async (t) => {
  const { space, browser } = await started(t, { part: [viewOf('tabla')] });
  const part = text(space, PART_2);
  await drawn(browser, '.vv-drawn vv-roots-table tbody tr', 2);
  const nora = 'tidewater/roots/characters/nora-vance.md';
  const before = text(space, nora);
  const field = await eventually(() => browser.execute(() => {
    const input = document.querySelector('.vv-drawn tr[data-key$="nora-vance.md"] input.value');
    return input ? input.value : null;
  }), (value) => Boolean(value), { message: 'a value of Nora' });
  await browser.execute(() => {
    const input = document.querySelector('.vv-drawn tr[data-key$="nora-vance.md"] input.value');
    input.value = 'Otra cosa';
    input.dispatchEvent(new Event('change', { bubbles: true }));
  });
  await written(space, nora, (source) => source === before.replace(field, 'Otra cosa'));
  assert.equal(text(space, PART_2), part, 'the text that holds the view does not change');
  await press(browser, '.vv-drawn tr[data-key$="nora-vance.md"] button.name');
  await drawn(browser, '.vv-drawn vv-side .vv-side');
});

test('view of the roots · it takes the form it is given, and a type the work has not stays as words', async (t) => {
  const { space, browser } = await started(t, { part: [viewOf('tablero'), viewOf('galeria', 'Personajes'), viewOf('calendario'), viewOf('tabla', 'naves')] });
  const original = text(space, PART_2);
  await drawn(browser, '.vv-drawn ki-board-card', 2);
  await drawn(browser, '.vv-drawn vv-roots-gallery ki-card', 2);
  await drawn(browser, '.vv-drawn ki-calendar');
  await eventually(() => browser.execute(() => [...document.querySelectorAll('.vv-drawn pre')].some((el) => el.textContent.includes('naves'))), Boolean, { message: 'the unknown type as words' });
  assert.equal(text(space, PART_2), original);
});

test('diagram · what Kimen draws is drawn, and what it cannot is shown as its words', async (t) => {
  const gantt = '```mermaid\ngantt\n  title Marea\n  section Uno\n```';
  const { space, browser } = await started(t, { part: [DIAGRAM, gantt] });
  const original = text(space, PART_2);
  await eventually(() => inShadow(browser, '.vv-drawn ki-diagram'), (words) => words.includes('Faro'), { message: 'the diagram' });
  await eventually(() => browser.execute(() => [...document.querySelectorAll('.vv-drawn pre')].map((el) => el.textContent)), (words) => words.length === 1 && words[0].includes('gantt'), { message: 'the other as words' });
  assert.equal(text(space, PART_2), original);
});

test('form · the author fills a field, only its line changes, and ↵ goes back to the text', async (t) => {
  const { space, browser } = await started(t, { part: [FORM] });
  const original = text(space, PART_2);
  await drawn(browser, '.vv-drawn ki-input', 4);
  await fill(browser, '.vv-drawn ki-input', 'que sabía de las cartas', 3);
  await written(space, PART_2, (source) => source === original.replace('Qué calla:', 'Qué calla: que sabía de las cartas'));
  await browser.keys('Enter');
  await eventually(() => browser.execute(() => document.activeElement?.classList.contains('ProseMirror')), Boolean, { message: 'the keys back in the text' });
});

test('cards · a link alone is drawn with its words and host, a link to an attached file as a file, and a link in a sentence stays a link', async (t) => {
  const link = '[La marea de Tidewater](https://www.example.org/mareas)';
  const file = '[Plano del muelle](tone.assets/plano.pdf)';
  const inline = 'Ver [esto](https://example.org) luego.';
  const { space, browser } = await started(t, { tone: [link, file, inline], files: [['tidewater/tone.assets/plano.pdf', '%PDF-1.7 plano']] }, openTone);
  const original = text(space, TONE);
  await drawn(browser, '.vv-link-card');
  await drawn(browser, '.vv-file-card');
  assert.equal(await count(browser, '.vv-link-card'), 1);
  assert.match(await browser.execute(() => document.querySelector('.vv-link-card').textContent), /La marea de Tidewater.*example\.org/);
  await eventually(() => browser.execute(() => document.querySelector('.vv-file-card')?.textContent), (words) => words?.includes('14'), { message: 'the weight of the file' });
  assert.equal(text(space, TONE), original);
});

test('cards · «Archivo» keeps a file of any kind beside the document and links it', async (t) => {
  const { space, browser } = await started(t, {}, openTone);
  const original = text(space, TONE);
  await holdPicker(browser);
  await insert(browser, 'Archivo');
  await eventually(() => browser.execute(() => Boolean(window.__picker)), Boolean, { message: 'the file picker' });
  await choose(browser, 'Cuentas del bar.numbers', 'application/octet-stream', 'cuentas');
  const now = await written(space, TONE, (source) => source.includes('tone.assets'));
  assert.equal(now, `${original}\n[Cuentas del bar.numbers](tone.assets/cuentas-del-bar.numbers)\n`);
  assert.equal(readFileSync(path.join(space, 'tidewater/tone.assets/cuentas-del-bar.numbers'), 'utf8'), 'cuentas');
  await drawn(browser, '.vv-file-card');
});

test('cards · «Enlace con vista previa» asks for the address and the words, and writes a link', async (t) => {
  const { space, browser } = await started(t, {});
  const original = text(space, PART_2);
  await insert(browser, 'Enlace con');
  await fill(browser, '.vv-ask ki-input', 'example.org/faro', 0);
  await fill(browser, '.vv-ask ki-input', 'El faro', 1);
  await browser.keys('Enter');
  await written(space, PART_2, (source) => source === `${original}\n[El faro](https://example.org/faro)\n`);
});

test('gallery · pictures one after the other are shown together, and the file is as it was', async (t) => {
  const pictures = '![El faro](tone.assets/faro.png)\n\n![El muelle](tone.assets/muelle.png)';
  const { space, browser } = await started(t, { tone: [pictures], files: [['tidewater/tone.assets/faro.png', PNG], ['tidewater/tone.assets/muelle.png', PNG]] }, openTone);
  const original = text(space, TONE);
  await drawn(browser, '.vv-gallery ki-carousel-item', 2);
  await eventually(() => browser.execute(() => [...document.querySelectorAll('.vv-gallery img')].every((image) => image.naturalWidth > 0)), Boolean, { message: 'the pictures loaded' });
  assert.equal(text(space, TONE), original);
  assert.ok(existsSync(path.join(space, 'tidewater/tone.assets/faro.png')));
});

test('date · «Fecha» opens the calendar in the line and writes the day in words', async (t) => {
  const { space, browser } = await started(t, {});
  const original = text(space, PART_2);
  await insert(browser, 'Fecha');
  await drawn(browser, '.vv-ask ki-date-picker');
  await browser.execute(() => document.querySelector('.vv-ask ki-date-picker').dispatchEvent(new CustomEvent('ki-change', { bubbles: true, detail: { value: '1998-10-03' } })));
  await written(space, PART_2, (source) => source === `${original}\n3 de octubre de 1998\n`);
});

test('audio · a sound of the document is played where it stands, also when the document is opened from a part', async (t) => {
  const sound = Buffer.alloc(16044);
  sound.write('RIFF', 0); sound.writeUInt32LE(16036, 4); sound.write('WAVEfmt ', 8); sound.writeUInt32LE(16, 16);
  sound.writeUInt16LE(1, 20); sound.writeUInt16LE(1, 22); sound.writeUInt32LE(8000, 24); sound.writeUInt32LE(16000, 28);
  sound.writeUInt16LE(2, 32); sound.writeUInt16LE(16, 34); sound.write('data', 36); sound.writeUInt32LE(16000, 40);
  const { browser } = await started(t, { tone: ['[La voz de Nora](tone.assets/voz.wav)'], files: [['tidewater/tone.assets/voz.wav', sound]] }, openTone);
  await eventually(() => browser.execute(() => document.querySelector('.vv-audio-time')?.textContent ?? ''), (time) => time === '0:00 / 0:01', { message: 'the length of the sound' });
});

test('locked · in a published part the blocks are drawn and there is nothing to press or fill in', async (t) => {
  const space = drawnSpace({});
  t.after(() => removeSpace(space));
  appendFileSync(path.join(space, PART_1), `\n${[BARS, FORM, viewOf('tabla')].join('\n\n')}\n`);
  const original = text(space, PART_1);
  const app = await launchApp(space);
  t.after(() => app.close());
  const { browser } = app;
  await openPart(browser);
  await openBranch(browser, 'Parte (I)');
  await drawn(browser, '.vv-drawn ki-chart');
  await drawn(browser, '.vv-drawn vv-roots-table tbody tr', 2);
  await press(browser, '.vv-drawn ki-chart');
  await sleep(300);
  assert.equal(await count(browser, '.vv-drawn ki-input, .vv-drawn input, .vv-drawn ki-menu'), 0);
  assert.equal(text(space, PART_1), original);
});

test('read only · an earlier version draws its blocks, with nothing to press or fill in', async (t) => {
  const space = drawnSpace({});
  t.after(() => removeSpace(space));
  const now = text(space, PART_2);
  git(space, 'init', '-q', '-b', 'main');
  git(space, 'config', 'user.name', 'Lía Montero');
  git(space, 'config', 'user.email', 'lia@example.invalid');
  git(space, 'add', '-A');
  git(space, 'commit', '-q', '-m', 'Espacio preparado');
  commitFile(space, PART_2, `${now}\n${BARS}\n`, 'Antes de la migración', moment(2026, 11, 14, 10, 0));
  commitFile(space, PART_2, now, 'Automática', moment(2026, 11, 15, 10, 0));
  const app = await launchApp(space);
  t.after(() => app.close());
  const { browser } = app;
  await openPart(browser);
  await chooseVersionsTab(browser);
  await chooseRow(browser, 'Antes de la migración');
  await drawn(browser, '.vv-drawn ki-chart');
  assert.equal(await count(browser, '.vv-drawn ki-input'), 0);
  assert.equal(text(space, PART_2), now);
});
