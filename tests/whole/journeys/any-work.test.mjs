// gdd:E15, E149, E150, E151, E152, E153, E165 (P28, «Cualquier obra»): a tree of the Libre species, its levels in her own words, and
// what changes in «Ajustes del árbol». The guide written here is invented for these tests.
import assert from 'node:assert/strict';
import { existsSync, mkdirSync, readdirSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { setTimeout as sleep } from 'node:timers/promises';
import { authorSession, click, treeDetails, typeIn, welcome } from '../support/new-tree.mjs';
import { git, makeSpace, removeSpace, text } from '../support/space.mjs';
import { launchApp } from '../support/app.mjs';
import { fakeClaude, goToReview } from '../support/claude-review.mjs';
import { act } from '../support/library-page.mjs';
import { chooseFromSpaceMenu, eventually, openBranch, openView, page, typeAtEnd, waitForLibrary } from '../support/ui.mjs';
import { answersHeld, seen as told, slow, watch } from '../support/waits.mjs';

const WORK = 'pan-de-casa';
const FICTION = /\b(episodios?|cap[íi]tulos?|escenas?|personajes?)\b/i;

async function inNewSpace(run) {
  const space = makeSpace();
  const session = authorSession();
  let app;
  try {
    app = await session.launch(space, space);
    await waitForLibrary(app.browser);
    await treeDetails(app.browser, 'Pan de casa');
    await click(app.browser, 'Libre');
    await run({ browser: app.browser, space });
  } finally {
    await app?.close();
    session.close();
    removeSpace(space);
  }
}

const seen = (browser, selector) => browser.execute((target) => document.querySelector(target)?.innerText ?? '', selector);
const waitText = (browser, selector, wanted) => eventually(() => seen(browser, selector), (now) => now.includes(wanted), { message: wanted });
const rows = (browser) => browser.execute(() => [...document.querySelectorAll('vv-level-rows .level-row:not(.level-heads)')].map((row) => [
  row.querySelector('.level-name').value, row.querySelector('.level-plural').value,
  row.querySelector('ki-segment.chosen').textContent.trim()]));
const invoke = (browser, command, args) => browser.execute((name, given) => window.__TAURI_INTERNALS__.invoke(name, given), command, args);

async function create(browser) {
  await click(browser, 'Continuar');
  await click(browser, 'Crear el árbol');
  await waitForLibrary(browser, 'Pan de casa');
}

/** Opens the work, which has no branch yet. */
async function enter(browser) {
  await page(browser, 'click', 'Pan de casa', 'library');
  await waitText(browser, 'vv-navigator', 'Índice');
}

/** Two blocks of two topics, made as the app's «Nueva rama» makes them. */
async function divided(browser) {
  await enter(browser);
  for (let block = 0; block < 2; block += 1) {
    const { id } = await invoke(browser, 'add_branch', { workId: WORK, parentId: null, level: 'n1' });
    const first = await invoke(browser, 'add_branch', { workId: WORK, parentId: id, level: 'n2' });
    await invoke(browser, 'add_branch', { workId: WORK, parentId: first.parent, level: 'n2' });
  }
  await chooseFromSpaceMenu(browser, 'Biblioteca');
}

async function settings(browser) {
  await waitForLibrary(browser, 'Pan de casa');
  await act(browser, WORK, 'Ajustes del árbol…');
  await waitText(browser, 'vv-tree-settings', 'Ajustes del árbol');
}

const dialog = (browser) => browser.execute(() => {
  const open = document.querySelector('vv-tree-settings ki-dialog');
  return open ? `${open.heading} | ${open.textContent}` : '';
});

test('E149 · a Libre tree divided in blocks and topics asks its own three questions, and no screen speaks of fiction', async () => {
  const parent = makeSpace({ from: 'plain-notes', gitRepo: false });
  const space = path.join(parent, 'Mar');
  const session = authorSession('connected');
  let app;
  try {
    app = await session.launch(parent);
    const { browser } = app;
    await welcome(browser, true);
    await click(browser, 'Cambiar…');
    await typeIn(browser, 'vv-author-space ki-input', 'Mar');
    await click(browser, 'Crear el espacio');
    await waitText(browser, 'vv-library', 'Aún no hay árboles');
    await treeDetails(browser, 'Pan de casa');
    await click(browser, 'Libre');
    await click(browser, 'Bloques y temas');
    assert.deepEqual(await rows(browser), [['Bloque', 'Bloques', 'el'], ['Tema', 'Temas', 'el']]);
    await click(browser, 'Todo junto, cuando esté');
    await click(browser, 'Continuar a la conversación');
    await waitText(browser, 'vv-new-tree', 'Cuéntame de qué va');
    for (const question of ['De qué va', 'Para quién', 'Qué se lleva quien lo lea']) await waitText(browser, 'vv-new-tree', question.toUpperCase());
    assert.doesNotMatch(await seen(browser, 'vv-new-tree'), FICTION);
    // The fake answers this idea only; its roots are of a novel, which a Libre tree has no types for.
    await typeIn(browser, 'vv-new-tree .conversation ki-prompt-input', 'Una farera se queda en el faro.');
    await eventually(() => browser.execute(() => {
      const send = document.querySelector('vv-new-tree ki-prompt-input')?.shadowRoot?.querySelector('[part~="send"]');
      if (!send || send.disabled) return false;
      send.click();
      return true;
    }), Boolean, { message: 'sending the first idea' });
    await waitText(browser, 'vv-new-tree', '¿Qué está dispuesta');
    await click(browser, 'Crear el árbol');
    await enter(browser);
    await waitText(browser, 'vv-navigator', 'Índice');
    const shown = await seen(browser, 'vv-workspace');
    assert.doesNotMatch(shown, FICTION);
    assert.doesNotMatch(shown, /Calendario/);
    assert.match(text(space, `${WORK}/species.md`), /x-vivarium-released: together/);
  } finally {
    await app?.close();
    session.close();
    removeSpace(parent);
  }
});

test('E150 · a level in her own words proposes its plural and its article, shows how it reads and refuses a name twice', () => inNewSpace(async ({ browser }) => {
  await click(browser, 'Con mis palabras');
  await typeIn(browser, 'vv-level-rows .level-name', 'Lección');
  await eventually(() => rows(browser), (now) => now[0]?.[1] === 'Lecciones', { message: 'the plural' });
  assert.deepEqual(await rows(browser), [['Lección', 'Lecciones', 'la']]);
  await waitText(browser, 'vv-level-rows', '«Nueva lección», «Aprobar la lección», «7 de 14 lecciones aprobadas»');
  await click(browser, 'Añadir un nivel');
  await typeIn(browser, 'vv-level-rows .level-name', 'leccion');
  await waitText(browser, 'vv-level-rows', 'Ya hay un nivel «');
  const stopped = await browser.execute(() => [...document.querySelectorAll('vv-new-tree ki-button')].find((one) => one.textContent.trim() === 'Continuar')?.disabled);
  assert.equal(stopped, true);
}));

test('E151 · a species this app does not know opens with the base words, and nothing of it is changed', () => inNewSpace(async ({ browser, space }) => {
  await click(browser, 'Bloques y temas');
  await create(browser);
  const file = path.join(space, WORK, 'species.md');
  const known = text(space, `${WORK}/species.md`);
  const strange = known.replace(/^(x-vivarium-species|species|id): *free$/m, '$1: herbario').replace('\n---\n', '\nrumbo: norte\n---\n');
  assert.match(strange, /herbario/, known);
  writeFileSync(file, strange);
  await enter(browser);
  await waitText(browser, 'vv-navigator', 'Índice');
  assert.doesNotMatch(await seen(browser, 'vv-workspace'), FICTION);
  await chooseFromSpaceMenu(browser, 'Biblioteca');
  await settings(browser);
  await waitText(browser, 'vv-tree-settings', 'Se abre con las palabras de base y todo funciona.');
  await waitText(browser, 'vv-tree-settings', 'Elegir otra especie');
  assert.equal(text(space, `${WORK}/species.md`), strange);
}));

test('E152 · another species says what it gains and keeps, and a version is saved before', () => inNewSpace(async ({ browser, space }) => {
  await click(browser, 'Bloques y temas');
  await create(browser);
  await settings(browser);
  await click(browser, 'Cambiar de especie…');
  const asked = await eventually(() => dialog(browser), Boolean, { message: 'the question' });
  assert.match(asked, /Cambiar a Narrativa larga \|/);
  assert.match(asked, /Lo escrito se queda como está\./);
  assert.match(asked, /Conserva tus niveles/);
  assert.match(asked, /«Sin clasificar», al final\./);
  await click(browser, 'Cambiar');
  await eventually(async () => text(space, `${WORK}/species.md`), (source) => source.includes('long-form-narrative'), { message: 'the new species' });
  assert.match(git(space, 'log', '--format=%s'), /Antes de cambiar de especie/);
  assert.match(text(space, `${WORK}/species.md`), /singular: Bloque/);
}));

/** «Ajustes del árbol» of a tree of two levels, and the way out of them to the text. */
async function settingsToLeave(browser) {
  await click(browser, 'Bloques y temas');
  await create(browser);
  await settings(browser);
  await click(browser, 'Añadir un nivel encima');
}

const leaveSettings = (browser) => page(browser, 'click', 'Índice', 'navigator');
const toasted = (browser) => browser.execute(() => document.querySelector('vv-notices ki-toast')?.textContent ?? '');

test('E153 · the notice of a level put on goes when she leaves «Ajustes del árbol»: its «Deshacer» is theirs', () => inNewSpace(async ({ browser }) => {
  await settingsToLeave(browser);
  await eventually(() => toasted(browser), (said) => said.includes('Nivel añadido'), { message: 'the notice' });
  await leaveSettings(browser);
  // Well before the notice would go by itself.
  await sleep(1000);
  assert.doesNotMatch(await toasted(browser), /Nivel añadido/, 'the notice is still offered');
}));

test('E153 · a level put on while she is already elsewhere offers no «Deshacer» there', () => inNewSpace(async ({ browser }) => {
  await slow(browser, 'add_level', 3000);
  await settingsToLeave(browser);
  await eventually(() => answersHeld(browser), Boolean, { message: 'the level on its way' });
  await leaveSettings(browser);
  await eventually(() => answersHeld(browser), (held) => held === 0, { message: 'the answer' });
  await sleep(1000);
  assert.doesNotMatch(await toasted(browser), /Nivel añadido/);
}));

test('E153 · taking a level away leaves one list and a note with the names, after asking', () => inNewSpace(async ({ browser, space }) => {
  await click(browser, 'Bloques y temas');
  await create(browser);
  await divided(browser);
  await settings(browser);
  await eventually(() => browser.execute(() => {
    const button = document.querySelector('vv-tree-settings vv-level-rows ki-icon-button');
    button?.click();
    return !!button;
  }), Boolean, { message: 'the × of the outer level' });
  const asked = await eventually(() => dialog(browser), Boolean, { message: 'the question' });
  assert.match(asked, /¿Quitar el nivel Bloque\? \|/);
  assert.match(asked, /Los 4 temas quedan en una sola lista, en el mismo orden\. Los nombres de los 2 bloques se guardan en una nota del Cuaderno\./);
  await click(browser, 'Quitar el nivel');
  await eventually(async () => (await rows(browser)).length, (count) => count === 1, { message: 'one level' });
  assert.equal(await browser.execute(() => document.querySelectorAll('vv-tree-settings vv-level-rows ki-icon-button').length), 0, 'the last level is not removed');
  const notes = path.join(space, WORK, 'notebook');
  assert.equal(existsSync(notes), true);
  assert.ok(readdirSync(notes, { recursive: true }).some((file) => String(file).endsWith('.md')));
  await eventually(() => toasts(browser), (shown) => shown.some((text) => text.startsWith('Nivel quitado')), { message: 'the toast' });
  await eventually(() => page(browser, 'click', 'Deshacer').then(() => true, () => false), Boolean, { message: 'Deshacer pressed' });
  await eventually(async () => (await rows(browser)).length, (count) => count === 2, { message: 'the level is back' });
  assert.equal(existsSync(notes), false, 'and the note is gone');
  assert.match(await seen(browser, 'vv-tree-settings'), /Ajustes del árbol/, 'still on the page it was asked from');
}));

test('E153, E15 · a level put on top takes the text in the editor with it: the settings stay, and what she writes on is saved at its new place', () => inNewSpace(async ({ browser, space }) => {
  await click(browser, 'Bloques y temas');
  await create(browser);
  await divided(browser);
  await waitForLibrary(browser, 'Pan de casa');
  await enter(browser);
  // The text of a block, which is not what is published by itself.
  const block = await eventually(() => browser.execute(() => {
    const row = document.querySelector('[data-branch$="/branch.md"]');
    row?.querySelector('.vv-row-open').click();
    return row?.getAttribute('data-branch');
  }), Boolean, { message: 'the row of the first block' });
  const inEditor = () => browser.execute(() => document.querySelector('[data-branch][aria-current="page"]')?.getAttribute('data-branch') ?? null);
  await eventually(inEditor, (id) => id === block, { message: 'the block in the editor' });
  await typeAtEnd(browser, -1, 'El pan empieza la víspera.');
  // «Ajustes del árbol…» of the macOS menu puts the page over the text.
  await invoke(browser, 'plugin:event|emit', { event: 'app-menu', payload: 'treeSettings' });
  await waitText(browser, 'vv-tree-settings', 'Ajustes del árbol');
  await click(browser, 'Añadir un nivel encima');
  await click(browser, 'Añadir el nivel');
  await eventually(async () => (await rows(browser)).length, (count) => count === 3, { message: 'three levels' });
  assert.match(await seen(browser, 'vv-tree-settings'), /Ajustes del árbol/, 'still on the page it was asked from');
  await page(browser, 'click', 'Atrás', 'titleBar');
  const there = await eventually(inEditor, (id) => id !== null && id !== block, { message: 'the block in the editor, at its new place' });
  await eventually(() => page(browser, 'editor'), (editor) => editor.exists, { message: 'the text back in place of the settings' });
  await typeAtEnd(browser, -1, ' Y sigue de noche.');
  await eventually(() => text(space, `${WORK}/${there}`), (source) => source.includes('El pan empieza la víspera. Y sigue de noche.'), { message: 'what she writes on saved at the new place' });
}));

test('E165 · Revisar on a text that is no fiction reads Contenido, Escritura and Corrección, and speaks of no dialogue', async () => {
  const space = makeSpace();
  const session = authorSession();
  const claude = fakeClaude({ state: 'connected' });
  let app;
  try {
    app = await session.launch(space, space);
    await waitForLibrary(app.browser);
    await treeDetails(app.browser, 'Pan de casa');
    await click(app.browser, 'Libre');
    await click(app.browser, 'Bloques y temas');
    await create(app.browser);
    await divided(app.browser);
    await app.close();
    app = await launchApp(space, { env: claude.env });
    const { browser } = app;
    await waitForLibrary(browser, 'Pan de casa');
    await enter(browser);
    await openBranch(browser, 'Bloque 2'); // E154: nothing is written yet, so the work goes on at the first block.
    await openBranch(browser, 'Tema 2.1'); // E149: an untitled topic says its level and number.
    assert.doesNotMatch(await seen(browser, 'vv-workspace'), /Punto de vista/);
    await goToReview(browser);
    await waitText(browser, 'vv-review-readings', 'Contenido');
    const shown = await seen(browser, 'vv-review-readings');
    for (const reading of ['Contenido', 'Escritura', 'Corrección']) assert.ok(shown.includes(reading), reading);
    const about = await browser.execute(() => [...document.querySelectorAll('vv-review-readings ki-checkbox')].map((box) => box.helpText));
    assert.equal(about[0], 'Si contradice otros temas o tus raíces, o usa algo que aún no has explicado');
    assert.doesNotMatch(shown, /di[áa]logo|personaje|escena|Historia/i);
  } finally {
    await app?.close();
    claude.close();
    session.close();
    removeSpace(space);
  }
});

const toasts = (browser) => browser.execute(() => [...document.querySelectorAll('ki-toast')].map((item) => item.textContent.replace(/\s+/g, ' ').trim()));
const dated = (browser) => browser.execute(() => document.querySelector('nav [data-vistas] .vv-count')?.textContent.trim() ?? null);
const AJO = '---\ntype: Root\ntitle: Ajo\nx-vivarium-properties:\n  - name: Siembra\n    holds: moment\n    values:\n      - value: de febrero a abril\n---\n';

/** Has the Árbol read its roots again. */
async function looked(browser) {
  await page(browser, 'click', 'Raíces', 'navigator');
  await page(browser, 'click', 'Ramas', 'navigator');
}

test('E161 · a Libre tree offers Cronología once a root has a date, and one notice says it once, with «Verla»', () =>
  inNewSpace(async ({ browser, space }) => {
    await create(browser);
    await enter(browser);
    assert.equal(await dated(browser), null, 'no view yet');
    mkdirSync(path.join(space, WORK, 'roots'), { recursive: true });
    writeFileSync(path.join(space, WORK, 'roots/ajo.md'), AJO);
    await looked(browser);
    await eventually(() => dated(browser), (count) => count === '1', { message: 'Cronología in Vistas' });
    await eventually(() => toasts(browser), (shown) => shown.some((text) => text.startsWith('Ya tienes Cronología: «Ajo» tiene fecha')), { message: 'the notice' });
    await browser.execute(() => document.addEventListener('click', () => { window.gddPressed = true; }, { capture: true, once: true }));
    await watch(browser, () => {
      if (!window.gddPressed) return 'not pressed';
      return [...document.querySelectorAll('ki-toast')].some((item) => item.textContent.includes('Ya tienes')) ? 'still said' : 'gone';
    });
    await page(browser, 'click', 'Verla');
    await eventually(() => browser.execute(() => Boolean(document.querySelector('vv-timeline')?.getClientRects().length)), Boolean, { message: 'Cronología in the centre' });
    // Its own time would take it too: the press does at once, by the page's clock.
    const [, pressed, ...after] = await eventually(() => told(browser), (steps) => steps.at(-1).saw === 'gone', { message: 'the notice goes' });
    const took = (after.at(-1) ?? pressed).at - pressed.at;
    assert.ok(took < 2000, `the notice goes with the press: it stayed ${took} ms`);
    await looked(browser);
    assert.ok(!(await toasts(browser)).some((text) => text.startsWith('Ya tienes')), 'said once');
  }));

const DIALOGUE = /di[áa]logo/i;

test('E154, E165 · a Libre work goes on at its draft, counts its roots and says nothing of dialogue anywhere', async () => {
  const space = makeSpace({ from: 'pan-de-casa-space' });
  const claude = fakeClaude({ state: 'connected' });
  let app;
  try {
    app = await launchApp(space, { env: { ...claude.env, VIVARIUM_DEBUG_NOW: '2026-12-15T10:00:00+01:00' } });
    const { browser } = app;
    await waitForLibrary(browser, 'Pan de casa');
    await enter(browser);
    const quiet = async (where) => assert.doesNotMatch(await seen(browser, 'body'), DIALOGUE, where);

    await page(browser, 'click', 'Semilla', 'navigator');
    await waitText(browser, 'vv-zeed-leads', '5 raíces');
    await quiet('Semilla');

    await page(browser, 'click', 'Dónde estamos', 'navigator');
    await waitText(browser, 'vv-where-next', '3.2');
    await waitText(browser, 'vv-where-season', 'bloque 3 de 5');
    await quiet('Dónde estamos');

    await page(browser, 'click', 'Seguir escribiendo');
    await waitText(browser, 'vv-workspace', 'Cómo y cuándo');
    assert.equal(await browser.execute(() => document.querySelector('.vv-prose .vv-only-me')?.dataset.work), 'Solo para mí · no sale al publicar');
    await goToReview(browser);
    await waitText(browser, 'vv-review-panel', 'Todavía no lo ha leído nadie.');
    assert.match(await seen(browser, 'vv-review-panel'), /Revisar el tema 3\.2\s*\n/);
    await quiet('Revisar');

    await openView(browser, 'Métricas');
    await waitText(browser, 'vv-workspace', 'La escritura');
    await quiet('Métricas, lo que sale');
    await page(browser, 'click', 'La escritura');
    await waitText(browser, 'vv-metrics-writing', '¿Qué frases cuesta seguir?');
    await quiet('Métricas, la escritura');
  } finally {
    await app?.close();
    claude.close();
    removeSpace(space);
  }
});
