// gdd:part-cover-1 part-cover-2 part-cover-3 part-cover-4 part-cover-5 part-cover-8
// A part of the novel can carry a header image above its title (E107 to E111): dropped, pasted or chosen in the dashed box, whole above the
// text, described for who does not see it, changed or taken away with a notice that undoes it, kept as it is on a published part, told when
// its file is gone, and named at publishing as what is uploaded by hand. The text stays prose only.
import assert from 'node:assert/strict';
import { chmodSync, existsSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, renameSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { test } from 'node:test';
import { setTimeout as sleep } from 'node:timers/promises';
import { launchApp } from '../support/app.mjs';
import { answer, askToClose, KEEP_WRITING, waitForQuestion, wordsIn } from '../support/forms.mjs';
import { pngBase64 } from '../support/media.mjs';
import { clipboard, saveClipboard } from '../support/pasteboard.mjs';
import { CHAPTER_5, PART_2 } from '../support/paths.mjs';
import { openHealth } from '../support/metrics.mjs';
import { markedBytes, makePublishSpace, openDialogFromTitleBar, openPart2 } from '../support/publish.mjs';
import { git, removeSpace, splitBranch } from '../support/space.mjs';
import { eventually, expandAll, openBranch, openWork, page } from '../support/ui.mjs';
import { chooseVersionsTab, launchVersions, panelRows, touch } from '../support/versions.mjs';
import { answersHeld, slow } from '../support/waits.mjs';

const PNG = pngBase64();
const ASSETS = path.join(path.dirname(PART_2), 'part-2.assets');
const MENU = 'Más acciones del ciclo';
const DATE = '2026-12-18';
const EVERY_ACT = ['Cambiar', 'Describir', 'Mostrar en el Finder', 'Quitar'];
const NOT_AN_IMAGE = 'Ese archivo no es una imagen. Valen JPG, PNG, HEIC, GIF y WebP.';

/** What the Finder does with a file dragged over the area above the text, and dropped there; `at` names what is under the pointer. */
const dropAbove = (browser, name, type, drop = true, at = '.part') =>
  browser.execute(
    (name, type, png, drop, at) => {
      const transfer = new DataTransfer();
      transfer.items.add(new File([Uint8Array.from(atob(png), (c) => c.charCodeAt(0))], name, { type }));
      const zone = document.querySelector(at);
      const box = zone.getBoundingClientRect();
      const init = { bubbles: true, cancelable: true, dataTransfer: transfer, clientX: box.left + 100, clientY: box.top + 5 };
      zone.dispatchEvent(new DragEvent('dragover', init));
      if (drop) zone.dispatchEvent(new DragEvent('drop', init));
    },
    name,
    type,
    PNG,
    drop,
    at,
  );

/** What the area above the title shows. */
const header = (browser) =>
  browser.execute(() => {
    const host = document.querySelector('vv-part-cover');
    const text = (el) => el?.textContent.trim() ?? null;
    const image = host?.querySelector('.vv-part-cover img');
    return {
      loaded: Boolean(image && image.naturalWidth > 0),
      image: Boolean(image),
      src: image?.getAttribute('src') ?? null,
      alt: image?.getAttribute('alt') ?? null,
      acts: [...(host?.querySelectorAll('.acts ki-button') ?? [])].map(text),
      add: text(host?.querySelector('.vv-cover-add ki-button')),
      box: text(host?.querySelector('.vv-cover-box')),
      note: text(host?.querySelector('.vv-cover-note > span')),
      ways: [...(host?.querySelectorAll('.vv-cover-note ki-button') ?? [])].map(text),
      toast: text(document.querySelector('vv-notices ki-toast')),
    };
  });

const shows = (browser, ok, message) => eventually(() => header(browser), ok, { message });

/** Presses the button of the header area that carries these words. */
const press = (browser, words) =>
  eventually(
    () =>
      browser.execute((words) => {
        const found = [...document.querySelectorAll('vv-part-cover ki-button, vv-notices ki-button')].find((button) => button.textContent.trim() === words);
        found?.click();
        return Boolean(found);
      }, words),
    Boolean,
    { message: `the button «${words}»` },
  );

const fileOf = (space, part = PART_2) => readFileSync(path.join(space, part), 'utf8');
const proseOf = (source) => splitBranch(Buffer.from(source)).body;
const named = (space, ok, message, part = PART_2) => eventually(() => fileOf(space, part), ok, { message });

async function inPart(run, { published = false, env = {} } = {}) {
  const space = makePublishSpace();
  if (published) writeFileSync(path.join(space, PART_2), markedBytes(readFileSync(path.join(space, PART_2)), DATE));
  const app = await launchApp(space, { env: { VIVARIUM_DEBUG_NOW: `${DATE}T12:00:00Z`, ...env } });
  try {
    await openPart2(app.browser);
    return await run({ browser: app.browser, space });
  } finally {
    await app.close();
    removeSpace(space);
  }
}

/** Puts a picture on the open part by dropping it, and waits for it to show. */
async function put(browser, space, name = 'Faro.png') {
  await dropAbove(browser, name, 'image/png');
  await shows(browser, (state) => state.loaded, 'the header image');
  return named(space, (now) => now.includes('x-vivarium-cover'), 'the part naming its picture');
}

/** Writes the description in the card and closes it with «Listo». */
async function describe(browser, words) {
  await press(browser, 'Describir');
  await eventually(() => browser.execute(() => Boolean(document.querySelector('.vv-cover-describe textarea'))), Boolean, { message: 'the card' });
  await browser.execute((words) => {
    const field = document.querySelector('.vv-cover-describe textarea');
    field.value = words;
    field.dispatchEvent(new Event('input', { bubbles: true }));
  }, words);
  await press(browser, 'Listo');
}

test('part-cover-1 · a picture dropped above the text is the part\'s header; it is described, taken away and given back, and the text never changes', () =>
  inPart(async ({ browser, space }) => {
    const original = fileOf(space);
    assert.equal((await header(browser)).add, 'Añadir imagen de cabecera');
    await dropAbove(browser, 'Cabecera del faro.PNG', 'image/png', false, '.part .heading');
    await shows(browser, (state) => state.box === 'Suéltala aquí', 'the box under a picture dragged over the title');
    assert.equal(fileOf(space), original);
    await dropAbove(browser, 'Cabecera del faro.PNG', 'image/png', true, '.part .heading');
    const shown = await shows(browser, (state) => state.loaded, 'the header image over the title');
    assert.deepEqual(shown.acts, EVERY_ACT);
    const set = await named(space, (now) => now.includes('x-vivarium-cover'), 'the part naming its picture');
    assert.match(set, /x-vivarium-cover: "part-2\.assets\/cabecera-del-faro\.png"/);
    assert.equal(proseOf(set), proseOf(original), 'the text is as it was, byte for byte');
    assert.ok(existsSync(path.join(space, ASSETS, 'cabecera-del-faro.png')));
    assert.equal(await browser.execute(() => document.querySelectorAll('.ProseMirror .vv-media').length), 0);

    await describe(browser, 'El faro al amanecer');
    const described = await named(space, (now) => now.includes('x-vivarium-cover-alt'), 'the description saved');
    assert.match(described, /x-vivarium-cover-alt: "El faro al amanecer"/);
    assert.equal(proseOf(described), proseOf(original));
    const read = await shows(browser, (state) => state.alt === 'El faro al amanecer', 'the description read by screen readers');
    assert.equal(await browser.execute(() => document.querySelector('.vv-part-cover figcaption, .vv-cover-describe')), null, 'no words under the picture');
    assert.ok(read.image);

    await press(browser, 'Quitar');
    const gone = await shows(browser, (state) => !state.image && state.toast?.includes('Imagen de cabecera quitada'), 'the picture gone, with its notice');
    assert.equal(gone.add, 'Añadir imagen de cabecera');
    assert.equal(await named(space, (now) => !now.includes('x-vivarium-cover'), 'the fields cleared'), original, 'taking it away gives the file back');
    assert.ok(existsSync(path.join(space, ASSETS, 'cabecera-del-faro.png')), 'the file stays in its folder');

    await press(browser, 'Deshacer');
    assert.equal(await named(space, (now) => now === described, 'the picture and its words given back'), described);
    await shows(browser, (state) => state.loaded && state.alt === 'El faro al amanecer', 'the picture back');
  }));

test('part-cover-2 · «⋯» opens the box, which closes with × or Esc; the file chosen there is put, and another one in its place can be undone', () =>
  inPart(async ({ browser, space }) => {
    const original = fileOf(space);
    await browser.execute(() => {
      window.__picker = null;
      HTMLInputElement.prototype.click = function click() {
        if (this.type === 'file') window.__picker = this;
      };
    });
    const openBox = async (words) => {
      await page(browser, 'click', MENU, 'titleBar');
      await page(browser, 'click', words, 'titleBar');
      return shows(browser, (state) => state.box === 'Arrastra una imagen, pégala o Elegir archivo', 'the box');
    };
    await openBox('Añadir imagen de cabecera…');
    await browser.execute(() => document.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true })));
    await shows(browser, (state) => state.box === null && state.add !== null, 'Esc closing the box');
    await openBox('Añadir imagen de cabecera…');
    await browser.execute(() => document.querySelector('.vv-cover-box .close').click());
    await shows(browser, (state) => state.box === null, '× closing the box');
    assert.equal(fileOf(space), original);

    const choose = async (name) => {
      await browser.execute(() => (window.__picker = null));
      await press(browser, 'Elegir archivo');
      await eventually(() => browser.execute(() => Boolean(window.__picker)), Boolean, { message: 'the picker' });
      assert.equal(await browser.execute(() => window.__picker.multiple), false, 'one picture');
      assert.equal(await browser.execute(() => /audio|svg|avif/.test(window.__picker.accept)), false, 'only the formats of a header');
      await browser.execute((png, name) => {
        const transfer = new DataTransfer();
        transfer.items.add(new File([Uint8Array.from(atob(png), (c) => c.charCodeAt(0))], name, { type: 'image/png' }));
        Object.defineProperty(window.__picker, 'files', { value: transfer.files });
        window.__picker.dispatchEvent(new Event('change'));
      }, PNG, name);
    };
    await openBox('Añadir imagen de cabecera…');
    await choose('Mar.png');
    await shows(browser, (state) => state.loaded, 'the header image');
    const first = await named(space, (now) => now.includes('part-2.assets/mar.png'), 'saved');

    await openBox('Cambiar imagen de cabecera…');
    await choose('Muelle.png');
    await shows(browser, (state) => state.loaded && state.toast?.includes('Imagen de cabecera cambiada'), 'the changed notice');
    await named(space, (now) => now.includes('part-2.assets/muelle.png'), 'the other one saved');
    await press(browser, 'Deshacer');
    assert.equal(await named(space, (now) => now === first, 'the one from before'), first);
    assert.ok(existsSync(path.join(space, ASSETS, 'muelle.png')), 'the other file stays in its folder');

    // «Cambiar» over the image opens the same box, and a picture pasted while it is open is the header's.
    await press(browser, 'Cambiar');
    await shows(browser, (state) => state.box !== null, 'the box over «Cambiar»');
    await browser.execute((png) => {
      const clipboardData = new DataTransfer();
      clipboardData.items.add(new File([Uint8Array.from(atob(png), (c) => c.charCodeAt(0))], 'Lancha.png', { type: 'image/png' }));
      const event = new Event('paste', { bubbles: true, cancelable: true });
      Object.defineProperty(event, 'clipboardData', { value: clipboardData });
      document.querySelector('.vv-cover-box').dispatchEvent(event);
    }, PNG);
    await named(space, (now) => now.includes('part-2.assets/lancha.png'), 'the pasted picture');
  }));

test('part-cover-3 · a published part offers only «Mostrar en el Finder» over its image, none without one, and everything after «Editar igualmente»', async () => {
  await inPart(
    async ({ browser, space }) => {
      const published = fileOf(space);
      assert.equal((await header(browser)).add, null, 'no way to add one');
      await dropAbove(browser, 'Cabecera.png', 'image/png');
      await new Promise((resolve) => setTimeout(resolve, 1500));
      assert.equal(fileOf(space), published, 'a drop changes nothing');
      await page(browser, 'click', 'Editar igualmente');
      await shows(browser, (state) => state.add !== null, 'the way to add one, unlocked');
      const set = await put(browser, space);
      assert.equal(proseOf(set), proseOf(published));
      assert.match(set, /status: stable/);
      assert.deepEqual((await header(browser)).acts, EVERY_ACT);
      // Read again from the disk, the part is locked again.
      await openBranch(browser, 'Parte (I)');
      await openBranch(browser, 'Parte (II)');
      const locked = await shows(browser, (state) => state.loaded && state.acts.length === 1, 'the locked header');
      assert.deepEqual(locked.acts, ['Mostrar en el Finder']);
    },
    { published: true },
  );
});

test('part-cover-4 · the publish step shows the image to upload by hand, the copy says it goes without it, and nothing of it is copied', async () => {
  const restore = await saveClipboard();
  const log = path.join(mkdtempSync(path.join(tmpdir(), 'vivarium-opener-')), 'opened');
  try {
    await inPart(
      async ({ browser, space }) => {
        await openDialogFromTitleBar(browser);
        assert.equal(await browser.execute(() => document.querySelector('.cover-line')), null, 'no line without an image');
        await page(browser, 'click', 'Cancelar', 'topDialog');
        await put(browser, space);
        await openDialogFromTitleBar(browser);
        const line = await eventually(() => browser.execute(() => {
          const row = document.querySelector('.cover-line');
          return row && { words: row.querySelector('span').textContent.trim(), picture: row.querySelector('img')?.naturalWidth ?? 0 };
        }), (row) => row?.picture > 0, { message: 'the line about the header image' });
        assert.equal(line.words, 'Imagen de cabecera: súbela donde publiques, al principio de la parte');
        await page(browser, 'click', 'Mostrar en el Finder', 'topDialog');
        const opened = await eventually(() => (existsSync(log) ? readFileSync(log, 'utf8') : ''), Boolean, { message: 'the Finder asked' });
        assert.match(opened, /^reveal\t.*part-2\.assets\/faro\.png\n$/);
        await page(browser, 'click', 'Copiar el texto para publicar', 'topDialog');
        // What was on the clipboard before is there until the copy lands.
        const prose = proseOf(fileOf(space)).trim().split('\n')[0].slice(0, 20);
        const copied = await eventually(() => clipboard(), (board) => Boolean(board.plain?.includes(prose)), { message: 'the prose on the clipboard' });
        for (const text of [copied.plain, copied.html ?? '']) assert.equal(/cabecera|assets|<img/i.test(text), false, text.slice(0, 200));
        await eventually(() => browser.execute(() => document.querySelector('vv-publish-dialog vv-notices ki-toast')?.textContent.trim() ?? null), (words) => words === 'Parte (II) copiada, sin la imagen de cabecera', { message: 'the notice of the copy' });
      },
      { env: { VIVARIUM_DEBUG_OPENER_LOG: log } },
    );
  } finally {
    rmSync(path.dirname(log), { recursive: true, force: true });
    await restore();
  }
});

test('part-cover-5 · a file that is no picture it takes, or too large, is said inline and the image that was there stays; HEIC is kept as it is', () =>
  inPart(async ({ browser, space }) => {
    const original = fileOf(space);
    await dropAbove(browser, 'voz.mp3', 'audio/mpeg');
    const refused = await shows(browser, (state) => state.note === NOT_AN_IMAGE, 'the line for a sound');
    assert.deepEqual(refused.ways, ['Elegir otro']);
    assert.equal(refused.add, null);
    assert.equal(fileOf(space), original);
    const set = await put(browser, space);
    for (const [name, type] of [['vector.svg', 'image/svg+xml'], ['foto.avif', 'image/avif']]) {
      await dropAbove(browser, name, type);
      const state = await shows(browser, (now) => now.note === NOT_AN_IMAGE, `the line for ${name}`);
      assert.ok(state.loaded, 'the image stays');
    }
    assert.equal(fileOf(space), set);
    await browser.execute(() => {
      const transfer = new DataTransfer();
      const file = new File([new Uint8Array(1)], 'enorme.png', { type: 'image/png' });
      Object.defineProperty(file, 'size', { value: 50 * 1024 * 1024 + 1 });
      const zone = document.querySelector('.part');
      const event = new DragEvent('drop', { bubbles: true, cancelable: true, dataTransfer: transfer });
      Object.defineProperty(event, 'dataTransfer', { value: { types: ['Files'], files: [file] } });
      zone.dispatchEvent(event);
    });
    await shows(browser, (state) => state.note === 'Los archivos de más de 50 MB hacen pesadas las versiones de tu carpeta.' && state.loaded, 'the line for a large file');
    assert.equal(fileOf(space), set);
    await dropAbove(browser, 'foto.HEIC', 'image/heic');
    await named(space, (now) => now.includes('part-2.assets/foto.heic'), 'the HEIC kept as it is');
    assert.deepEqual(readdirSync(path.join(space, ASSETS)).sort(), ['faro.png', 'foto.heic']);
    await shows(browser, (state) => state.loaded && state.note === null, 'the HEIC shown');
  }));

test('part-cover-6 · a picture that was deleted outside is said, with «Buscarla» and «Quitar», and Salud says it too', () =>
  inPart(async ({ browser, space }) => {
    await put(browser, space);
    rmSync(path.join(space, ASSETS, 'faro.png'));
    await openBranch(browser, 'Parte (I)');
    await openBranch(browser, 'Parte (II)');
    const lost = await shows(browser, (state) => state.note === 'No se encuentra la imagen de cabecera.', 'the missing picture');
    assert.deepEqual(lost.ways, ['Buscarla', 'Quitar']);
    const findings = await browser.execute(() => window.__TAURI_INTERNALS__.invoke('project_health', { workId: 'tidewater' }));
    assert.deepEqual(findings.filter((finding) => finding.kind === 'missingCover').map((finding) => finding.branchId), [PART_2.slice('tidewater/'.length)]);
    await dropAbove(browser, 'Faro.png', 'image/png');
    await shows(browser, (state) => state.loaded, 'the picture found again');
    await press(browser, 'Quitar');
    await named(space, (now) => !now.includes('x-vivarium-cover'), 'taken away');
  }));

test('the Salud of a window already open says a header picture that another program deletes', () =>
  inPart(async ({ browser, space }) => {
    await put(browser, space);
    // No text changes with it, and nobody asks on a timer: the engine has to say that the folder changed.
    rmSync(path.join(space, ASSETS, 'faro.png'));
    const said = await openHealth(browser);
    assert.match(said, /imagen de cabecera/);
  }));

test('part-cover-7 · undo changes nothing once the part changed outside, and the header never shows in focus mode', () =>
  inPart(async ({ browser, space }) => {
    await put(browser, space);
    await press(browser, 'Quitar');
    await shows(browser, (state) => state.toast?.includes('Deshacer'), 'the notice');
    const outside = `${fileOf(space)}\nLa marea ya cubría el muelle.\n`;
    writeFileSync(path.join(space, PART_2), outside);
    await press(browser, 'Deshacer');
    await shows(browser, (state) => state.toast?.includes('Ha cambiado fuera de Vivarium: no se ha deshecho nada.'), 'the words for it');
    assert.equal(fileOf(space), outside, 'nothing was written over it');
    await put(browser, space, 'Muelle.png');
    const reading = () => browser.execute(() => document.querySelector('vv-part-meta').textContent.trim());
    const before = await reading();
    await page(browser, 'click', 'Modo foco');
    await eventually(() => browser.execute(() => document.querySelector('.workspace').classList.contains('focus-mode')), Boolean, { message: 'focus mode' });
    assert.equal(await browser.execute(() => document.querySelector('vv-part-cover').getClientRects().length), 0, 'no header in focus mode');
    assert.ok(before.includes('min de lectura'));
  }));

const CHAPTER = `${CHAPTER_5}/branch.md`;
const CHAPTER_ASSETS = path.join(CHAPTER_5, 'branch.assets');

/** How many «⋯» the title bar shows: every bar ends with one (PropBarra), never two side by side. */
const ellipses = (browser) => browser.execute(() => [...document.querySelectorAll('vv-title-bar ki-icon[name="ellipsis"]')].filter((icon) => icon.checkVisibility()).length);

test('part-cover-8 · a chapter takes a header image in its branch file, described and taken away, and the one «⋯» of its bar offers it', async () => {
  const space = makePublishSpace();
  const app = await launchApp(space, { env: { VIVARIUM_DEBUG_NOW: `${DATE}T12:00:00Z` } });
  try {
    const { browser } = app;
    await openWork(browser);
    await expandAll(browser);
    await openBranch(browser, 'Capítulo 5');
    const original = fileOf(space, CHAPTER);
    await dropAbove(browser, 'Plaza.PNG', 'image/png');
    const shown = await shows(browser, (state) => state.loaded, 'the header image over the chapter');
    assert.deepEqual(shown.acts, EVERY_ACT);
    const set = await named(space, (now) => now.includes('x-vivarium-cover'), 'the chapter naming its picture', CHAPTER);
    assert.match(set, /x-vivarium-cover: "branch\.assets\/plaza\.png"/);
    assert.equal(proseOf(set), proseOf(original), 'the text is as it was, byte for byte');
    assert.ok(existsSync(path.join(space, CHAPTER_ASSETS, 'plaza.png')));
    assert.equal(await ellipses(browser), 1, 'one «⋯» with a chapter open');
    await page(browser, 'click', 'Más acciones', 'titleBar');
    const items = await eventually(() => browser.execute(() => [...document.querySelectorAll('#place-more ~ ki-menu ki-menu-item')].map((item) => item.textContent.trim())), (now) => now.length > 0, { message: 'the chapter menu' });
    assert.deepEqual(items, ['Cambiar imagen de cabecera…', 'Añadir material…', 'Ajustes del árbol…', 'Publicar la obra…', 'Mostrar en el Finder']);
    await page(browser, 'click', 'Cambiar imagen de cabecera…', 'titleBar');
    await shows(browser, (state) => state.box !== null, 'the box of the header image');
    await browser.execute(() => document.querySelector('.vv-cover-box .close').click());
    await press(browser, 'Quitar');
    await shows(browser, (state) => !state.image, 'the picture gone');
    assert.equal(await named(space, (now) => !now.includes('x-vivarium-cover'), 'the fields cleared', CHAPTER), original);
    assert.ok(existsSync(path.join(space, CHAPTER_ASSETS, 'plaza.png')), 'the file stays in its folder');
    for (const [label, what] of [['Episodio 3', 'an episode'], ['Parte (II)', 'a part']]) {
      await openBranch(browser, label);
      await eventually(() => ellipses(browser), (count) => count === 1, { message: `one «⋯» with ${what} open` });
    }
  } finally {
    await app.close();
    removeSpace(space);
  }
});

// Each change of the header is a change of the part's file: «Ahora», in Versiones, says when that was.
test('part-cover-9 · describing the picture says in Versiones that the part changed just now, as putting it does', async () => {
  const space = makePublishSpace();
  mkdirSync(path.join(space, ASSETS), { recursive: true });
  writeFileSync(path.join(space, ASSETS, 'faro.png'), Buffer.from(PNG, 'base64'));
  writeFileSync(path.join(space, PART_2), fileOf(space).replace('\n---\n', '\nx-vivarium-cover: "part-2.assets/faro.png"\n---\n'));
  git(space, 'add', '-A');
  git(space, 'commit', '-q', '-m', 'The part with its picture');
  touch(space, PART_2, new Date(Date.now() - 24 * 3_600_000));
  const app = await launchVersions(space, { pauseMs: 600_000 });
  try {
    const { browser } = app;
    const now = async () => (await panelRows(browser)).find((row) => row.primary === 'Ahora')?.secondary;
    await openPart2(browser);
    await chooseVersionsTab(browser);
    await eventually(now, (when) => when === '', { message: '«Ahora» without a time, for the version below it is newer than the file' });
    await describe(browser, 'El faro al amanecer');
    await named(space, (source) => source.includes('x-vivarium-cover-alt'), 'the description saved');
    await eventually(now, (when) => when?.startsWith('Hoy'), { message: 'the part changed just now' });
  } finally {
    await app.close();
    removeSpace(space);
  }
});

test('part-cover-10 · a description that could not be written is asked about before the app closes, and is in the card when she comes back to it', () =>
  inPart(async ({ browser, space }) => {
    await put(browser, space);
    const folder = path.join(space, path.dirname(PART_2));
    chmodSync(folder, 0o555);
    try {
      await describe(browser, 'El faro al amanecer');
      await shows(browser, (state) => state.note !== null, 'the failure said over the text');
      await askToClose(browser);
      assert.match((await waitForQuestion(browser)).body, /la descripción de la imagen de cabecera/);
      await answer(browser, KEEP_WRITING);
      await press(browser, 'Describir');
      await eventually(() => wordsIn(browser, '.vv-cover-describe textarea'), (words) => words === 'El faro al amanecer', { message: 'her words in the card' });
    } finally {
      chmodSync(folder, 0o755);
    }
    await press(browser, 'Listo');
    await named(space, (now) => now.includes('x-vivarium-cover-alt: "El faro al amanecer"'), 'written once the disk takes it');
  }));

test('part-cover-11 · words still waiting behind an earlier write when another part is in front of her are not lost', () =>
  inPart(async ({ browser, space }) => {
    await put(browser, space);
    // The first words are on their way for long enough for the part to be another one when the next ones get their turn.
    await slow(browser, 'describe_part_cover', 9000);
    await press(browser, 'Describir');
    const type = (words) => browser.execute((words) => {
      const field = document.querySelector('.vv-cover-describe textarea');
      field.value = words;
      field.dispatchEvent(new Event('input', { bubbles: true }));
    }, words);
    await eventually(() => browser.execute(() => Boolean(document.querySelector('.vv-cover-describe textarea'))), Boolean, { message: 'the card' });
    await type('El faro');
    await eventually(() => answersHeld(browser), (held) => held === 1, { message: 'the first words on their way' });
    await type('El faro al amanecer');
    await press(browser, 'Listo');
    // Another program gives the file of the open part another name: the part in front is that one now.
    const moved = path.join(path.dirname(PART_2), 'part-2-bis.md');
    renameSync(path.join(space, PART_2), path.join(space, moved));
    await eventually(() => answersHeld(browser), (held) => held === 0, { timeout: 20_000, message: 'the first words answered' });
    await sleep(500);
    await press(browser, 'Describir');
    await eventually(() => wordsIn(browser, '.vv-cover-describe textarea'), (words) => words === 'El faro al amanecer', { message: 'her last words in the card' });
  }));
