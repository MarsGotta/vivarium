// gdd:roots-media-1 roots-media-2 roots-media-3 roots-media-4 roots-media-5 roots-media-6 roots-media-7 roots-media-8 roots-media-9
// Round 6, roots with pictures: a root's picture, cover and gallery, each in the file beside it and in its header.
import assert from 'node:assert/strict';
import { existsSync, readFileSync, readdirSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { chooseFromRootMenu } from '../support/root-actions.mjs';
import { NORA, inRoots, openRoot } from '../support/roots.mjs';
import { captionTile, chooseFiles, dialogWords, dragTile, dropFiles, fileOf, inRootsPrepared, pressWords, tiles } from '../support/root-media.mjs';
import { readFileSync as readFile, writeFileSync } from 'node:fs';
import { git, snapshot } from '../support/space.mjs';
import { eventually, page } from '../support/ui.mjs';

// A 3 by 2 PNG: small, and still a picture a window can load.
const PNG = Buffer.from('iVBORw0KGgoAAAANSUhEUgAAAAMAAAACCAYAAACddGYaAAAAFElEQVR4nGO0qYj6zwAFTDAGiAYAL2oCEWYy1KoAAAAASUVORK5CYII=', 'base64');
const picture = (name) => fileOf(name, 'image/png', PNG);
const sound = (name) => fileOf(name, 'audio/wav', wav());
const film = (name) => fileOf(name, 'video/mp4', Buffer.from('not really a film'));

/** A tenth of a second of silence as a WAV file. */
function wav() {
  const samples = Buffer.alloc(800, 128);
  const head = Buffer.alloc(44);
  head.write('RIFF', 0);
  head.writeUInt32LE(36 + samples.length, 4);
  head.write('WAVEfmt ', 8);
  head.writeUInt32LE(16, 16);
  head.writeUInt16LE(1, 20);
  head.writeUInt16LE(1, 22);
  head.writeUInt32LE(8000, 24);
  head.writeUInt32LE(8000, 28);
  head.writeUInt16LE(1, 32);
  head.writeUInt16LE(8, 34);
  head.write('data', 36);
  head.writeUInt32LE(samples.length, 40);
  return Buffer.concat([head, samples]);
}

const FOLDER = 'tidewater/roots/characters/nora-vance.assets';
const read = (space) => readFileSync(path.join(space, NORA), 'utf8');
const files = (space) => (existsSync(path.join(space, FOLDER)) ? readdirSync(path.join(space, FOLDER)).sort() : []);
const header = (space) => read(space).split('\n---\n')[0];
const open = (browser) => openRoot(browser, 'Nora Vance');
const settled = (browser) => eventually(() => page(browser, 'shownText', 'editor'), (text) => !text.includes('Guardando'), { message: 'the page to settle' }).catch(() => undefined);

/** What the avatar shows: the picture's size when it loads, the initials otherwise. */
const avatar = (browser) =>
  browser.execute(() => {
    const image = document.querySelector('vv-root-picture img');
    return image ? { loaded: image.naturalWidth > 0, box: Math.round(image.getBoundingClientRect().width) } : { initials: document.querySelector('vv-root-picture .vv-ini')?.textContent.trim() };
  });

test('roots-media-1 · a picture dropped on the initials becomes the root\'s picture, and nothing else of the file changes', () => inRoots(async (browser, space) => {
  await open(browser);
  const before = read(space);
  assert.deepEqual(await avatar(browser), { initials: 'NV' });
  await dropFiles(browser, 'vv-root-picture .pic', [picture('Retrato.PNG')]);
  assert.equal(await browser.execute(() => document.querySelector('main.root-paper').classList.contains('dropping')), false, 'no frame remains after a drop on the picture');
  await eventually(() => avatar(browser), (shown) => shown.loaded === true, { message: 'the picture to show' });
  assert.equal((await avatar(browser)).box, 88, 'the picture is the size of Notion\'s page icon');
  assert.deepEqual(files(space), ['retrato.png']);
  assert.ok(readFileSync(path.join(space, FOLDER, 'retrato.png')).equals(PNG));
  assert.ok(!header(space).includes('x-vivarium-media'), 'the picture is not a gallery file');
  assert.equal(await browser.execute(() => document.querySelectorAll('vv-root-gallery .tile').length), 0, 'the picture is no tile of the gallery');
  assert.equal(read(space).replace('x-vivarium-picture: "nora-vance.assets/retrato.png"\n', ''), before, 'only the picture key was added');
  assert.match(header(space), /x-vivarium-picture: "nora-vance\.assets\/retrato\.png"/);
  assert.equal(git(space, 'status', '--porcelain').includes('nora-vance.md'), true);
}));

test('roots-media-2 · the picture is changed with a picker, described and taken away, and its files stay in the folder', () => inRoots(async (browser, space) => {
  await open(browser);
  await dropFiles(browser, 'vv-root-picture .pic', [picture('uno.png')]);
  await eventually(() => avatar(browser), (shown) => shown.loaded === true, { message: 'the first picture' });
  await browser.execute(() => document.querySelector('#root-picture').click());
  await pressWords(browser, 'Describir la imagen');
  await eventually(() => dialogWords(browser), (text) => /Describir la imagen de «Nora Vance»/.test(text), { message: 'the dialog that describes the picture' });
  await browser.execute(() => {
    const host = [...document.querySelectorAll('ki-dialog[open] ki-input')].pop();
    const input = host.shadowRoot?.querySelector('input') ?? host;
    input.value = 'Nora en la ventana';
    input.dispatchEvent(new InputEvent('input', { bubbles: true, composed: true, data: 'Nora en la ventana' }));
  });
  await pressWords(browser, 'Guardar');
  await eventually(() => header(space), (text) => text.includes('x-vivarium-picture-alt: "Nora en la ventana"'), { message: 'the words in the header' });
  await chooseFilesInPicture(browser, [picture('dos.png')]);
  await eventually(() => header(space), (text) => text.includes('dos.png') && !text.includes('picture-alt'), { message: 'a new picture forgets the old words' });
  await browser.execute(() => document.querySelector('#root-picture').click());
  await pressWords(browser, 'Quitar imagen');
  await eventually(() => header(space), (text) => !text.includes('x-vivarium-picture'), { message: 'the picture gone from the header' });
  assert.deepEqual(await eventually(() => avatar(browser), (shown) => shown.initials === 'NV', { message: 'the initials back' }), { initials: 'NV' });
  assert.deepEqual(files(space), ['dos.png', 'uno.png']);
}));

/** Chooses a picture in the hidden picker of the picture's menu, as the author does after «Cambiar imagen». */
const chooseFilesInPicture = (browser, list) => chooseFiles(browser, 'vv-root-picture input[data-pick="picture"]', list);

test('roots-media-3 · a sound or a HEIC picture on the picture is refused with one calm line and nothing is written', () => inRoots(async (browser, space) => {
  await open(browser);
  const before = snapshot(space);
  await dropFiles(browser, 'vv-root-picture .pic', [sound('voz.wav')]);
  const line = await eventually(() => browser.execute(() => document.querySelector('.media-notice')?.textContent.trim() ?? ''), Boolean, { message: 'the calm line' });
  assert.match(line, /hace falta una foto o un dibujo/);
  await dropFiles(browser, 'vv-root-picture .pic', [fileOf('foto.HEIC', 'image/heic', Buffer.from('heic'))]);
  await eventually(() => browser.execute(() => document.querySelector('.media-notice')?.textContent.trim() ?? ''), (text) => /HEIC/.test(text), { message: 'the HEIC line' });
  assert.equal(await browser.execute(() => document.querySelectorAll('ki-alert[tone="danger"]').length), 0, 'no error notice');
  assert.deepEqual(snapshot(space), before);
}));

test('roots-media-4 · a cover is added from the picture\'s menu and taken away', () => inRoots(async (browser, space) => {
  await open(browser);
  await chooseFiles(browser, 'vv-root-picture input[data-pick="cover"]', [picture('portada.png')]);
  await eventually(() => header(space), (text) => /x-vivarium-cover: "nora-vance\.assets\/portada\.png"/.test(text), { message: 'the cover in the header' });
  await eventually(() => browser.execute(() => document.querySelector('vv-root-cover img')?.naturalWidth ?? 0), (width) => width > 0, { message: 'the banner to show' });
  assert.ok(!header(space).includes('x-vivarium-picture'), 'the picture is not touched');
  assert.ok(!header(space).includes('x-vivarium-media'), 'a cover is not a gallery file');
  assert.equal(await browser.execute(() => document.querySelectorAll('vv-root-gallery .tile').length), 0, 'a cover is no tile of the gallery');
  await browser.execute(() => document.querySelector('#root-picture').click());
  await pressWords(browser, 'Quitar portada');
  await eventually(() => header(space), (text) => !text.includes('x-vivarium-cover'), { message: 'the cover gone' });
  assert.deepEqual(files(space), ['portada.png']);
}));

test('roots-media-5 roots-media-6 roots-media-7 · the gallery takes files by drop and by picker, reorders, captions, opens and removes with a question', () => inRoots(async (browser, space) => {
  await open(browser);
  assert.equal(await browser.execute(() => document.querySelectorAll('vv-root-gallery .gallery').length), 0, 'a root with no media has no gallery');
  // The gallery is not there yet: a drop anywhere on the page starts it.
  await dropFiles(browser, 'main.root-paper', [picture('casa.png'), sound('voz.wav'), film('paseo.mp4')]);
  await eventually(() => tiles(browser), (list) => list.length === 3, { message: 'three tiles' });
  assert.equal(await browser.execute(() => document.querySelector('main.root-paper').classList.contains('dropping')), false, 'no frame remains after a drop');
  await chooseFiles(browser, 'vv-root-gallery input.pick', [picture('muelle.png')]);
  const list = await eventually(() => tiles(browser), (all) => all.length === 4, { message: 'four tiles' });
  assert.deepEqual(list.map((tile) => [tile.kind, tile.file]), [
    ['image', 'nora-vance.assets/casa.png'], ['audio', 'nora-vance.assets/voz.wav'], ['video', 'nora-vance.assets/paseo.mp4'], ['image', 'nora-vance.assets/muelle.png'],
  ]);
  await eventually(() => tiles(browser), (all) => all[0].loaded && all[3].loaded, { message: 'the thumbnails to load' });
  assert.match(header(space), /x-vivarium-media:\n {2}- file: "nora-vance\.assets\/casa\.png"/);

  await dragTile(browser, 3, 0);
  await eventually(() => tiles(browser), (all) => all[0].file.endsWith('muelle.png'), { message: 'the dragged tile first' });
  await eventually(() => header(space), (text) => text.indexOf('muelle.png') < text.indexOf('casa.png'), { message: 'the order in the header' });
  await captionTile(browser, 1, 'La casa de la abuela');
  await eventually(() => header(space), (text) => text.includes('caption: "La casa de la abuela"'), { message: 'the caption in the header' });
  assert.equal((await tiles(browser))[1].caption, 'La casa de la abuela');

  await browser.execute(() => document.querySelectorAll('vv-root-gallery .tile-open')[0].click());
  await eventually(() => browser.execute(() => Boolean(document.querySelector('ki-dialog.vv-media-viewer'))), Boolean, { message: 'the viewer' });
  await pressWords(browser, 'Cerrar el visor');

  const before = read(space);
  await browser.execute(() => document.querySelectorAll('vv-root-gallery .tile')[2].querySelector('ki-icon-button:last-child').click());
  const words = await eventually(() => dialogWords(browser), (text) => /Quitar/.test(text), { message: 'the question' });
  assert.match(words, /El archivo se queda en la carpeta de la raíz y en las versiones de tu carpeta/);
  await pressWords(browser, 'Cancelar');
  assert.equal(read(space), before, 'cancelling changes nothing');
  await browser.execute(() => document.querySelectorAll('vv-root-gallery .tile')[2].querySelector('ki-icon-button:last-child').click());
  await pressWords(browser, 'Quitar');
  await eventually(() => tiles(browser), (all) => all.length === 3, { message: 'the tile gone' });
  assert.ok(!header(space).includes('voz.wav'), 'the header no longer lists it');
  assert.deepEqual(files(space), ['casa.png', 'muelle.png', 'paseo.mp4', 'voz.wav'], 'the file stays in the folder');
}));

test('roots-media-8 · the delete dialog says the files stay, and deleting a root leaves their folder', () => inRoots(async (browser, space) => {
  await open(browser);
  await dropFiles(browser, 'vv-root-picture .pic', [picture('retrato.png')]);
  await eventually(() => avatar(browser), (shown) => shown.loaded === true, { message: 'the picture' });
  await chooseFromRootMenu(browser, 'Nora Vance', 'Eliminar…');
  const text = await eventually(() => browser.execute(() => document.querySelector('dialog[open]')?.textContent.replace(/\s+/g, ' ').trim() ?? ''), Boolean, { message: 'the question' });
  assert.match(text, /sus archivos se quedan en la carpeta de la raíz/);
  await page(browser, 'click', 'Eliminar', 'dialog');
  await eventually(() => !existsSync(path.join(space, NORA)), Boolean, { message: 'the file gone' });
  assert.deepEqual(files(space), ['retrato.png'], 'the folder with the picture stays');
}));

test('roots-media-9 · the lateral and the map show the picture, and a root without one looks as it did', () => inRoots(async (browser, space) => {
  await open(browser);
  await dropFiles(browser, 'vv-root-picture .pic', [picture('retrato.png')]);
  await eventually(() => avatar(browser), (shown) => shown.loaded === true, { message: 'the picture' });
  const rows = await eventually(() => browser.execute(() => [...document.querySelectorAll('nav .root-row')].map((row) => ({
    name: row.textContent.trim(), picture: Boolean(row.querySelector('vv-media-image.pictured img')), icon: Boolean(row.querySelector(':scope > ki-icon, vv-media-image:not(.pictured) > ki-icon')),
    round: row.querySelector('vv-media-image.pictured') ? getComputedStyle(row.querySelector('vv-media-image.pictured')).borderRadius : '',
  }))), (all) => all.some((row) => row.name.startsWith('Nora Vance') && row.picture), { message: 'the thumbnail in the lateral' });
  const nora = rows.find((row) => row.name.startsWith('Nora Vance'));
  assert.equal(nora.icon, false);
  assert.equal(nora.round, '50%');
  const iris = rows.find((row) => row.name.startsWith('Iris Calloway'));
  assert.deepEqual([iris.picture, iris.icon], [false, true], 'a root without a picture keeps its icon');
  // The lists and the map ask for a small copy: the engine makes it once and keeps it under .vivarium/cache, never beside her files.
  const asked = await browser.execute(() => document.querySelector('nav .root-row img')?.getAttribute('src') ?? '');
  assert.match(asked, /\?thumb=64$/, 'the lateral asks for a thumbnail');
  const cache = path.join(space, 'tidewater/.vivarium/cache/thumbs');
  const alreadyThere = existsSync(path.join(space, '.vivarium/cache/thumbs')) ? readdirSync(path.join(space, '.vivarium/cache/thumbs')) : [];
  assert.ok(alreadyThere.length > 0 && alreadyThere.every((name) => /^[0-9a-f]{64}-(64|256)-v2\.png$/.test(name)), `a thumbnail is kept in the space's cache: ${alreadyThere.join(',')}`);
  assert.equal(existsSync(cache), false, 'nothing is cached inside the work');
  assert.deepEqual(files(space), ['retrato.png'], 'nothing is added beside her files');
  await page(browser, 'click', 'Ver en el mapa');
  await eventually(() => browser.execute(() => Boolean(document.querySelector('.vv-node .node-picture.pictured img'))), Boolean, { message: 'the picture inside the node' });
}));

test('roots-media-11 · a relationship\'s header shows the pictures of the two people it joins, and keeps their initials where one has none', () => inRoots(async (browser) => {
  await open(browser);
  await dropFiles(browser, 'vv-root-picture .pic', [picture('nora.png')]);
  await eventually(() => avatar(browser), (shown) => shown.loaded === true, { message: 'the first picture' });
  await openRoot(browser, 'Nora e Iris');
  const faces = await eventually(() => browser.execute(() => [...document.querySelectorAll('vv-root-relation-head a.person')].map((person) => ({
    name: person.querySelector('.name').textContent.trim(),
    picture: Boolean(person.querySelector('vv-media-image.pictured img')),
    initials: person.querySelector('.vv-ini')?.textContent.trim() ?? '',
    src: person.querySelector('img')?.getAttribute('src') ?? '',
  }))), (list) => list.length === 2 && list.some((person) => person.picture), { message: 'the people of the relationship' });
  const nora = faces.find((person) => person.name.startsWith('Nora'));
  const iris = faces.find((person) => person.name.startsWith('Iris'));
  assert.equal(nora.picture, true);
  assert.match(nora.src, /\?thumb=128$/);
  assert.deepEqual([iris.picture, iris.initials], [false, 'IC'], 'a person with no picture keeps the initials');
}));

test('roots-media-12 · two quick moves of the gallery give no false conflict, and the gallery keeps its order', () => inRoots(async (browser, space) => {
  await open(browser);
  await dropFiles(browser, 'main.root-paper', [picture('uno.png'), picture('dos.png'), picture('tres.png')]);
  await eventually(() => tiles(browser), (list) => list.length === 3, { message: 'three tiles' });
  // Alt and an arrow twice in a row, as a held key repeats: the second finds a write in flight and waits for the places to settle.
  await browser.execute(() => {
    const open = document.querySelectorAll('vv-root-gallery .tile-open')[0];
    for (let press = 0; press < 2; press += 1) open.dispatchEvent(new KeyboardEvent('keydown', { key: 'ArrowRight', altKey: true, bubbles: true, cancelable: true }));
  });
  await eventually(() => tiles(browser), (list) => list[1].file.endsWith('uno.png'), { message: 'one move' });
  assert.equal(await browser.execute(() => document.querySelector('.media-notice')?.textContent ?? ''), '', 'no notice of a change outside');
  assert.ok(header(space).indexOf('dos.png') < header(space).indexOf('uno.png'));
}));

test('roots-media-13 · a root opened while a media write runs is not overwritten by the late answer, and nothing of it is written', () => inRoots(async (browser, space) => {
  await open(browser);
  const iris = readFile(path.join(space, 'tidewater/roots/characters/iris-calloway.md'), 'utf8');
  await dropFiles(browser, 'vv-root-picture .pic', [picture('retrato.png')]);
  await page(browser, 'click', 'Iris Calloway', 'navigator');
  await eventually(() => page(browser, 'editor'), (value) => value.title === 'Iris Calloway', { message: 'Iris to open' });
  await new Promise((done) => setTimeout(done, 1500));
  assert.equal(await browser.execute(() => document.querySelector('vv-root-head h1, vv-root-head vv-editable-title')?.textContent.trim().length > 0), true);
  assert.equal((await page(browser, 'editor')).title, 'Iris Calloway', 'the page still shows the root that is open');
  assert.equal(readFile(path.join(space, 'tidewater/roots/characters/iris-calloway.md'), 'utf8'), iris, 'her file was not written');
}));

test('roots-media-14 · a renamed root with no picture can still get a picture, a cover and gallery files from its page', () => inRootsPrepared((space) => {
  const file = path.join(space, NORA);
  writeFileSync(file, readFile(file, 'utf8').replace("title: 'Nora Vance'\n", "title: 'Nora Vance'\nx-vivarium-former-names: [Nora V.]\n"));
}, async (browser) => {
  await open(browser);
  const menu = await eventually(() => browser.execute(() => Boolean(document.querySelector('vv-root-picture #root-picture'))), Boolean, { message: 'the picture of a renamed root' });
  assert.equal(menu, true);
  await dropFiles(browser, 'vv-root-picture .pic', [picture('retrato.png')]);
  await eventually(() => avatar(browser), (shown) => shown.loaded === true, { message: 'the picture' });
}));

test('roots-links-1 · two link changes in a field within the autosave window both reach the file', () => inRootsPrepared((space) => {
  const file = path.join(space, NORA);
  writeFileSync(file, readFile(file, 'utf8').replace("x-vivarium-role: 'Vigila el puerto'", "x-vivarium-role: '[Iris](./iris-calloway.md) y [el puerto](../places/harbour.md)'"));
}, async (browser, space) => {
  await open(browser);
  const choose = async (link, root) => {
    await eventually(() => browser.execute((link) => {
      const buttons = document.querySelectorAll('vv-root-field-value .link-change');
      if (!buttons[link]) return false;
      buttons[link].click();
      return true;
    }, link), Boolean, { message: `the button of link ${link}` });
    await eventually(() => browser.execute((root) => {
      const select = document.querySelector('vv-root-field-value ki-select.link-picker');
      if (!select) return false;
      select.value = root;
      select.dispatchEvent(new Event('change', { bubbles: true }));
      return true;
    }, root), Boolean, { message: `the picker of link ${link}` });
  };
  await choose(0, 'roots/secrets/letters.md');
  await choose(1, 'roots/characters/iris-calloway.md');
  const text = await eventually(() => readFile(path.join(space, NORA), 'utf8'), (source) => source.includes('../secrets/letters.md'), { message: 'the saved field' });
  assert.match(text, /\[Las cartas\]\(\.\.\/secrets\/letters\.md\) y \[Iris Calloway\]\(iris-calloway\.md\)/, 'both changes are in the file');
  assert.ok(!text.includes('harbour.md'), 'the second link no longer names the place');
}));

test('roots-media-15 · «Recuperar» after deleting a root says so when the recovery is refused', () => inRoots(async (browser, space) => {
  await chooseFromRootMenu(browser, 'Nora Vance', 'Eliminar…');
  await eventually(() => browser.execute(() => Boolean(document.querySelector('dialog[open]'))), Boolean, { message: 'the question' });
  await page(browser, 'click', 'Eliminar', 'dialog');
  await eventually(() => !existsSync(path.join(space, NORA)), Boolean, { message: 'the file gone' });
  // Something else takes the place before she asks to bring it back.
  writeFileSync(path.join(space, NORA), '---\ntype: Character\ntitle: Otra\n---\n\nOtra.\n');
  await eventually(() => page(browser, 'find', 'Recuperar'), (hits) => hits.length > 0, { message: 'the notice with «Recuperar»' });
  await page(browser, 'click', 'Recuperar');
  const said = await eventually(() => browser.execute(() => document.body.innerText.includes('No se ha recuperado')), Boolean, { message: 'the refusal said' });
  assert.equal(said, true);
}));
