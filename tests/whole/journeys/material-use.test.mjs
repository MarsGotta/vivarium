// What the author does in Material beyond adding and quoting, on the built app: dragging a file, the keys, underlining
// a page, keeping and opening a web page, pictures added together, and taking a thing out and back.
import assert from 'node:assert/strict';
import { existsSync, mkdtempSync, readFileSync } from 'node:fs';
import { createServer } from 'node:http';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { test } from 'node:test';
import { launchApp } from '../support/app.mjs';
import { canonSpace, chooseFile, documents, fillField, handFiles, press } from '../support/canon.mjs';
import { addLink, choose, chooseLine, inMaterial, INTERVIEW, openMaterial, PAGE, shown } from '../support/material.mjs';
import { pdfOf } from '../support/pdf-file.mjs';
import { removeSpace } from '../support/space.mjs';
import { eventually, openBranch, openWork } from '../support/ui.mjs';
import { refuseNext } from '../support/refusals.mjs';

const PNG = Buffer.from('iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8BQDwAEhQGAhWpMIQAAAABJRU5ErkJggg==', 'base64');

const titled = (browser, title) => eventually(() => shown(browser), (now) => now.title === title, { message: title });
const said = (browser, selector) => browser.execute((css) => [...document.querySelectorAll(css)].map((item) => item.textContent.replace(/\s+/g, ' ').trim()), selector);
const until = (browser, read, wanted, message) => eventually(() => browser.execute(read), wanted, { message });

/** A key pressed where the focus is. */
const key = (browser, name, meta = false) => browser.execute((pressed, held) => {
  document.activeElement.dispatchEvent(new KeyboardEvent('keydown', { key: pressed, metaKey: held, bubbles: true, cancelable: true }));
}, name, meta);

test('E163 · a file dragged onto the box is taken as one chosen, and pictures dropped together are one thing', () => inMaterial(async (browser, space) => {
  await openMaterial(browser);
  await press(browser, 'Añadir material');
  await eventually(() => browser.execute((picture) => {
    const upload = document.querySelector('vv-material-add ki-file-upload');
    const zone = upload?.shadowRoot?.querySelector('[part~="drop-zone"]');
    if (!zone) return false;
    const transfer = new DataTransfer();
    for (const name of ['Muelle de noche.png', 'Muelle al alba.png']) {
      transfer.items.add(new File([Uint8Array.from(atob(picture), (c) => c.charCodeAt(0))], name, { type: 'image/png' }));
    }
    for (const type of ['dragenter', 'dragover', 'drop']) {
      zone.dispatchEvent(new DragEvent(type, { dataTransfer: transfer, bubbles: true, cancelable: true, composed: true }));
    }
    return true;
  }, PNG.toString('base64')), Boolean, { message: 'the drop zone' });
  await eventually(() => said(browser, 'vv-material-add .card .vv-meta'), (now) => now.join() === 'Imágenes · 2', { message: 'one card' });
  await press(browser, 'Añadir', 'vv-material-add');
  await titled(browser, 'Muelle de noche');
  await until(browser, () => [...document.querySelectorAll('vv-canon .picture img')].filter((image) => image.naturalWidth > 0).length, (count) => count === 2, 'both pictures drawn');
  assert.deepEqual(await said(browser, 'vv-canon-list .document .share'), ['2', '80 %']);
  assert.deepEqual(await said(browser, 'vv-canon-finder .vv-chip'), []);

  // Nothing uses it: it goes without asking and comes back whole.
  await press(browser, 'Quitar', 'vv-material-used');
  await eventually(() => documents(browser), (names) => !names.includes('Muelle de noche'), { message: 'taken out' });
  await until(browser, () => document.querySelector('vv-notices ki-toast ki-icon')?.name ?? 'none', (icon) => icon === 'check', 'what was done carries a check');
  await press(browser, 'Deshacer', 'vv-notices');
  await titled(browser, 'Muelle de noche');
  await until(browser, () => [...document.querySelectorAll('vv-canon .picture img')].filter((image) => image.naturalWidth > 0).length, (count) => count === 2, 'both pictures back');
}));

test('E163 · a page of a PDF is underlined with the button and ⌘U, the keys pass lines, and a scan says it cannot be searched', () => inMaterial(async (browser) => {
  await openMaterial(browser);
  await chooseFile(browser, 'Tabla de mareas.pdf', pdfOf(['La pleamar es a las nueve.', 'La bajamar es a las tres.']), 'application/pdf');
  await titled(browser, 'Tabla de mareas');
  await eventually(() => said(browser, 'vv-canon-reader .pages'), (now) => now.join() === 'Página 1 de 2', { message: 'where she reads' });
  await chooseLine(browser, 'pleamar');
  await press(browser, 'Subrayar', 'vv-canon-reader');
  await eventually(() => said(browser, 'vv-canon-reader .pages'), (now) => now.join() === 'Página 1 de 2 · 1 subrayado', { message: 'one underlined' });
  await browser.execute(() => document.querySelector('vv-canon-reader .line').focus());
  await key(browser, 'ArrowDown');
  await key(browser, 'u', true);
  await eventually(() => said(browser, 'vv-canon-reader .said.under'), (now) => now.length === 2, { message: '⌘U underlines the next' });
  await browser.execute(() => document.querySelectorAll('vv-canon-reader .line')[1].focus());
  await key(browser, 'Enter');
  await eventually(() => said(browser, 'vv-line-actions ki-button'), (now) => now.includes('Quitar el subrayado'), { message: '↵ opens the actions' });
  await key(browser, 'Escape');
  await eventually(() => said(browser, 'vv-line-actions'), (now) => now.length === 0, { message: 'esc closes them' });
  await key(browser, 'Escape');
  await eventually(() => said(browser, 'vv-material-used'), (now) => now.length === 0, { message: 'esc closes the detail' });

  await chooseFile(browser, 'Carta escaneada.pdf', pdfOf(['']), 'application/pdf');
  await titled(browser, 'Carta escaneada');
  await eventually(() => said(browser, 'vv-canon .note'), (now) => now.includes('Lo escaneado se ve, pero no se puede buscar.'), { message: 'it says so' });
  await eventually(() => shown(browser), (now) => now.pages === 1, { message: 'its page is drawn' });
}));

test('E163 · ⌘↵ goes to the text where a thing is used, and taken out its source reads as words', () => inMaterial(async (browser) => {
  await openMaterial(browser);
  await chooseFile(browser, 'Iris en el muelle.txt', Buffer.from(INTERVIEW), 'text/plain');
  await titled(browser, 'Iris en el muelle');
  await chooseLine(browser, 'llave');
  await press(browser, 'Citar en Parte (II)', 'vv-canon-reader');
  await until(browser, () => document.querySelector('vv-workspace')?.textContent.includes('Dejé la llave'), Boolean, 'quoted');
  await openMaterial(browser);
  await choose(browser, 'Iris en el muelle');
  await eventually(() => shown(browser), (now) => now.used.some((use) => use.startsWith('Parte (II)')), { message: 'used' });
  // What is asked of an open interview is asked of it alone: the canon says «llave» too.
  await fillField(browser, 'Qué dice', 'llave');
  await browser.execute(() => document.querySelector('vv-canon-finder ki-input').dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', bubbles: true })));
  await eventually(() => said(browser, 'vv-canon-finder .count'), (now) => now.join() === '1 línea', { message: 'its own line alone' });
  await choose(browser, 'Iris en el muelle');
  await browser.execute(() => document.querySelector('vv-canon-reader .line').focus());
  await key(browser, 'Enter', true);
  await until(browser, () => !document.querySelector('vv-canon') && document.querySelector('.ProseMirror')?.textContent.includes('Dejé la llave'), Boolean, 'the text');

  // Taken out, the quote keeps its link as written and reads as words.
  const drawn = () => getComputedStyle(document.querySelector('.ProseMirror a[href*="material/"]')).cursor;
  await openMaterial(browser);
  await choose(browser, 'Iris en el muelle');
  await press(browser, 'Quitar', 'vv-material-used');
  await press(browser, 'Quitar', 'vv-material-used ki-dialog');
  await eventually(() => documents(browser), (names) => !names.includes('Iris en el muelle'), { message: 'taken out' });
  await openBranch(browser, 'Parte (II)');
  await until(browser, drawn, (cursor) => cursor === 'text', 'the source without link');
}));

test('E163 · a line corrected or underlined leaves the reader as it was, with her place and the keys', () => inMaterial(async (browser) => {
  await openMaterial(browser);
  const long = Array.from({ length: 110 }, (_, at) => `[${String(Math.floor(at / 60)).padStart(2, '0')}:${String(at % 60).padStart(2, '0')}] Iris: Marea ${at + 1}.`).join('\n');
  await chooseFile(browser, 'Iris sin fin.txt', Buffer.from(`${long}\n`), 'text/plain');
  await titled(browser, 'Iris sin fin');
  // The hundredth line, far below the first screen: who it is said to is corrected there.
  const far = () => browser.execute(() => {
    const scroller = document.querySelector('vv-canon-reader .lines');
    const line = [...document.querySelectorAll('vv-canon-reader .row')].find((row) => row.textContent.includes('Marea 100.'));
    const [box, seen] = [line?.getBoundingClientRect(), scroller?.getBoundingClientRect()];
    return { scrolled: scroller?.scrollTop ?? 0, inView: Boolean(box && box.top < seen.bottom && box.bottom > seen.top), words: line?.textContent.replace(/\s+/g, ' ').trim() ?? '' };
  });
  await until(browser, () => {
    const line = [...document.querySelectorAll('vv-canon-reader .row')].find((row) => row.textContent.includes('Marea 100.'));
    line?.scrollIntoView({ block: 'center' });
    line?.querySelector('.tools ki-button').click();
    return Boolean(line);
  }, Boolean, 'the line editor');
  await fillField(browser, 'A quién habla', 'Nora', 'vv-line-editor');
  await press(browser, 'Guardar', 'vv-line-editor');
  const corrected = await eventually(far, (now) => now.words.includes('Nora'), { message: 'the line corrected' });
  assert.ok(corrected.inView && corrected.scrolled > 0, `the reader went back to the top: ${JSON.stringify(corrected)}`);

  await chooseFile(browser, 'Tabla de mareas.pdf', pdfOf(['La pleamar es a las nueve.', 'La bajamar es a las tres.']), 'application/pdf');
  await titled(browser, 'Tabla de mareas');
  await eventually(() => said(browser, 'vv-canon-reader .line'), (now) => now.length === 2, { message: 'the two lines' });
  await browser.execute(() => document.querySelectorAll('vv-canon-reader .line')[1].focus());
  await key(browser, 'u', true);
  await eventually(() => said(browser, 'vv-canon-reader .said.under'), (now) => now.length === 1, { message: '⌘U underlines' });
  await key(browser, 'ArrowUp');
  assert.equal(await browser.execute(() => [...document.querySelectorAll('vv-canon-reader .line')].indexOf(document.activeElement)), 0, 'the arrows go on from the line she underlined');
}));

test('E163 · taking out a thing says so when where it is used cannot be read', () => inMaterial(async (browser) => {
  await openMaterial(browser);
  await chooseFile(browser, 'Iris en el muelle.txt', Buffer.from(INTERVIEW), 'text/plain');
  await titled(browser, 'Iris en el muelle');
  await eventually(() => said(browser, 'vv-material-used h2'), (now) => now.join() === 'Iris en el muelle', { message: 'its detail' });
  await refuseNext(browser, 'material_usage');
  await press(browser, 'Quitar', 'vv-material-used');
  await eventually(() => said(browser, 'vv-material-used [role="status"]'), (now) => now.length === 1 && now[0].startsWith('No se ha podido'), { message: 'it says it could not' });
  assert.ok((await documents(browser)).includes('Iris en el muelle'), 'and it is still there');
}));

test('E163 · a link with no connection is kept and its text arrives later; the page opened is the one kept', async () => {
  const port = await new Promise((done) => {
    const probe = createServer().listen(0, '127.0.0.1', () => {
      const free = probe.address().port;
      probe.close(() => done(free));
    });
  });
  const host = `127.0.0.1:${port}`;
  const space = canonSpace();
  const out = mkdtempSync(path.join(tmpdir(), 'vivarium-opened-'));
  const log = path.join(out, 'opened.log');
  const server = createServer((_, response) => {
    response.writeHead(200, { 'content-type': 'text/html; charset=utf-8' });
    response.end(PAGE);
  });
  let app;
  try {
    app = await launchApp(space, { env: { VIVARIUM_DEBUG_MATERIAL_HOST: host, VIVARIUM_DEBUG_OPENER_LOG: log } });
    const { browser } = app;
    await openWork(browser);
    await openBranch(browser, 'Parte (II)');
    await openMaterial(browser);
    await addLink(browser, `http://${host}/mareas`);
    await titled(browser, host.split(':')[0]);
    await eventually(() => said(browser, 'vv-canon .note'), (now) => now.join().includes('el texto llega después'), { message: 'waiting for its text' });
    await new Promise((done) => server.listen(port, '127.0.0.1', done));
    await press(browser, 'Volver a guardarla', 'vv-canon-head');
    await eventually(() => shown(browser), (now) => now.lines.some((line) => line.includes('luna nueva')), { message: 'the text arrived' });
    await press(browser, 'Abrir la página', 'vv-canon-head');
    await eventually(() => (existsSync(log) ? readFileSync(log, 'utf8') : ''), (text) => text.includes(`http://${host}/mareas`), { message: 'the address opened' });
    assert.equal(readFileSync(log, 'utf8').split(`http://${host}/mareas`).length, 2);
  } finally {
    await app?.close();
    server.closeAllConnections();
    server.close();
    removeSpace(space);
    removeSpace(out);
  }
});
