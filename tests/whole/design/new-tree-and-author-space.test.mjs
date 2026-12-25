// gdd:space-1, gdd:space-2, gdd:space-3, gdd:space-4, gdd:space-5, gdd:space-6, gdd:space-7
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { renameSync } from 'node:fs';
import path from 'node:path';
import { artboardRenderer } from '../support/artboard.mjs';
import { waitForText } from '../support/claude-review.mjs';
import { sizeViewport } from '../support/design-page.mjs';
import { authorSession, click, sendIdea, typeIn } from '../support/new-tree.mjs';
import { matchesBoard } from '../support/same-words.mjs';
import { makeSpace, removeSpace } from '../support/space.mjs';

function heading() {
  const { fontSize, lineHeight, fontWeight, color } = getComputedStyle(document.querySelector('h1'));
  return { fontSize, lineHeight, fontWeight, color };
}

function versionsBox() {
  return document.querySelector('ki-checkbox').checked;
}

/** Where the thread's turns sit: the first reply's text, and where the first bubble the author sent starts. */
function thread() {
  const rect = (needle) => {
    const walker = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
    for (let node = walker.nextNode(); node; node = walker.nextNode()) {
      if (!node.textContent.includes(needle)) continue;
      const range = document.createRange();
      range.selectNodeContents(node);
      const { left, top, height } = range.getBoundingClientRect();
      return { left: Math.round(left), top: Math.round(top), height: Math.round(height) };
    }
    return null;
  };
  return { opening: rect('Cuéntame de qué va'), author: { top: rect('Una farera').top } };
}

function conversation() {
  const aside = document.querySelector('aside[aria-label="Semilla y raíces"]');
  const composer = document.querySelector('ki-prompt-input')?.shadowRoot.querySelector('[part~="field"]') ?? document.querySelector('textarea').parentElement;
  return [aside, composer].map((node) => {
    const { backgroundColor, borderLeftColor, borderRadius, paddingLeft, rowGap } = getComputedStyle(node);
    const { left, width } = node.getBoundingClientRect();
    return { backgroundColor, borderLeftColor, borderRadius, paddingLeft, rowGap, left: Math.round(left), width: Math.round(width) };
  });
}

/** The cards of the empty library and the first rows of its column, which the stopped-conversions host must not push down. */
function emptyLibrary() {
  const cards = [...document.querySelectorAll('ki-card h2')].map((node) => node.textContent.trim());
  const intro = document.querySelector('.empty p, h2 + p')?.textContent.includes('importa la que ya estás escribiendo');
  return { cards, intro };
}

for (const [appearance, prefix] of [['light', ''], ['dark', 'Oscuro']]) {
  test(`author space, library and new tree match the ${appearance} artboards`, async () => {
    const folder = makeSpace({ from: 'plain-notes', gitRepo: false });
    const session = authorSession('connected');
    const renderer = await artboardRenderer();
    let app;
    try {
      app = await session.launch(folder, undefined, appearance);
      const { browser } = app;
      await sizeViewport(browser, 1440, 900);
      // The dark twins name Kimen's theme on their wrapper, which gives the body of a card the theme's own typeface.
      const themed = (ignoring) => (appearance === 'dark' ? { ignoring: [...ignoring, 'family'] } : {});
      const compare = async (artboard, measure) => {
        const drawing = await renderer.render(prefix + artboard);
        assert.deepEqual(await browser.execute(measure), await drawing.page.evaluate(measure), artboard);
      };
      await waitForText(browser, 'Markdown en tu carpeta');
      await compare('Inicio', heading);
      await click(browser, 'Empezar');
      await waitForText(browser, 'Conectada');
      await compare('Bienvenida', heading);
      await click(browser, 'Continuar');
      await waitForText(browser, 'Tu espacio de autoría');
      await compare('EspacioAutora', heading);
      await compare('EspacioAutora', versionsBox);
      await existingSpacePreview(browser);
      await compare('EspacioAutoraExistente', heading);
      await compare('EspacioAutoraExistente', versionsBox);
      await click(browser, 'Abrir el espacio');
      await waitForText(browser, 'Aún no hay árboles');
      // BibliotecaVacia draws the space's heading at 36 points; Biblioteca, drawn later the same day, at 34. The newer board wins and
      // library-trees compares it, so here the words of the empty library are compared, which that board does not draw.
      const interactive = 'ki-card draws an interactive card\'s title as its own control, at 700; the h2 the board writes is 600';
      await matchesBoard(browser, renderer, `${prefix}BibliotecaVacia`, {
        within: 'vv-library', drawnWithin: 'main', least: 7, but: { 'Empezar un árbol': interactive, 'Importar un árbol': interactive },
        ...themed([]),
      });
      assert.equal(await browser.execute(() => getComputedStyle(document.querySelector('vv-stopped-list')).display), 'contents');
      const empty = await browser.execute(emptyLibrary);
      // BibliotecaVacia (24-12): «Importar», where the board before said «Traer».
      assert.deepEqual(empty.cards, ['Empezar un árbol', 'Importar un árbol']);
      assert.equal(empty.intro, true);
      await click(browser, 'Empezar un árbol');
      await waitForText(browser, 'Empieza un árbol');
      await compare('NuevaObra', heading);
      await click(browser, 'Cancelar');
      await click(browser, 'Empezar un árbol');
      await waitForText(browser, 'Empieza un árbol');
      await typeIn(browser, 'vv-new-tree ki-input', 'Las noches largas');
      await click(browser, 'Continuar a la conversación');
      await sendIdea(browser);
      await compare('NuevaObraConversacion', conversation);
      await compare('NuevaObraConversacion', thread);
      await click(browser, 'Guardar y seguir luego');
      await waitForText(browser, 'la conversación quedó a medias');
      await matchesBoard(browser, renderer, `${prefix}EstadosBiblioteca`, { cell: 'Árbol que ya no está en su carpeta', within: 'vv-library ki-card.saved-draft', least: 4,
        ...themed(['surface']),
      });
      await click(browser, 'Retomar la conversación');
      await waitForText(browser, 'La nieta');
      await click(browser, 'Crear el árbol');
      await waitForText(browser, 'Tus árboles');
      await compare('Biblioteca', heading);
      renameSync(path.join(folder, 'las-noches-largas'), path.join(folder, '.moved-tree'));
      await waitForText(browser, 'No encontramos su carpeta');
      await matchesBoard(browser, renderer, `${prefix}EstadosBiblioteca`, { cell: 'Árbol que ya no está en su carpeta', within: 'vv-library ki-card.missing', least: 3,
        ...themed(['surface']),
        but: { 'Las noches largas': 'the cell names its unfinished conversation so; here it is the moved tree, greyed like «Relatos de invierno»' },
      });
      session.setConnection('signedOut');
      await click(browser, 'Nuevo árbol');
      await typeIn(browser, 'vv-new-tree ki-input', 'Sin nombre aún');
      await click(browser, 'Continuar');
      await waitForText(browser, 'Sin IA no hay conversación');
      await matchesBoard(browser, renderer, `${prefix}EstadosBiblioteca`, { cell: 'P3 · Sin IA conectada: Semilla en blanco', within: 'vv-new-tree', least: 4, ...themed(['surface']) });
    } finally {
      await app?.close();
      await renderer.close();
      session.close();
      removeSpace(folder);
    }
  });
}

async function existingSpacePreview(browser) {
  await click(browser, 'Usar una carpeta que ya tengo');
  await click(browser, 'Cambiar…');
  await waitForText(browser, 'Lo que hay en esta carpeta');
}
