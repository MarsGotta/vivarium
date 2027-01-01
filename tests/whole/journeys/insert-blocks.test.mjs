// The menu that inserts a block (P20; E66, E67; boards Insertar, InsertarEstados and InsertarBloques), in the built app: what it
// offers in a part and in a document, how it searches, what each block leaves in the file, and what is not published.
import assert from 'node:assert/strict';
import { writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { setTimeout as sleep } from 'node:timers/promises';
import { launchApp } from '../support/app.mjs';
import { openPart } from '../support/appearance.mjs';
import { hoverBlock, menuLabels, openMenu, chooseEntry, press } from '../support/blocks.mjs';
import { showText } from '../support/document-views.mjs';
import { DATA, MEDIA, TEXT, chosen, groups, offered, typeKeys } from '../support/insert.mjs';
import { clipboard, saveClipboard } from '../support/pasteboard.mjs';
import { PART_2 } from '../support/paths.mjs';
import { git, makeSpace, removeSpace, text } from '../support/space.mjs';
import { FILES } from '../support/work-documents.mjs';
import { functionSpace } from '../support/story-function.mjs';
import { eventually, openBranch, openWork, page } from '../support/ui.mjs';

const SEED = 'tidewater/zeed.md';

/** A space whose work has its Semilla written. */
function seeded() {
  const space = makeSpace();
  writeFileSync(path.join(space, SEED), FILES['zeed.md']);
  git(space, 'add', '-A');
  git(space, 'commit', '-qm', 'Semilla');
  return space;
}

async function start(t, { space = makeSpace(), open = openPart } = {}) {
  t.after(() => removeSpace(space));
  const app = await launchApp(space);
  t.after(() => app.close());
  await open(app.browser);
  return { space, browser: app.browser };
}

/** The Semilla in the editor, which is a document of the work. */
async function openSeed(browser, { enter = true } = {}) {
  if (enter) await openWork(browser);
  await page(browser, 'click', 'Raíces', 'navigator');
  await sleep(300);
  await page(browser, 'click', 'Semilla', 'navigator');
  await showText(browser);
  await eventually(() => page(browser, 'editor'), (editor) => editor.exists && editor.title === 'Semilla', { message: 'the Semilla open' });
}

/** A new line at the end of the text. */
async function newLine(browser) {
  await page(browser, 'caret', -1, 'end');
  await sleep(120);
  await browser.keys('Enter');
}

/** The file, once what is expected has reached it. */
const saved = (space, file, words) => eventually(() => text(space, file), (now) => now.includes(words), { timeout: 12_000, message: `${words} in the file` });
const last = (browser) => browser.execute(() => document.querySelector('.vv-prose').lastElementChild.textContent);
const undo = async (browser) => {
  await browser.keys(['Meta', 'z']);
  await sleep(300);
};

test('insert-1 · E66: a hyphen that opens a paragraph of a part writes the dash of a dialogue, Cmd+Z gives the hyphen back, and in a document it starts a list', async (t) => {
  const { space, browser } = await start(t, { space: seeded() });
  const original = text(space, PART_2);
  await newLine(browser);
  await typeKeys(browser, '-¿Vas a subir?');
  assert.equal(await last(browser), '—¿Vas a subir?');
  await browser.keys('Enter');
  await typeKeys(browser, '- ');
  assert.equal(await last(browser), '—', 'the space after the hyphen writes nothing');
  await undo(browser);
  assert.equal((await last(browser)).trimEnd(), '-', 'Cmd+Z gives back what was typed');
  await browser.execute(() => document.execCommand('delete'));
  const part = await saved(space, PART_2, '—¿Vas a subir?');
  assert.ok(part.startsWith(original.trimEnd()), 'the rest of the part keeps its bytes');
  assert.equal(await browser.execute(() => document.querySelectorAll('.vv-prose ul').length), 0);
  await openSeed(browser, { enter: false });
  await newLine(browser);
  await typeKeys(browser, '- El muelle');
  assert.equal(await browser.execute(() => document.querySelector('.vv-prose').lastElementChild.localName), 'ul');
  // A line alone with a hyphen would be read back as dialogue: a list of one item takes the asterisk.
  await saved(space, SEED, '* El muelle');
});

test('insert-2 · E67: a list of tasks in a part says it is not published, «Copiar para publicar» leaves it out and says so, and it stays in the part', async (t) => {
  const { space, browser } = await start(t);
  const restore = await saveClipboard();
  t.after(restore);
  const original = text(space, PART_2);
  await newLine(browser);
  await typeKeys(browser, '/tareas');
  assert.deepEqual(await offered(browser), ['Lista de tareas']);
  await browser.keys('Enter');
  await typeKeys(browser, 'Repasar la verja');
  const mark = () => browser.execute(() => {
    const card = document.querySelector('.vv-prose .vv-work');
    return card && [card.dataset.work, getComputedStyle(card, '::after').content.replaceAll('"', ''), card.querySelector('li p').textContent];
  });
  assert.deepEqual(await mark(), ['No sale al publicar', 'No sale al publicar', 'Repasar la verja']);
  const file = await saved(space, PART_2, '- [ ] Repasar la verja');
  assert.equal(file, `${original.trimEnd()}\n\n- [ ] Repasar la verja\n`);
  await page(browser, 'click', 'Más acciones del ciclo', 'titleBar');
  await eventually(() => page(browser, 'find', 'Copiar el texto para publicar', null), (hits) => hits.length > 0, { message: 'the entry that copies' });
  await page(browser, 'click', 'Copiar el texto para publicar', null);
  await eventually(() => page(browser, 'shownText', null), (shown) => shown?.includes('Texto copiado, sin 1 lista de tareas'), { message: 'the notice of what was left out' });
  const { plain, html } = clipboard();
  assert.ok(plain.includes('Durante un rato') && !plain.includes('Repasar la verja') && !html.includes('Repasar la verja'), 'the copy has the prose and not the list');
  assert.equal(text(space, PART_2), file, 'copying changes nothing');
  assert.equal((await mark())[2], 'Repasar la verja');
});

test('insert-3 · the menu searches without accents and by similar words; with no such block it offers a root or leaves the words, and a space after «/» closes it', async (t) => {
  const { space, browser } = await start(t);
  await newLine(browser);
  const search = async (words) => {
    await typeKeys(browser, `/${words}`);
    const rows = await offered(browser);
    for (let at = 0; at <= words.length; at += 1) await browser.execute(() => document.execCommand('delete'));
    return rows;
  };
  assert.deepEqual(await search('gráf'), ['Gráfica de barras', 'Gráfica horizontal', 'Gráfica de líneas', 'Gráfica de anillo']);
  assert.deepEqual(await search('graf'), await search('gráf'));
  assert.deepEqual(await search('dibujo'), ['Imagen']);
  assert.ok((await search('base de datos')).includes('Vista de raíces'));
  assert.deepEqual(await search(' tabla'), [], 'a space after the slash is a sentence, not a search');
  await typeKeys(browser, '/bicicleta');
  assert.equal(await browser.execute(() => document.querySelector('.slash-menu .vv-ins-none').textContent), 'Ningún bloque se llama «bicicleta».');
  assert.deepEqual(await offered(browser), ['Crear la raíz «bicicleta»…', 'Dejarlo como texto']);
  await browser.keys('ArrowDown');
  await browser.keys('Enter');
  assert.deepEqual(await offered(browser), []);
  assert.equal(await last(browser), '/bicicleta', 'the words stay as they were typed');
  await saved(space, PART_2, '\n\n/bicicleta\n');
});

test('insert-4 · «@» writes the name of a root as it is, and «[[» a link to another part that opens from the file', async (t) => {
  const { space, browser } = await start(t, { space: functionSpace() });
  await newLine(browser);
  await typeKeys(browser, 'Vio a @nor');
  assert.deepEqual(await offered(browser), ['Nora']);
  await browser.keys('Enter');
  assert.equal(await last(browser), 'Vio a Nora');
  await typeKeys(browser, ' en [[');
  const parts = await eventually(() => offered(browser), (rows) => rows.length > 0, { message: 'the parts to link to' });
  assert.ok(parts.includes('Parte (I)'), parts.join(' | '));
  await typeKeys(browser, 'parte (i)');
  assert.equal((await offered(browser))[0], 'Parte (I)');
  await browser.keys('Enter');
  const file = await saved(space, PART_2, 'Vio a Nora en [');
  assert.match(file, /Vio a Nora en \[Parte \(I\)\]\(part-1\.md\)\n/);
});

test('insert-5 · a notice, a folding block and a table are kept as any reader of Markdown knows them, and a table grows and shrinks from its foot', async (t) => {
  const { space, browser } = await start(t, { space: seeded(), open: openSeed });
  const original = text(space, SEED).trimEnd();
  await newLine(browser);
  await typeKeys(browser, '! La lonja cierra a las ocho.');
  await browser.keys(['Enter', 'Enter']);
  await typeKeys(browser, '/desplegable');
  await browser.keys('Enter');
  await typeKeys(browser, 'Quién va');
  await browser.keys('Enter');
  await typeKeys(browser, 'Nora y Theo.');
  const folded = '> [!NOTE]\n> La lonja cierra a las ocho.\n\n<details>\n<summary>Quién va</summary>\n\nNora y Theo.\n\n</details>\n';
  assert.equal(await saved(space, SEED, '</details>'), `${original}\n\n${folded}`);
  assert.equal(await browser.execute(() => document.querySelectorAll('.vv-prose .vv-work').length), 0, 'a document has no mark: nothing of it is published');
  await page(browser, 'caret', 0, 'end');
  await browser.keys('Enter');
  await typeKeys(browser, '/tabla');
  await browser.keys('Enter');
  await typeKeys(browser, 'Hora');
  const tool = (name) => browser.execute((name) => document.querySelector(`.vv-table-foot [data-tool="${name}"]`).click(), name);
  const size = () => browser.execute(() => [...document.querySelectorAll('.vv-prose .vv-table tr')].map((row) => row.children.length));
  assert.deepEqual(await size(), [3, 3, 3]);
  assert.equal(await browser.execute(() => getComputedStyle(document.querySelector('.vv-table-foot [data-tool="deleteTable"]')).display === 'none'), false, 'with the cursor in the table its foot also takes away');
  await tool('addColumnAfter');
  await tool('addRowAfter');
  assert.deepEqual(await size(), [4, 4, 4, 4]);
  await tool('deleteColumn');
  await tool('deleteRow');
  assert.deepEqual((await size()).length, 3);
  await undo(browser);
  assert.equal((await size()).length, 4, 'and each is one step of the history');
});

test('insert-10 · a folding block that folds nothing yet has a line to write in when it is opened again', async (t) => {
  const { space, browser } = await start(t, { space: seeded(), open: openSeed });
  const original = text(space, SEED).trimEnd();
  const empty = `${original}\n\n<details>\n<summary>Quién va</summary>\n\n</details>\n`;
  writeFileSync(path.join(space, SEED), empty);
  await eventually(() => browser.execute(() => document.querySelector('.vv-prose .vv-fold-line')?.textContent), (line) => line === 'Quién va', { message: 'the folding block read from the file' });
  assert.equal(await browser.execute(() => document.querySelectorAll('.vv-prose .vv-fold-body > p').length), 1, 'a line to write in');
  await browser.execute(() => {
    const line = document.querySelector('.vv-prose .vv-fold-line');
    line.closest('[contenteditable="true"]').focus();
    getSelection().collapse(line, line.childNodes.length);
  });
  await sleep(120);
  await browser.keys('Enter');
  assert.equal(text(space, SEED), empty, 'looking at it changes nothing');
  await typeKeys(browser, 'Nora y Theo.');
  assert.equal(await saved(space, SEED, 'Nora y Theo.'), empty.replace('</summary>\n\n', '</summary>\n\nNora y Theo.\n\n'));
});

test('insert-6 · a document offers first what was used last', async (t) => {
  const { browser } = await start(t, { space: seeded(), open: openSeed });
  await newLine(browser);
  await typeKeys(browser, '/');
  assert.deepEqual(await groups(browser), ['Texto', 'Imagen y archivos', 'Datos y gráficas', 'Para la historia', 'Con ayuda']);
  assert.deepEqual((await offered(browser)).slice(0, TEXT.length + 1), [...TEXT, 'Separador']);
  assert.deepEqual((await offered(browser)).filter((block) => [...MEDIA, ...DATA].includes(block)), [...MEDIA, ...DATA]);
  await typeKeys(browser, 'aviso');
  await browser.keys('Enter');
  await typeKeys(browser, 'Ojo.');
  await browser.keys(['Enter', 'Enter']);
  await typeKeys(browser, '/');
  await eventually(() => groups(browser), (titles) => titles[0] === 'Lo último que usaste', { message: 'the blocks used last' });
  assert.equal(await chosen(browser), 'Aviso destacado');
});

test('insert-9 · the menu calls what is written as the kit of the work does: a book of poems links to a poem', async (t) => {
  const { browser } = await start(t, { space: makeSpace({ additions: [['space-additions/orillas', 'orillas']] }), open: async (browser) => {
    await openWork(browser, 'Orillas');
    await openBranch(browser, 'La orilla');
  } });
  await newLine(browser);
  await typeKeys(browser, '/enlazar');
  assert.deepEqual(await offered(browser), ['Enlazar a un poema']);
});

test('insert-7 · «Vista de raíces» asks which roots and in which form with the arrow keys, and the file says both in words', async (t) => {
  const { space, browser } = await start(t, { space: functionSpace() });
  await newLine(browser);
  await typeKeys(browser, '/vista');
  await browser.keys('Enter');
  const lists = () => browser.execute(() => [...document.querySelectorAll('.slash-menu .vv-menu')].map((menu) => [menu.querySelector('.vv-menu-label').textContent, menu.querySelector('[data-active]')?.textContent]));
  assert.deepEqual(await lists(), [['Qué raíces', 'Personajes2'], ['En qué forma', 'Tabla']]);
  await browser.keys('ArrowDown');
  await browser.keys('ArrowRight');
  await browser.keys('ArrowDown');
  assert.deepEqual((await lists()).map(([, on]) => on), ['Hilos2', 'Tablero']);
  await browser.keys('Enter');
  await saved(space, PART_2, '```vista\nraices: hilos\nforma: tablero\n```');
});

test('insert-8 · «Convertir en» keeps the words and their marks, and the file changes only that block', async (t) => {
  const { space, browser } = await start(t);
  const original = text(space, PART_2);
  await hoverBlock(browser, 1);
  await openMenu(browser);
  // P21 adds «Añadir a una raíz…», between «Convertir en» and «Comentar».
  assert.deepEqual(await menuLabels(browser), ['Convertir en', 'Añadir a una raíz…', 'Comentar', 'Solo para mí', 'Duplicar', 'Subir', 'Bajar', 'Eliminar']);
  await chooseEntry(browser, 'Convertir en');
  await chooseEntry(browser, 'Aviso destacado');
  const line = '—No hace falta que te quedes —dijo Nora.';
  assert.equal(await saved(space, PART_2, '[!NOTE]'), original.replace(line, `> [!NOTE]\n> ${line}`));
  await press(browser, 'z', ['meta']);
  await eventually(() => text(space, PART_2), (now) => now === original, { timeout: 12_000, message: 'one Cmd+Z gives the block back' });
});
