// Notas as its boards draw it, light and dark: Notas, NotasConversacion, NotaNueva, NotasVacia, NotaQuitar, ChatGuardarNota and
// the states of NotasEstados. The boards of these pages are not in design/canvas, so what they say of each piece is written here:
// sizes, type, radii and the token each ground takes.
import assert from 'node:assert/strict';
import { chmodSync, mkdirSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { rowAction, withConversations, enlarge } from '../support/chat-window.mjs';
import { launchApp } from '../support/app.mjs';
import { sizeViewport } from '../support/design-page.mjs';
import { notebookSpace } from '../support/notebook.mjs';
import { NOTES, caretInNote, openNotes, openRowOf, press, seen, writeNote } from '../support/notes.mjs';
import { removeSpace } from '../support/space.mjs';
import { eventually, openWork, page } from '../support/ui.mjs';

const note = (space, name, front, body) => {
  mkdirSync(path.join(space, NOTES), { recursive: true });
  writeFileSync(path.join(space, NOTES, `${name}.md`), `---\ntype: Note\n${front}---\n\n${body}`);
};

async function inNotes(appearance, fill, run) {
  const space = notebookSpace();
  fill(space);
  const app = await launchApp(space, { appearance, env: { VIVARIUM_DEBUG_NOW: '2026-12-14T18:00:00Z' } });
  try {
    await openWork(app.browser);
    await sizeViewport(app.browser, 1440, 900);
    await openNotes(app.browser);
    await run(app.browser, space);
  } finally {
    await app.close();
    removeSpace(space);
  }
}

/** The properties asked of the first element of each selector, and the colour each token has in the page. */
const styles = (browser, asked) => browser.execute((asked) => Object.fromEntries(Object.entries(asked).map(([selector, names]) => {
  const element = document.querySelector(selector);
  const css = element && getComputedStyle(element);
  return [selector, css && Object.fromEntries(names.map((name) => [name, css.getPropertyValue(name)]))];
})), asked);
const token = (browser, name) => browser.execute((name) => {
  const probe = document.body.appendChild(document.createElement('i'));
  probe.style.color = `var(${name})`;
  const color = getComputedStyle(probe).color;
  probe.remove();
  return color;
}, name);

async function drawn(browser, expected) {
  const asked = Object.fromEntries(Object.entries(expected).map(([selector, values]) => [selector, Object.keys(values)]));
  await eventually(() => styles(browser, asked), (now) => Object.values(now).every(Boolean), { message: Object.keys(expected).join(', ') });
  const wanted = structuredClone(expected);
  for (const values of Object.values(wanted)) {
    for (const [name, value] of Object.entries(values)) if (value.startsWith('--')) values[name] = await token(browser, value);
  }
  assert.deepEqual(await styles(browser, asked), wanted);
}

const PLAIN = (space) => {
  note(space, 'muelle', 'title: El muelle vacío\nx-vivarium-date: 2026-12-14\n', 'Lo que nadie dice en el muelle.\n\n- Iris llega antes.\n- Theo **no** lleva farol.\n\n> La red no *miente*.\n');
  note(space, 'sospecha', 'title: La sospecha de Theo\nx-vivarium-date: 2026-12-12\nx-vivarium-conversation: gone\n', '**Tú**\n\n¿Y si Theo lo oye?\n\n**Claude**\n\nFunciona.\n\n**Propuesta para Parte (II) · la aceptaste**\n\nNora pensó en el farol.\n');
};

for (const appearance of ['light', 'dark']) {
  test(`notes-design-1 · Notas, as drawn, in ${appearance}`, () => inNotes(appearance, PLAIN, async (browser) => {
    await openRowOf(browser, 'El muelle vacío');
    await drawn(browser, {
      'vv-notes-page .list': { width: '452px', 'padding-top': '32px', 'padding-left': '28px', 'border-right-width': '1px' },
      'vv-notes-page h1': { 'font-size': '32px', 'line-height': '40px', 'font-weight': '500' },
      'vv-notes-page .hint': { 'font-size': '14px', 'line-height': '22px', color: '--vv-ink-2' },
      'vv-notes-page .write': { height: '44px', 'border-top-left-radius': '12px', 'background-color': '--vv-raised' },
      'vv-notes-page .row[aria-current]': { 'border-top-left-radius': '12px', 'border-top-color': '--vv-line-2', 'background-color': '--vv-raised' },
      'vv-notes-page .row small': { 'font-size': '12px', 'line-height': '18px', color: '--vv-ink-3' },
      'vv-note-view .head': { height: '52px', 'padding-left': '32px', 'font-size': '12px', color: '--vv-ink-3' },
      'vv-note-view .title': { 'font-size': '26px', 'line-height': '34px', 'font-weight': '500' },
      'vv-note-view .ProseMirror p': { 'font-size': '17px', 'line-height': '28px', 'margin-bottom': '12px', color: '--vv-ink' },
      'vv-note-view .ProseMirror li': { 'margin-bottom': '4px' },
      'vv-note-view .ProseMirror strong': { 'font-weight': '600' },
      'vv-note-view .ProseMirror blockquote': { height: '28px', 'margin-bottom': '12px', 'padding-left': '14px', 'border-left-width': '2px', 'border-left-color': '--vv-line-2', 'font-style': 'normal', color: '--vv-ink-2' },
      'vv-note-view .ProseMirror blockquote em': { 'font-style': 'italic' },
    });
    await page(browser, 'selectWord', 0, 'nadie');
    await eventually(() => browser.execute(() => [...document.querySelectorAll('vv-selection-bar ki-button')].map((button) => button.textContent.trim())), (words) => words.join() === 'Añadir a una raíz,Preguntar a la IA', { message: 'the bar of a note' });
    assert.equal(await browser.execute(() => document.querySelectorAll('vv-selection-bar .divider').length), 0, 'NotasEstados «Dar forma» draws no line in the bar');
  }));

  test(`notes-design-2 · NotasConversacion, as drawn, in ${appearance}`, () => inNotes(appearance, PLAIN, async (browser) => {
    await openRowOf(browser, 'La sospecha de Theo');
    await drawn(browser, {
      'vv-note-view .talk': { 'row-gap': '18px' },
      'vv-note-view .mine vv-note-text': { 'background-color': '--vv-sunk', 'border-top-left-radius': '14px', 'border-bottom-right-radius': '4px', 'padding-left': '14px' },
      'vv-note-view .mine small': { 'font-size': '12px', 'font-weight': '600', 'text-align': 'right', color: '--vv-ink-3' },
      'vv-note-view .mine .ProseMirror p': { 'font-size': '15px', 'line-height': '24px' },
      'vv-note-view .message:not(.mine) vv-note-text': { 'background-color': 'rgba(0, 0, 0, 0)' },
      'vv-note-view .proposal': { 'border-top-width': '1px', 'border-top-left-radius': '10px', 'border-top-color': '--vv-line' },
      'vv-note-view .proposal .ProseMirror p': { 'font-size': '17px', 'line-height': '26px' },
    });
    assert.equal(await browser.execute(() => {
      const [proposal, answer] = ['.proposal', '.message:has(+ .proposal) vv-note-text'].map((selector) => document.querySelector(`vv-note-view ${selector}`).getBoundingClientRect());
      return Math.round(proposal.top - answer.bottom);
    }), 8, 'NotasEstados «Con una propuesta dentro»: the proposal is part of the answer');
  }));

  test(`notes-design-3 · NotasVacia and NotaNueva, as drawn, in ${appearance}`, () => inNotes(appearance, () => undefined, async (browser) => {
    await drawn(browser, {
      'vv-notes-page .nothing': { 'max-width': '320px', 'font-size': '14px', 'line-height': '22px' },
      'vv-notes-page .nothing b': { 'font-size': '15px', 'font-weight': '600' },
      'vv-notes-page .nothing ki-icon': { width: '20px', height: '20px', color: '--vv-ink-3' },
    });
    await press(browser, 'Escribe una nota…');
    await seen(browser, ({ head, title, actions }) => head === 'Nota nueva' && title === '' && actions.length === 0, 'the new note');
    await drawn(browser, { 'vv-note-view .title': { 'font-size': '26px', 'line-height': '34px' }, 'vv-note-view .ProseMirror p': { 'font-size': '17px', 'line-height': '28px' } });
    assert.equal(await browser.execute(() => document.querySelector('vv-note-view .title').placeholder), 'Título');
  }));

  test(`notes-design-4 · NotaQuitar and a note that is not saved, as drawn, in ${appearance}`, () => inNotes(appearance, PLAIN, async (browser, space) => {
    await openRowOf(browser, 'El muelle vacío');
    await press(browser, 'Quitar', 'vv-note-view');
    await eventually(() => browser.execute(() => Math.round(document.querySelector('vv-note-question ki-dialog')?.shadowRoot.querySelector('dialog').getBoundingClientRect().width ?? 0)), (width) => width === 400, { message: 'the question, 400 wide' });
    await press(browser, 'Cancelar', 'vv-note-question');
    chmodSync(path.join(space, NOTES), 0o500);
    try {
      await caretInNote(browser);
      await writeNote(browser, ' Más.');
      await seen(browser, ({ failed }) => failed !== '', 'the failure');
      await drawn(browser, { 'vv-note-view .failed': { 'border-top-left-radius': '10px', 'background-color': '--vv-panel', 'font-size': '13px', 'line-height': '20px', 'padding-left': '12px' } });
    } finally {
      chmodSync(path.join(space, NOTES), 0o700);
    }
  }));

  test(`notes-design-6 · a note that cannot be read stands in the column of the notes, as drawn, in ${appearance}`, () => inNotes(appearance, (space) => {
    PLAIN(space);
    writeFileSync(path.join(space, NOTES, 'rota.md'), Buffer.from([0x2d, 0x2d, 0x2d, 0xff, 0xfe]));
  }, async (browser) => {
    const placeOf = (selector) => browser.execute((selector) => {
      const { left, top } = document.querySelector(selector).getBoundingClientRect();
      return [Math.round(left), Math.round(top)];
    }, selector);
    await openRowOf(browser, 'El muelle vacío');
    await eventually(() => browser.execute(() => document.querySelector('vv-note-view .title')?.value), (title) => title === 'El muelle vacío', { message: 'the note' });
    const title = await placeOf('vv-note-view .title');
    await openRowOf(browser, 'rota');
    await drawn(browser, {
      'vv-notes-page .unreadable p': { 'font-size': '13px', 'line-height': '20px', color: '--vv-ink-2' },
      'vv-notes-page .unreadable-ways': { 'margin-top': '10px', 'margin-left': '-8px', 'column-gap': '4px' },
    });
    assert.deepEqual(await placeOf('vv-notes-page .unreadable p'), title, 'where the title of a note stands');
    assert.deepEqual(await browser.execute(() => [...document.querySelectorAll('vv-notes-page .unreadable ki-button')].map((button) => [button.textContent.trim(), button.size])), [['Volver a intentarlo', 'xs'], ['Ver en Salud', 'xs']]);
  }));

  test(`notes-design-5 · ChatGuardarNota and the menu of a conversation, as drawn, in ${appearance}`, () => withConversations({ appearance }, async (browser) => {
    await enlarge(browser);
    assert.deepEqual(await rowAction(browser, 'La noche del faro'), ['Cambiar el nombre', 'Fijar arriba', 'Guardar como nota en el Cuaderno', 'Eliminar…']);
    await rowAction(browser, 'La noche del faro', 'Guardar como nota en el Cuaderno');
    await eventually(() => browser.execute(() => {
      const toast = document.querySelector('vv-notices ki-toast');
      return toast ? [toast.textContent.replace(/\s+/g, ' ').trim(), toast.querySelector('ki-icon')?.name] : null;
    }), (now) => now?.[0] === 'Conversación guardada en Notas Deshacer' && now[1] === 'check', { message: 'the notice' });
  }));
}
