// gdd:kits-poetry-and-short-prose-1 … kits-poetry-and-short-prose-10 (@assumed, owner decision of 2026-12-12): the Poemario and the
// Texto breve join the Narrativa larga; a poem is verse, kept byte for byte; a kit that has nothing for a screen leaves it out.
import assert from 'node:assert/strict';
import { readFileSync, rmSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { setTimeout as sleep } from 'node:timers/promises';
import { launchApp } from '../support/app.mjs';
import { fakeClaude, goToReview } from '../support/claude-review.mjs';
import { authorSession, click, treeDetails } from '../support/new-tree.mjs';
import { openNotebook } from '../support/notebook.mjs';
import { pressReview, waitForResult } from '../support/norm.mjs';
import { git, makeSpace, removeSpace, text } from '../support/space.mjs';
import { eventually, openBranch, openWork, page, waitForLibrary } from '../support/ui.mjs';
import { openVoice } from '../support/voice.mjs';

const ADDITIONS = [['space-additions/orillas', 'orillas'], ['space-additions/cuentos-de-casa', 'cuentos-de-casa']];
const POEM = 'orillas/branches/la-orilla.md';
const STANZAS = ['El agua vuelve\nsin pedir permiso\n    a la arena.', '—dijo la marea—\nvolveré.', 'Sola.'];

/** The stanzas of the open poem as the editor shows them: one paragraph each, a line to a line. */
const stanzas = (browser) => browser.execute(() => [...document.querySelector('.vv-prose').children].map((block) => block.textContent));

/** Runs `run` with the poem of the Poemario open in the app. */
async function inPoem(run, { env } = {}) {
  const space = makeSpace({ additions: ADDITIONS });
  let app;
  try {
    app = await launchApp(space, { env });
    await openWork(app.browser, 'Orillas');
    await openBranch(app.browser, 'La orilla');
    await eventually(() => stanzas(app.browser), (shown) => shown.length === 3, { message: 'the three stanzas' });
    return await run({ browser: app.browser, space, app });
  } finally {
    await app?.close();
    removeSpace(space);
  }
}

/** The words of the open poem that the editor marks as roots of the work. */
const mentionMarks = (browser) => browser.execute(() => [...document.querySelectorAll('.tiptap .vv-mention')].map((mark) => mark.textContent));

/** Waits for the poem's file to change from `before`, and for the autosave to settle. */
async function saved(space, before) {
  const now = await eventually(() => text(space, POEM), (source) => source !== before, { timeout: 12_000, message: 'the poem is saved' });
  await sleep(600);
  return text(space, POEM) === now ? now : text(space, POEM);
}

test('kits-poetry-and-short-prose-1, -2 · the new tree offers its kits and a Poemario is created with its own kit and no outline', async () => {
  const space = makeSpace();
  const session = authorSession();
  let app;
  try {
    app = await session.launch(space, space);
    await waitForLibrary(app.browser);
    await treeDetails(app.browser, 'Mis orillas');
    const kits = () => app.browser.execute(() => [...document.querySelectorAll('[vv-tree-details] fieldset:nth-of-type(1) .wizard-option')].map((option) => [option.querySelector('strong').textContent.trim(), option.querySelector('.vv-meta').textContent.trim(), option.hasAttribute('disabled'), option.getAttribute('aria-pressed')]));
    assert.deepEqual(await eventually(kits, (list) => list.length > 0, { message: 'the kits of the new tree' }), [
      // E149: Libre stands first beside the other species.
      ['Libre', 'Cualquier texto, a tu manera', false, 'false'],
      ['Narrativa larga', 'Novela y ficción por entregas', false, 'true'],
      ['Poemario', 'Poemas sueltos y colecciones de poemas', false, 'false'],
      ['Texto breve', 'Cuentos, relatos, cartas y prosa poética', false, 'false'],
      // E149: the later species are those of the board (NuevaObraLibre); Libre is already the first.
      ['Guion', 'Especie que llegará más adelante', true, null],
      ['Escritura técnica', 'Especie que llegará más adelante', true, null],
    ]);
    const forms = () => app.browser.execute(() => [...document.querySelectorAll('[vv-tree-details] fieldset:nth-of-type(2) .wizard-option strong')].map((option) => option.textContent.trim()));
    assert.deepEqual(await eventually(forms, (now) => now.length > 0), ['Novela por capítulos', 'Serie por entregas']);
    await click(app.browser, 'Texto breve');
    assert.deepEqual(await eventually(forms, (now) => now.includes('Un texto')), ['Un texto', 'Colección de textos']);
    await click(app.browser, 'Poemario');
    assert.deepEqual(await eventually(forms, (now) => now.includes('Un poema')), ['Colección de poemas', 'Un poema']);
    await click(app.browser, 'Un poema');
    await click(app.browser, 'Continuar');
    await click(app.browser, 'Crear el árbol');
    await waitForLibrary(app.browser, 'Mis orillas');
    const index = text(space, 'mis-orillas/index.md');
    assert.match(index, /x-vivarium-kit: "poetry"/);
    assert.match(index, /x-vivarium-form: "poem"/);
    assert.equal(readFileSync(path.join(space, 'mis-orillas/where-we-are.md'), 'utf8').includes('State'), true);
    assert.throws(() => readFileSync(path.join(space, 'mis-orillas/outline.md')), { code: 'ENOENT' }, 'a kit with no plan keeps no outline');
  } finally {
    await app?.close();
    session.close();
    removeSpace(space);
  }
});

test('kits-poetry-and-short-prose-3 · a poem opens as stanzas of lines with its indentation, and saving it with no change leaves every byte', () => inPoem(async ({ browser, space }) => {
  assert.deepEqual(await stanzas(browser), STANZAS);
  const original = text(space, POEM);
  await page(browser, 'caret', -1, 'end');
  await sleep(100);
  await page(browser, 'insert', 'x');
  await sleep(200);
  await browser.keys('Backspace');
  await sleep(1500);
  assert.equal(text(space, POEM), original, 'typing a letter and taking it back changes no byte');
  assert.equal(git(space, 'status', '--porcelain'), '');
}));

test('kits-poetry-and-short-prose-4 · Enter adds a line, a second Enter and Shift+Enter begin stanzas, and reopening shows the same', () => inPoem(async ({ browser, space, app }) => {
  const original = text(space, POEM);
  await page(browser, 'caret', -1, 'end');
  await sleep(100);
  await browser.keys('Enter');
  await browser.keys([...'Una línea']);
  await browser.keys('Enter');
  await browser.keys('Enter');
  await browser.keys([...'Otra estrofa']);
  await browser.keys(['Shift', 'Enter']);
  await browser.keys([...'Tercera']);
  const now = await saved(space, original);
  assert.equal(now, `${original.replace(/Sola\.\n$/, 'Sola.\nUna línea\n\nOtra estrofa\n\nTercera\n')}`);
  assert.ok(!now.includes('línea  \n') && !now.includes('\\\n'), 'a line is one newline, never two spaces or a backslash');
  await app.close();
  const again = await launchApp(space);
  try {
    await openWork(again.browser, 'Orillas');
    await openBranch(again.browser, 'La orilla');
    assert.deepEqual(await eventually(() => stanzas(again.browser), (shown) => shown.length === 5), [...STANZAS.slice(0, 2), 'Sola.\nUna línea', 'Otra estrofa', 'Tercera']);
  } finally {
    await again.close();
  }
}));

test('kits-poetry-and-short-prose-4 · Backspace at the start of a stanza takes it up as the next line of the one before, and a pasted blank line parts two stanzas, with its lines kept', () => inPoem(async ({ browser, space }) => {
  const original = text(space, POEM);
  await page(browser, 'caretAfterText', 2, 0);
  await sleep(100);
  await browser.keys('Backspace');
  assert.deepEqual(await eventually(() => stanzas(browser), (shown) => shown.length === 2), [STANZAS[0], '—dijo la marea—\nvolveré.\nSola.']);
  const joined = await saved(space, original);
  assert.equal(joined, original.replace('volveré.\n\nSola.', 'volveré.\nSola.'));
  await browser.execute(() => {
    const data = new DataTransfer();
    data.setData('text/plain', 'Una\ny otra\n\nEstrofa nueva');
    document.querySelector('.vv-prose').dispatchEvent(new ClipboardEvent('paste', { clipboardData: data, bubbles: true, cancelable: true }));
  });
  const pasted = await saved(space, joined);
  assert.ok(pasted.endsWith('volveré.\nUna\ny otra\n\nEstrofa nuevaSola.\n'), JSON.stringify(pasted.slice(-80)));
}));

test('kits-poetry-and-short-prose-5, -6 · one edited line changes only that line, and a mark and a mention work in a stanza', () => inPoem(async ({ browser, space }) => {
  const original = text(space, POEM);
  assert.equal(await page(browser, 'selectWord', 0, 'permiso'), true);
  await sleep(50);
  await page(browser, 'insert', 'perdón');
  const edited = await saved(space, original);
  assert.equal(edited, original.replace('permiso  ', 'perdón  '), 'the two spaces of the other lines stay');
  assert.equal(await page(browser, 'selectWord', 1, 'marea'), true);
  await sleep(50);
  await page(browser, 'shortcut', 'b');
  const bold = await saved(space, edited);
  assert.equal(bold, edited.replace('la marea', 'la **marea**'));
  await page(browser, 'caret', 2, 'end');
  await sleep(100);
  await browser.keys([...' El mar']);
  const named = await saved(space, bold);
  assert.equal(named, bold.replace('Sola.', 'Sola. El mar'));
  const marks = await eventually(() => mentionMarks(browser), (found) => found.length > 0, { message: 'the root named in a stanza is marked' });
  assert.deepEqual(marks, ['El mar']);
}));

// On 24 December 2026 «Revisar» and «Comprobar» became one (documento.md, P8): what needs no AI is read at once, and
// the AI reads nothing until it is asked.
test('kits-poetry-and-short-prose-6, -8 · «Revisar» reports no slip for the two spaces and the indentation of a poem, and starts no consistency pass', () => inPoem(async ({ browser, space }) => {
  const original = text(space, POEM);
  await pressReview(browser);
  assert.equal((await waitForResult(browser)).slips, 0);
  assert.equal(await browser.execute(() => document.querySelectorAll('vv-review-readings .vv-review-line').length), 0, 'no reading started by itself');
  assert.equal(text(space, POEM), original);
}, { env: fakeClaude({ state: 'connected' }).env }));

test('kits-poetry-and-short-prose-7 · a short text opens with its scenes, and «Revisar» offers the kit\'s readings', async () => {
  const space = makeSpace({ additions: ADDITIONS });
  const claude = fakeClaude({ state: 'connected' });
  let app;
  try {
    app = await launchApp(space, { env: claude.env });
    await openWork(app.browser, 'Cuentos de casa');
    await openBranch(app.browser, 'La llave');
    await eventually(() => page(app.browser, 'shownText', 'editor'), (shown) => shown.includes('La llave seguía en el cajón'), { message: 'the text' });
    const breaks = await app.browser.execute(() => document.querySelectorAll('.vv-prose .vv-scene-break').length);
    assert.equal(breaks, 1, 'one scene break parts the text in two scenes');
    assert.ok((await page(app.browser, 'shownText', 'editor')).includes('Punto de vista'), 'who tells it can be chosen');
    await goToReview(app.browser);
    const readings = await app.browser.execute(() => [...document.querySelectorAll('vv-review-readings ki-checkbox')]
      .map((item) => item.textContent.trim()));
    assert.deepEqual(readings, ['Historia', 'Escritura', 'Corrección']);
  } finally {
    await app?.close();
    claude.close();
    removeSpace(space);
  }
});

test('kits-poetry-and-short-prose-8 · a poem has no timeline and no outline to ask for, and its notebook has no ledger of who knows what', () => inPoem(async ({ browser: view }) => {
  // DocEscaletaEspecies, «Poemario»: «Sin fechas ni punto de vista».
  assert.ok(!(await page(view, 'shownText', 'editor')).includes('Punto de vista'), 'nobody tells a poem');
  // E161 and E167: a poem with no date, nothing anyone knows and no material, which comes out together, has no «Vistas».
  assert.equal((await page(view, 'find', 'Vistas', 'navigator')).length, 0, 'no line of views in the Árbol');
  assert.ok((await page(view, 'find', 'Mapa', 'titleBar')).length > 0, 'the map is still there');
  await page(view, 'click', 'Ramas', 'navigator');
  await page(view, 'click', 'Añadir rama', 'navigator');
  await eventually(() => page(view, 'find', 'Nuevo poema', null), (hits) => hits.length > 0, { message: 'the menu of «Añadir rama»' });
  assert.equal((await page(view, 'find', 'escaleta', null)).length, 0, 'no outline to ask for');
  await view.keys('Escape');
  const shown = await openNotebook(view);
  assert.ok(shown.includes('Decisiones'));
  assert.equal((await page(view, 'find', 'Revisiones', 'navigator')).length, 1, 'the page of the revisions is one row of the lateral');
  assert.ok(!shown.includes('Descubrimientos'), 'no ledger of who knows what');
}));

test('kits-poetry-and-short-prose-9 · an empty tree of the Poemario names what a branch can be in its own words', async () => {
  const space = makeSpace({ additions: [['space-additions/orillas', 'orillas']] });
  let app;
  try {
    rmSync(path.join(space, 'orillas/branches'), { recursive: true });
    app = await launchApp(space);
    await waitForLibrary(app.browser, 'Orillas');
    await page(app.browser, 'click', 'Orillas', 'library');
    const shown = await eventually(() => page(app.browser, 'shownText', 'editor'), (words) => words.includes('Este árbol aún no tiene ramas'), { message: 'the empty tree' });
    assert.ok(shown.includes('Una rama es un trozo de texto: una colección, una serie, un poema.'), shown);
    assert.ok(!shown.includes('escaleta') && !shown.includes('episodio'), shown);
  } finally {
    await app?.close();
    removeSpace(space);
  }
});

test('kits-poetry-and-short-prose-10 · a passage marked in a poem goes to the voice of «Poesía», and the voice screen shows each kind of writing', () => inPoem(async ({ browser, space, app }) => {
  await page(browser, 'selectBetween', 'El agua vuelve', 0, 'a la arena.', 11);
  await eventually(() => page(browser, 'find', 'Esto es', 'editor'), (hits) => hits.length > 0, { message: 'Esto es on the selection' });
  await page(browser, 'click', 'Esto es', 'editor');
  const ideal = await eventually(() => text(space, 'voice/ideal/poetry.md'), (source) => source.includes('El agua vuelve'), { message: 'the passage kept in the voice of poetry' });
  // P14: the passage keeps the link to the text it was marked in, not a loose copy.
  assert.ok(ideal.includes('> El agua vuelve\n> sin pedir permiso\n>     a la arena.\n\n*Orillas · [La orilla](../../orillas/branches/la-orilla.md) · '), ideal);
  assert.throws(() => text(space, 'voice/ideal/narrative.md'), { code: 'ENOENT' }, 'the voice of fiction is not touched');
  await app.close();
  const again = await launchApp(space);
  try {
    await openVoice(again.browser);
    // P14, board Voz: one kind of writing at a time, chosen from the menu beside the title.
    const names = await eventually(() => again.browser.execute(() => [...document.querySelectorAll('vv-voice vv-voice-kind ki-menu-item')].map((item) => item.textContent.trim())), (list) => list.length > 0);
    assert.deepEqual(names, ['Ficción por entregas', 'Poesía', 'Texto breve']);
  } finally {
    await again.close();
  }
}));
