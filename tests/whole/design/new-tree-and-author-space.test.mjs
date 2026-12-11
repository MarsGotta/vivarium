// gdd:space-1, gdd:space-2, gdd:space-3, gdd:space-4, gdd:space-5, gdd:space-6, gdd:space-7
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { renameSync } from 'node:fs';
import path from 'node:path';
import { artboardRenderer } from '../support/artboard.mjs';
import { waitForText } from '../support/claude-review.mjs';
import { sizeViewport } from '../support/design-page.mjs';
import { authorSession, click, sendIdea, typeIn } from '../support/new-tree.mjs';
import { makeSpace, removeSpace } from '../support/space.mjs';

function heading() {
  const { fontSize, lineHeight, fontWeight, color } = getComputedStyle(document.querySelector('h1'));
  return { fontSize, lineHeight, fontWeight, color };
}

function conversation() {
  const aside = document.querySelector('aside[aria-label="Semilla y raíces"]');
  const composer = document.querySelector('textarea').parentElement;
  return [aside, composer].map((node) => {
    const { backgroundColor, borderLeftColor, borderRadius, paddingLeft, rowGap } = getComputedStyle(node);
    return { backgroundColor, borderLeftColor, borderRadius, paddingLeft, rowGap };
  });
}

function missingCard() {
  const card = [...document.querySelectorAll('ki-card')].find((item) => item.textContent.includes('No encontramos su carpeta'));
  const title = getComputedStyle(card.querySelector('h2'));
  const body = getComputedStyle(card.querySelector('div'));
  return {
    title: [title.fontSize, title.lineHeight, title.fontWeight, title.color],
    body: [body.fontSize, body.lineHeight, body.rowGap],
    actions: [...card.querySelectorAll('ki-button')].map((button) => [button.getAttribute('variant'), button.getAttribute('size')]),
  };
}

function manualZeed() {
  const panel = document.querySelector('.manual-seed, .st-frame:has(ki-textarea)');
  const { backgroundColor, borderTopColor, borderRadius, paddingLeft, rowGap } = getComputedStyle(panel);
  const fields = [...panel.querySelectorAll('ki-textarea')].map((field) => [field.label, field.rows]);
  return { backgroundColor, borderTopColor, borderRadius, paddingLeft, rowGap, fields };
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
      await existingSpacePreview(browser);
      await compare('EspacioAutoraExistente', heading);
      await click(browser, 'Abrir el espacio');
      await waitForText(browser, 'Aún no hay árboles');
      await compare('BibliotecaVacia', heading);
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
      await click(browser, 'Crear el árbol');
      await waitForText(browser, 'Tus árboles');
      await compare('Biblioteca', heading);
      renameSync(path.join(folder, 'las-noches-largas'), path.join(folder, '.moved-tree'));
      await waitForText(browser, 'No encontramos su carpeta');
      await compare('EstadosBiblioteca', missingCard);
      session.setConnection('signedOut');
      await click(browser, 'Nuevo árbol');
      await typeIn(browser, 'vv-new-tree ki-input', 'Sin nombre aún');
      await click(browser, 'Continuar');
      await waitForText(browser, 'Sin IA no hay conversación');
      await compare('EstadosBiblioteca', manualZeed);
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
