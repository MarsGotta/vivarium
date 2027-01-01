// The trees of the library (P2 and P4, of 24 December): what each is at, their order, putting one away, the Trash and «Añadir árbol».
// Boards: Biblioteca, BibliotecaEstado, BibliotecaArchivados, BibliotecaBorrar, AnadirArbol and EstadosArbol. Nothing here goes to the
// real Trash of the Mac: the app of the tests has a folder of its own for it.
import assert from 'node:assert/strict';
import { existsSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { test } from 'node:test';
import { setTimeout as sleep } from 'node:timers/promises';
import { act, cards, chooseIn, dialog, groups, inLibrary, notice, press, putState, said, stateOf, undo } from '../support/library-page.mjs';
import { writeTree } from '../support/library-space.mjs';
import { refuseNext } from '../support/refusals.mjs';
import { eventually } from '../support/ui.mjs';

const index = (space, tree) => readFileSync(path.join(space, tree, 'index.md'), 'utf8');
const files = (folder) => readdirSync(folder, { recursive: true }).filter((name) => !name.startsWith('.vivarium')).sort();
const order = (browser, name) => press(browser, '#library-order').then(() => chooseIn(browser, 'vv-library-trees .bar ki-menu', name));

test('library-trees-1 (E78) · the state is chosen on the card, the notice takes it back, and by state the tree is in its group', async () => {
  await inLibrary(async (browser, space) => {
    const before = index(space, 'poemas');
    assert.equal(await stateOf(browser, 'poemas'), 'En curso');
    const offered = await putState(browser, 'poemas', 'En pausa');
    assert.deepEqual(offered.map((item) => item.split(/(?<=^(?:Idea|En curso|En revisión|En pausa|Terminado))/)[0]), ['Idea', 'En curso', 'En revisión', 'En pausa', 'Terminado']);
    await eventually(() => stateOf(browser, 'poemas'), (state) => state === 'En pausa', { message: 'the card in pause' });
    assert.deepEqual(await said(browser, '«Poemas», en pausa'), { text: '«Poemas», en pausa', undo: true });
    await eventually(() => index(space, 'poemas'), (text) => text === before.replace('en-curso', 'en-pausa'), { message: 'only its line changes in the file' });

    await undo(browser);
    await eventually(() => index(space, 'poemas'), (text) => text === before, { message: 'Deshacer gives the file back byte for byte' });
    assert.equal(await stateOf(browser, 'poemas'), 'En curso');

    await putState(browser, 'poemas', 'En pausa');
    assert.deepEqual(await order(browser, 'Estado'), ['Último uso', 'Estado', 'Nombre']);
    const seen = await eventually(() => groups(browser), (now) => now.length > 0, { message: 'the groups' });
    assert.deepEqual(seen, [['En curso', '1', ['Tidewater']], ['En revisión', '1', ['Prosa poética']], ['Idea', '1', ['Las noches largas']], ['En pausa', '2', ['Poemas', 'Cuentos']], ['Terminado', '1', ['Cartas del puerto']]]);
  });
});

test('library-trees-2 (P2) · a group with nothing in it is not shown, and the order last chosen is still there the next time', async () => {
  await inLibrary(async (browser, space, app) => {
    await putState(browser, 'cuentos', 'Terminado');
    await order(browser, 'Estado');
    await eventually(() => groups(browser), (now) => now.length === 4 && !now.some(([name]) => name === 'En pausa'), { message: 'no empty group' });
    await order(browser, 'Nombre');
    await eventually(() => cards(browser), (names) => names.join() === ['Cartas del puerto', 'Cuentos', 'Las noches largas', 'Poemas', 'Prosa poética', 'Tidewater'].join(), { message: 'the trees by name' });
    await eventually(() => readFileSync(path.join(space, '.vivarium/space.json'), 'utf8'), (kept) => JSON.parse(kept).libraryOrder === 'name', { message: 'the order kept' });
    const again = await app.reopen();
    await eventually(() => cards(again), (names) => names.join() === ['Cartas del puerto', 'Cuentos', 'Las noches largas', 'Poemas', 'Prosa poética', 'Tidewater'].join(), { timeout: 30_000, message: 'by name after opening the app again' });
  });
});

test('library-trees-2b (E78) · two changes in a row are kept in the order she made them', async () => {
  await inLibrary(async (browser, space) => {
    for (const state of ['En pausa', 'En revisión', 'Terminado']) await putState(browser, 'poemas', state);
    // The library reads itself again every second and a half: what it reads between two changes is not shown.
    const shown = new Set();
    for (const end = Date.now() + 5000; Date.now() < end; await sleep(40)) shown.add(await stateOf(browser, 'poemas'));
    await eventually(() => index(space, 'poemas'), (text) => /^x-vivarium-state: "?terminado"?$/m.test(text), { message: 'the last one in the file' });
    shown.add(await stateOf(browser, 'poemas'));
    assert.deepEqual([...shown], ['Terminado']);
  });
});

test('library-trees-3 (P2) · a tree that says nothing is an Idea; once it has text a line proposes «En curso», and it is never done by itself', async () => {
  await inLibrary(async (browser, space) => {
    const line = () => browser.execute(() => document.querySelector('[data-tree="tidewater"] .begun')?.textContent.trim() ?? null);
    assert.equal(await stateOf(browser, 'tidewater'), 'Idea');
    assert.equal(await line(), 'Ya tiene texto. Pasar a En curso');
    assert.doesNotMatch(index(space, 'tidewater'), /x-vivarium-state/, 'looking writes nothing');
    await press(browser, '[data-tree="tidewater"] .begun button');
    await eventually(() => stateOf(browser, 'tidewater'), (state) => state === 'En curso', { message: 'the tree in course' });
    await eventually(line, (now) => now === null, { message: 'the line gone' });
    await eventually(() => index(space, 'tidewater'), (text) => /^x-vivarium-state: "?en-curso"?$/m.test(text), { message: 'the state in the file' });
  }, { state: null });
});

test('library-trees-4 (E79) · archiving asks nothing and moves nothing, keeps the state and can be taken back', async () => {
  await inLibrary(async (browser, space) => {
    const before = index(space, 'cuentos'), held = files(path.join(space, 'cuentos'));
    assert.deepEqual(await act(browser, 'cuentos', 'Archivar'), ['Abrir', 'Cambiar el nombre', 'Ajustes del árbol…', 'Publicar la obra…', 'Mostrar en el Finder', 'Archivar', 'Eliminar…']);
    assert.equal(await dialog(browser), null, 'nothing is asked');
    await eventually(() => cards(browser), (names) => !names.includes('Cuentos'), { message: 'the tree out of sight' });
    await said(browser, '«Cuentos» archivado');
    await eventually(() => index(space, 'cuentos'), (text) => /^x-vivarium-archived: /m.test(text), { message: 'the day in the file' });
    assert.match(index(space, 'cuentos'), /^x-vivarium-state: en-pausa$/m, 'it keeps its state');
    await eventually(() => files(path.join(space, 'cuentos')), (now) => now.join() === held.join(), { message: 'its folder where it was, whole' });

    await undo(browser);
    await eventually(() => cards(browser), (names) => names.includes('Cuentos'), { message: 'the tree back' });
    await eventually(() => index(space, 'cuentos'), (text) => text === before, { message: 'the file as it was' });

    await press(browser, 'vv-library-trees .vv-seg ki-segment', 'Archivados · 2');
    const away = () => browser.execute(() => [...document.querySelectorAll('vv-archived-trees .row')].map((row) => [row.querySelector('h2').textContent.trim(), row.querySelectorAll('.line')[1].textContent.trim()]));
    assert.deepEqual(await away(), [['Relatos de invierno', 'Archivado el 2 dic'], ['El mapa de sal', 'Archivado el 14 oct']]);
    await press(browser, '[data-tree="el-mapa-de-sal"] ki-button', 'Recuperar');
    await said(browser, 'vuelve a la Biblioteca').catch(() => said(browser, 'El mapa de sal'));
    await eventually(away, (rows) => rows.length === 1, { message: 'one tree left there' });
    await press(browser, 'vv-library-trees .vv-seg ki-segment', 'Tus árboles');
    assert.ok((await cards(browser)).includes('El mapa de sal'));
  });
});

test('library-trees-5 (E79) · «Eliminar…» says what goes, offers «Archivar» and «Cancelar», and only then the whole folder goes to the Trash', async () => {
  await inLibrary(async (browser, space, app) => {
    const trash = path.join(app.home, 'trash'), held = files(path.join(space, 'cuentos'));
    await act(browser, 'cuentos', 'Eliminar');
    const asked = await eventually(() => dialog(browser), (now) => now?.focus === 'Cancelar', { message: 'the question, with the keys on «Cancelar»' });
    assert.equal(asked.title, '¿Eliminar «Cuentos»?');
    assert.match(asked.words, /Su carpeta va a la Papelera del Mac, con 2 textos, sus raíces y sus conversaciones\. Podrás recuperarla hasta que la vacíes\./);
    assert.deepEqual(asked.buttons, ['Archivar', 'Cancelar', 'Eliminar']);
    await browser.keys('Enter');
    await eventually(() => dialog(browser), (now) => now === null, { message: 'Enter leaves it alone' });
    assert.deepEqual([files(path.join(space, 'cuentos')), readdirSync(trash)], [held, []]);

    await act(browser, 'cuentos', 'Eliminar');
    await eventually(() => dialog(browser), Boolean);
    await press(browser, 'vv-tree-removal ki-button', 'Eliminar');
    await said(browser, '«Cuentos» está en la Papelera');
    assert.equal(existsSync(path.join(space, 'cuentos')), false, 'the folder left the space');
    assert.deepEqual(files(path.join(trash, 'cuentos')), held, 'and is whole in the Trash');
    assert.equal((await cards(browser)).includes('Cuentos'), false);

    await undo(browser);
    await eventually(() => cards(browser), (names) => names.includes('Cuentos'), { message: 'the tree back from the Trash' });
    assert.deepEqual(files(path.join(space, 'cuentos')), held);
  });
});

test('library-trees-6 (P2) · a tree that could not go stays whole, and the window says why and lets her try again', async () => {
  await inLibrary(async (browser, space, app) => {
    const trash = path.join(app.home, 'trash'), held = files(path.join(space, 'cuentos'));
    rmSync(trash, { recursive: true });
    await act(browser, 'cuentos', 'Eliminar');
    await eventually(() => dialog(browser), Boolean);
    await press(browser, 'vv-tree-removal ki-button', 'Eliminar');
    const stayed = await eventually(() => dialog(browser), (now) => now?.title === '«Cuentos» sigue en su sitio', { message: 'the window that says it stays' });
    assert.deepEqual(stayed.buttons, ['Mostrar en el Finder', 'Volver a intentarlo']);
    assert.deepEqual(files(path.join(space, 'cuentos')), held);
    assert.ok((await cards(browser)).includes('Cuentos'));
    mkdirSync(trash);
    await press(browser, 'vv-tree-removal ki-button', 'Volver a intentarlo');
    await said(browser, '«Cuentos» está en la Papelera');
  });
});

test('library-trees-11 · «Mostrar en el Finder» of a tree that cannot be done is said', async () => {
  await inLibrary(async (browser) => {
    await refuseNext(browser, 'reveal_in_finder');
    await act(browser, 'poemas', 'Mostrar en el Finder');
    await said(browser, 'No se ha podido mostrar la carpeta en el Finder.');
  });
});

test('library-trees-7 (P2) · with the keys only: the menu of a card, its name, and Escape, which leaves it as it was', async () => {
  await inLibrary(async (browser, space) => {
    const open = async () => {
      await browser.execute(() => {
        const name = document.querySelector('[data-tree="poemas"] .work-open');
        name.focus();
        name.dispatchEvent(new KeyboardEvent('keydown', { key: 'F10', shiftKey: true, bubbles: true, cancelable: true }));
      });
      await eventually(() => browser.execute(() => document.querySelector('[data-tree="poemas"] vv-tree-menu ki-menu').open && Boolean(document.activeElement?.closest('ki-menu'))), Boolean, { message: 'the menu of the card' });
      await browser.keys('ArrowDown');
      await browser.keys('Enter');
      await eventually(() => browser.execute(() => document.activeElement?.matches('vv-tree-name input')), Boolean, { message: 'the name to change' });
    };
    const before = index(space, 'poemas');
    await open();
    await browser.keys('Otro nombre');
    await browser.keys('Escape');
    await eventually(() => browser.execute(() => document.activeElement?.textContent.trim()), (name) => name === 'Poemas', { message: 'the name as it was, with the keys on it' });
    assert.equal(index(space, 'poemas'), before);
    await open();
    await browser.keys('Poemas del puerto');
    await browser.keys('Enter');
    await eventually(() => index(space, 'poemas'), (text) => text !== before, { message: 'the new name in the file' });
    assert.deepEqual(index(space, 'poemas').split('\n').filter((line) => !before.split('\n').includes(line)).map((line) => line.replaceAll('"', '')), ['title: Poemas del puerto'], 'only its name changes');
    await eventually(() => browser.execute(() => document.activeElement?.textContent.trim()), (name) => name === 'Poemas del puerto', { message: 'the name, with the keys on it' });
    assert.ok(existsSync(path.join(space, 'poemas')), 'and its folder keeps its own');
  });
});

/** Three folders the library does not have: one that can be brought in, one that is a tree already and one nobody knows. */
function threeFolders(space) {
  const write = (at, text) => {
    mkdirSync(path.dirname(path.join(space, at)), { recursive: true });
    writeFileSync(path.join(space, at), text);
  };
  write('cuaderno-azul/biblia/01-iris.md', '# Iris\n\nCuida el faro.\n');
  write('cuaderno-azul/tono.md', '# Tono\n\nSereno.\n');
  write('cuaderno-azul/manuscrito/capitulo-1.md', '# Capítulo 1\n\nLa marea llegó tarde.\n');
  writeTree(space, { id: 'el-faro', title: 'El faro', kit: 'short-prose', texts: ['Uno', 'Dos'], day: '2026-10-01' });
  for (const n of [1, 2]) write(`recetas-y-notas/${String(n)}.txt`, 'pan\n');
}

const offers = (browser) => browser.execute(() => [...document.querySelectorAll('vv-folder-offers .folder')].map((folder) => [folder.querySelector('b').textContent, folder.querySelector('small').textContent, folder.querySelector('em').textContent, folder.getAttribute('aria-checked'), folder.getAttribute('aria-disabled')]));

test('library-trees-8 (E80) · «Añadir árbol» shows the folders of the space: a tree is added as it is, and one nobody knows cannot be chosen', async () => {
  await inLibrary(async (browser, space) => {
    await press(browser, 'vv-library ki-button', 'Importar árbol');
    const seen = await eventually(() => offers(browser), (rows) => rows.length === 3, { message: 'the three folders' });
    assert.deepEqual(seen, [
      ['cuaderno-azul', 'Biblia, manuscrito y tono · 3 archivos', 'Se puede importar', 'true', null],
      ['el-faro', 'Semilla y 2 textos', 'Ya es un árbol', 'false', null],
      ['recetas-y-notas', '2 archivos sueltos', 'Todavía no se puede importar', 'false', 'true'],
    ]);
    assert.deepEqual((await dialog(browser)).buttons, ['Elegir otra carpeta…', 'Cancelar', 'Ver qué se convierte']);
    await press(browser, 'vv-folder-offers .folder', 'recetas-y-notas');
    assert.equal((await offers(browser))[2][3], 'false', 'it cannot be chosen');
    // With the keys: the arrows go through the ones that can be.
    await browser.execute(() => document.querySelector('vv-folder-offers .folder').focus());
    await browser.keys('ArrowDown');
    await eventually(() => offers(browser), (rows) => rows[1][3] === 'true', { message: 'the tree chosen with the arrow' });
    const held = files(path.join(space, 'el-faro')), bytes = index(space, 'el-faro');
    await eventually(() => dialog(browser), (now) => now.buttons.at(-1) === 'Añadir', { message: 'the button that adds it' });
    await press(browser, 'vv-add-tree ki-button', 'Añadir');
    await said(browser, '«El faro» añadido');
    assert.equal(await dialog(browser), null, 'no plan for a tree');
    assert.ok((await cards(browser)).includes('El faro'));
    assert.deepEqual([files(path.join(space, 'el-faro')), index(space, 'el-faro')], [held, bytes], 'nothing in it changes');
  }, { later: threeFolders });
});

test('library-trees-9 (E80) · with nothing new it says so; a folder nobody knows says what to do in its place', async () => {
  await inLibrary(async (browser, space) => {
    await press(browser, 'vv-library ki-button', 'Importar árbol');
    await eventually(() => dialog(browser), (now) => /No hay carpetas nuevas Todo lo que hay en tu espacio de autoría ya es un árbol\. Elegir otra carpeta…/.test(now?.words ?? ''), { message: 'nothing new' });
    // What the system tells a window when the author presses Escape.
    await browser.execute(() => document.querySelector('vv-add-tree ki-dialog').shadowRoot.querySelector('dialog').dispatchEvent(new Event('cancel', { cancelable: true })));
    await eventually(() => dialog(browser), (now) => now === null, { message: 'Escape closes it' });
    mkdirSync(path.join(space, 'recetas'));
    writeFileSync(path.join(space, 'recetas', 'pan.txt'), 'pan\n');
    await press(browser, 'vv-library ki-button', 'Importar árbol');
    const asked = await eventually(() => dialog(browser), (now) => /Vivarium aún no sabe importar esta carpeta\. Puedes empezar un árbol nuevo y pegar los textos\./.test(now?.words ?? ''), { message: 'what to do in its place' });
    assert.deepEqual(asked.buttons, ['Elegir otra carpeta…', 'Cancelar']);
    await press(browser, 'vv-folder-offers ki-button', 'Nuevo árbol');
    await eventually(() => browser.execute(() => document.querySelector('vv-library') === null), Boolean, { message: 'the new tree begun' });
  });
});

for (const [how, words, stays] of [['copied', 'Copiarla a ', true], ['moved', 'Moverla a ', false]]) {
  test(`library-trees-10 (P4) · a folder from outside the space is ${how} into it, and goes on as any other`, async () => {
    const downloads = path.join(mkdtempSync(path.join(tmpdir(), 'vivarium-away-')), 'Descargas'), away = path.join(downloads, 'cuaderno-azul');
    mkdirSync(path.join(away, 'manuscrito'), { recursive: true });
    writeFileSync(path.join(away, 'manuscrito', 'capitulo-1.md'), '# Capítulo 1\n\nLa marea.\n');
    try {
      await inLibrary(async (browser, space) => {
        await press(browser, 'vv-library ki-button', 'Importar árbol');
        await eventually(() => dialog(browser), Boolean);
        await press(browser, 'vv-add-tree ki-button', 'Elegir otra carpeta…');
        const asked = await eventually(() => dialog(browser), (now) => now?.title === 'cuaderno-azul está en Descargas', { message: 'where the folder is' });
        assert.deepEqual(asked.buttons, ['Cancelar', 'Seguir']);
        assert.match(asked.words, /La de Descargas no se toca/);
        await press(browser, 'vv-outside-folder label', words);
        assert.equal(existsSync(path.join(space, 'cuaderno-azul')), false, 'nothing comes in until she says');
        await press(browser, 'vv-add-tree ki-button', 'Seguir');
        await eventually(() => offers(browser), (rows) => rows.length === 1 && rows[0][3] === 'true', { timeout: 20_000, message: 'the folder, chosen in the list' });
        assert.deepEqual(files(path.join(space, 'cuaderno-azul')), ['manuscrito', 'manuscrito/capitulo-1.md']);
        assert.equal(existsSync(away), stays);
        assert.equal((await dialog(browser)).buttons.at(-1), 'Ver qué se convierte');
      }, { env: { VIVARIUM_DEBUG_PICK_FOLDER: away } });
    } finally {
      rmSync(path.dirname(downloads), { recursive: true, force: true });
    }
  });
}
