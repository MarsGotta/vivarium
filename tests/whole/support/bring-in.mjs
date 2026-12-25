// Bringing in the author's folder: a prepared legacy space, the fake agent that proposes through Vivarium's tools,
// and what the author presses and reads on the screens of «Importar árbol».
import { existsSync } from 'node:fs';
import path from 'node:path';
import { launchApp } from './app.mjs';
import { fakeClaude, waitForText } from './claude-review.mjs';
import { iso, NOW } from './resume.mjs';
import { git, makeSpace, removeSpace, snapshot } from './space.mjs';
import { eventually } from './ui.mjs';

export const FOLDER = 'tidewater';
export const TITLE = 'Importar un árbol';
/** What the conversion makes, as the engine lays it out. */
export const FILES_OF_THE_TREE = [
  'tidewater/index.md',
  'tidewater/tone.md',
  'tidewater/roots/characters/nora-vance.md',
  'tidewater/roots/relationships/nora-e-iris.md',
  'tidewater/roots/secrets/las-cartas.md',
  'tidewater/branches/ep3-fiesta-de-la-cosecha/ch-05-iris/part-2.md',
  'tidewater/archive/index.md',
  'skills/oficio-narrativo/SKILL.md',
];
export const NAME = 'Antes de traer «Tidewater»';

/** A fresh copy of the legacy space, a git repository whose author identity is set and with nothing uncommitted. */
export function legacySpace() {
  const space = makeSpace({ from: 'legacy-tidewater-space' });
  git(space, 'config', 'user.name', 'Lía Montero');
  git(space, 'config', 'user.email', 'lia@example.invalid');
  return space;
}

/** Everything the author owns: every file of the space except `.vivarium/` and git's own. */
export const authorFiles = (space) => Object.fromEntries(Object.entries(snapshot(space)).filter(([name]) => !name.startsWith('.vivarium/') && name !== '.vivarium/'));

export const hasVivariumFolder = (space) => existsSync(path.join(space, '.vivarium'));

/** Runs `run` with the legacy space open in the app and the fake agent installed. `hold` stops the conversion after that many files. */
export async function withBringIn(options, run) {
  const { review = 'migration', state, appearance, hold, prepare } = options;
  const space = options.space ?? legacySpace();
  const claude = fakeClaude({ state, review });
  prepare?.(space, claude);
  const env = { ...claude.env, VIVARIUM_DEBUG_NOW: iso(NOW), ...(hold === undefined ? {} : { VIVARIUM_DEBUG_MIGRATION_HOLD: String(hold) }) };
  let app = await launchApp(space, { appearance, env });
  const start = async (settings = {}) => {
    app = await launchApp(space, { appearance, env: { ...env, ...settings } });
    await libraryReady(app.browser);
    return app.browser;
  };
  try {
    await libraryReady(app.browser);
    await run({ app: () => app, browser: app.browser, space, claude, start });
  } finally {
    await app?.close();
    claude.close();
    removeSpace(space);
  }
}

export const libraryReady = (browser) => waitForText(browser, 'Espacio de autoría', 'library');

/** Presses the shown Kimen button with this text. */
export async function press(browser, label) {
  await eventually(
    () => browser.execute((text) => {
      const buttons = [...document.querySelectorAll('ki-button')].filter((b) => b.textContent.replace(/\s+/g, ' ').trim() === text && b.getClientRects().length);
      // The empty library offers the same entry as a card whose title is a native button.
      const card = [...document.querySelectorAll('button.work-open')].find((n) => n.textContent.trim() === text && n.getClientRects().length);
      const inner = buttons[0]?.shadowRoot?.querySelector('button') ?? card;
      if (!inner || inner.disabled) return false;
      inner.click();
      return true;
    }, label),
    Boolean,
    { message: `pressing "${label}"` },
  );
}

/** Whether the shown Kimen button with this text is disabled. */
export const disabled = (browser, label) => browser.execute((text) => {
  const found = [...document.querySelectorAll('ki-button')].find((b) => b.textContent.replace(/\s+/g, ' ').trim() === text && b.getClientRects().length);
  return found ? found.shadowRoot.querySelector('button').disabled : null;
}, label);

/** The table of the plan: each row's cells. */
export const planRows = (browser) => browser.execute(() => {
  const text = (node) => node.textContent.replace(/\s+/g, ' ').trim();
  return [...document.querySelectorAll('[role="table"] [role="row"]')]
    .map((row) => [...row.children].flatMap((cell) => (cell.children.length > 0 ? [...cell.children].map(text) : [text(cell)])).filter(Boolean));
});

/** The text of the whole screen, one line. */
export const screenText = (browser) => browser.execute(() => document.body.innerText.replace(/\s+/g, ' ').trim());

/** Opens one group of the proposal from the list at the left. */
export async function openGroup(browser, label) {
  await eventually(
    () => browser.execute((name) => {
      const button = [...document.querySelectorAll('nav[aria-label="Grupos"] button')]
        .find((b) => [...b.childNodes].some((n) => n.nodeType === 3 && n.data.trim() === name));
      button?.click();
      return Boolean(button);
    }, label),
    Boolean,
    { message: `the group "${label}" in the list` },
  );
  await waitForText(browser, label);
}

/** Presses a button of the card of an item of the proposal. */
export async function pressInCard(browser, card, label) {
  await eventually(
    () => browser.execute((name, text) => {
      const found = [...document.querySelectorAll('.card')].find((c) => c.textContent.includes(name));
      const button = [...(found?.querySelectorAll('ki-button') ?? [])].find((b) => b.textContent.trim() === text);
      const inner = button?.shadowRoot?.querySelector('button');
      if (!inner) return false;
      inner.click();
      return true;
    }, card, label),
    Boolean,
    { message: `"${label}" in the card of "${card}"` },
  );
}

/** Writes in a field of the proposal, as the author does. */
export async function fill(browser, label, value) {
  await eventually(
    () => browser.execute((name, text) => {
      const field = [...document.querySelectorAll('ki-input')].find((f) => f.getAttribute('label') === name && f.getClientRects().length);
      if (!field) return false;
      field.value = text;
      field.dispatchEvent(new Event('input', { bubbles: true, composed: true }));
      return true;
    }, label, value),
    Boolean,
    { message: `the field "${label}"` },
  );
}

/**
 * Says that the file that is not Markdown is archived as it is. Since the product owner's decision of 2026-12-11 (E4),
 * a file that cannot be read waits for the author's choice before the conversion, so everything that applies the
 * migration decides it first.
 */
export const archiveWhatCannotBeRead = (browser) => press(browser, 'Archivar tal cual');

/** Asks for the proposal, accepts every group and decides the file that cannot be read, as step 3 offers. */
export async function acceptEverything(browser) {
  await press(browser, 'Ver el plan');
  await press(browser, 'Pedir la propuesta a la IA');
  await waitForText(browser, 'Aplicar la migración');
  for (const group of ['Personajes', 'Relaciones', 'Secretos', 'Ramas']) {
    await openGroup(browser, group);
    await press(browser, 'Aceptar el grupo');
  }
  await waitForText(browser, '4 de 4 grupos revisados');
  await archiveWhatCannotBeRead(browser);
}

/** From the library to the plan of a folder: «Importar un árbol», the folder in «Añadir árbol» and «Ver qué se convierte». */
export async function importTree(browser, folder = null) {
  // The library with trees has a button at its head; the empty one, a card.
  await eventually(() => browser.execute(() => {
    const way = [...document.querySelectorAll('vv-library .actions ki-button, vv-library-empty .work-open')].find((item) => /^Importar (un )?árbol$/.test(item.textContent.trim()));
    way?.click();
    return Boolean(way);
  }), Boolean, { message: 'the way to import a tree' });
  await eventually(() => browser.execute((folder) => {
    const rows = [...document.querySelectorAll('vv-folder-offers .folder')];
    const row = folder ? rows.find((row) => row.querySelector('b').textContent === folder) : rows.find((row) => row.getAttribute('aria-checked') === 'true');
    row?.click();
    return row?.getAttribute('aria-checked') === 'true';
  }, folder), Boolean, { message: `the folder ${folder ?? 'to import'} chosen in «Añadir árbol»` });
  await press(browser, 'Ver qué se convierte');
}

export const openTheFolder = async (browser) => {
  await importTree(browser);
  await waitForText(browser, 'Esto es lo que hay');
};

export const finished = (browser) => waitForText(browser, '«Tidewater» ya está en Vivarium');
