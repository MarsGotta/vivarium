// gdd:shell-2 … shell-5 — The states of the shell match PropEstados, light and dark, at 1440×900: «Escribes sin IA» in the panel, the
// one-line notice of a published part, Salud opened upward from the status bar in plain words, and the dialog that deletes, under a
// veil at 22 % with red on the action that deletes and nowhere else. The cell is compared by the words both say.
import assert from 'node:assert/strict';
import { mkdirSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { openPart2 } from '../support/design-page.mjs';
import { boards } from '../support/same-words.mjs';
import { eventually, openBranch, page } from '../support/ui.mjs';
import { PART_2_ID, chooseFromBranchMenu, openBranchMenu } from '../support/workspace-shell.mjs';

/** Two roots of Tidewater that declare the same alias, as the second row of «Salud se abre» draws it. */
function sharedAlias(space) {
  const roots = path.join(space, 'tidewater/roots');
  mkdirSync(path.join(roots, 'characters'), { recursive: true });
  mkdirSync(path.join(roots, 'places'), { recursive: true });
  writeFileSync(path.join(roots, 'characters/nora.md'), '---\ntype: Character\ntitle: Nora\nx-vivarium-alias: [Nora]\n---\n');
  writeFileSync(path.join(roots, 'places/casa-de-nora.md'), '---\ntype: Place\ntitle: Casa de Nora\nx-vivarium-alias: [Nora]\n---\n');
}

const withPart = async (appearance, work) => {
  const opened = await openPart2(appearance, { prepare: sharedAlias });
  try {
    await work(opened);
  } finally {
    await opened.close();
  }
};

const noRedInThePanel = async ({ browser }) => {
  const red = await browser.execute(() => [...document.querySelector('aside[aria-label="Panel"]').querySelectorAll('*')]
    .some((item) => /danger|error/i.test(`${item.localName} ${item.getAttribute('tone') ?? ''} ${item.className}`)));
  assert.equal(red, false, 'no red in the panel with no AI');
};

/** Part (I) of the prepared work is published: its text is protected and says so in one line. */
const published = async ({ browser }) => {
  await openBranch(browser, 'Parte (I)');
  await eventually(() => page(browser, 'find', 'Editar igualmente', 'editor'), (hits) => hits.length > 0, { message: 'the notice of the published part' });
};

const oneLine = async ({ browser }) => {
  const height = await browser.execute(() => [...document.querySelectorAll('main *')]
    .filter((item) => /^El texto \S+ está protegido\./.test(item.textContent.trim()) && item.textContent.includes('Editar igualmente'))
    .at(-1).getBoundingClientRect().height);
  assert.ok(height < 40, `the notice is one line (${height} points high)`);
};

const health = async ({ browser }) => {
  await eventually(() => page(browser, 'find', 'Salud: revisar', 'statusBar'), (hits) => hits.length > 0, { message: 'the dot of Salud, shown because something asks to be put right' });
  await page(browser, 'click', 'Salud: revisar', 'statusBar');
  await eventually(() => browser.execute(() => Boolean(document.querySelector('#project-health-details:popover-open'))), Boolean, { message: 'the popover of Salud' });
};

const upwardAndPlain = async ({ browser }) => {
  const found = await browser.execute(() => {
    const pop = document.querySelector('#project-health-details');
    return { above: document.querySelector('footer').getBoundingClientRect().top - pop.getBoundingClientRect().bottom, text: pop.textContent };
  });
  assert.ok(found.above > 0, `Salud opens above the status bar (${found.above})`);
  assert.doesNotMatch(found.text, /\.\.\/|\w\/\w|\d+ aviso/, 'plain words: no paths, no counters');
  await browser.execute(() => document.querySelector('#project-health-details').hidePopover());
};

const deleting = async ({ browser }) => {
  await openBranch(browser, 'Parte (II)');
  await openBranchMenu(browser, PART_2_ID);
  await chooseFromBranchMenu(browser, 'delete');
  await eventually(() => page(browser, 'find', 'Eliminar', 'dialog'), (hits) => hits.length > 0, { message: 'the delete dialog' });
};

/** The veil is the drawn one; the red of deleting is its own in the dark, where the drawn one leaves a white label under 4.5:1. */
const veilAndRed = async ({ browser }) => {
  const found = await browser.execute(() => {
    const dialog = document.querySelector('dialog[data-branch-dialog]');
    const inside = (name) => {
      const host = [...dialog.querySelectorAll('ki-button')].find((item) => item.textContent.trim() === name);
      return getComputedStyle(host.shadowRoot.querySelector('button') ?? host);
    };
    const channels = (color) => color.match(/[\d.]+/g).map(Number);
    const light = ([r, g, b]) => [r, g, b].map((v) => v / 255).map((v) => (v <= 0.03928 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4))
      .reduce((sum, v, at) => sum + v * [0.2126, 0.7152, 0.0722][at], 0);
    const [high, low] = [light(channels(inside('Eliminar').color)), light(channels(inside('Eliminar').backgroundColor))].sort((a, b) => b - a);
    const red = ([r, g, b, alpha = 1]) => alpha > 0 && r > 1.5 * g && r > 1.5 * b;
    return {
      veil: getComputedStyle(dialog, '::backdrop').backgroundColor,
      eliminar: red(channels(inside('Eliminar').backgroundColor)),
      cancelar: red(channels(inside('Cancelar').backgroundColor)),
      contrast: (high + 0.05) / (low + 0.05),
      // The veil's colour is the theme's own («--vv-scrim-rgb»): the ink in the light, black in the dark.
      scrim: matchMedia('(prefers-color-scheme: dark)').matches ? '0, 0, 0' : '30, 32, 28',
    };
  });
  assert.deepEqual({ veil: found.veil, eliminar: found.eliminar, cancelar: found.cancelar }, { veil: `rgba(${found.scrim}, 0.22)`, eliminar: true, cancelar: false });
  assert.ok(found.contrast >= 4.5, `the label of «Eliminar» reads at ${found.contrast.toFixed(2)}:1`);
};

/** «Guardado» and «Salud: revisar», alone at the left of the foot: with no copy in the cloud nothing stands between them. */
const foot = {
  app: { saved: 'vv-save-state', health: 'vv-project-health .health' },
  drawn: { saved: 'span', health: 'button' },
  read: ({ saved, health }, { box }) => ({ 'from «Guardado» to «Salud: revisar»': box(health).left - box(saved).right }),
};

/** The box of the dialog that deletes and what stands between its pieces. */
const deleteBox = ({ one }) => {
  const [dialog, title, body, button] = ['[role="dialog"]', '[role="dialog"] h2, [role="dialog"] h3', '[role="dialog"] p, .body', 'ki-button'].map(one);
  const css = getComputedStyle(dialog);
  return {
    width: dialog.getBoundingClientRect().width, corners: css.borderTopLeftRadius, padding: `${css.paddingTop} ${css.paddingLeft}`, shadow: css.boxShadow,
    'the title': getComputedStyle(title).fontSize,
    'from the title to the words': body.getBoundingClientRect().top - title.getBoundingClientRect().bottom,
    'from the words to the buttons': button.getBoundingClientRect().top - body.getBoundingClientRect().bottom,
  };
};

boards('shell-2 … shell-5 · the states of the shell', withPart, [
  { board: 'PropEstados', cell: 'Sin IA es un modo, no un error', within: 'aside[aria-label="Panel"]', least: 4 },
  { go: noRedInThePanel },
  { go: published, board: 'PropEstados', cell: 'Parte publicada, aviso de una línea', within: 'main', least: 3 },
  { go: oneLine },
  { board: 'PropEstado', props: { salud: 'aviso' }, within: 'footer', without: 'vv-project-health', drawnWithin: 'footer', least: 1, measures: foot },
  { go: health, board: 'PropEstados', cell: 'Salud se abre hacia arriba y en lenguaje llano', within: '#project-health-details, footer', least: 5 },
  { go: upwardAndPlain },
  { go: deleting, board: 'PropEstados', cell: 'Eliminar sin perder la ventana', within: 'vv-branch-dialog', least: 2, measure: deleteBox },
  { go: veilAndRed },
]);
