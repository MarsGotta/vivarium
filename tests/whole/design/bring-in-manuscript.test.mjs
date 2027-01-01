// gdd:bring-8 — The screens of bringing in a folder match their artboards, light and dark, and show only what works.
//
// Each test renders the artboards TraerObra, TraerObraPropuesta and EstadosMigracion (or their Oscuro twins) in WebKit at
// 1440×900, then goes through the app on the legacy space in the same appearance, with a 1440×900 web view: the
// inventory, the plan, the proposal, the applying, the interrupted state and the final report. At each step it
// measures what the drawing decides (the boxes and the computed styles of the page, the steps, the table, the group
// list, the cards, the footer) in the app and in the drawing, and compares them. The pages that are laid out by the
// window are compared place by place; the states drawn as cards in a board are compared from the card's own corner.
// The reviewer and the person compare the screenshots the test writes in GDD_EVIDENCE_DIR, or in a new temporary folder.
import assert from 'node:assert/strict';
import { mkdirSync, mkdtempSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { test } from 'node:test';
import { artboardRenderer } from '../support/artboard.mjs';
import { acceptEverything, archiveWhatCannotBeRead, openGroup, openTheFolder, press, screenText, withBringIn } from '../support/bring-in.mjs';
import { compare, inApp, onArtboard } from '../support/bring-in-design.mjs';
import { waitForText } from '../support/claude-review.mjs';
import { sizeViewport } from '../support/design-page.mjs';

const OUT = process.env.GDD_EVIDENCE_DIR ? path.resolve(process.env.GDD_EVIDENCE_DIR) : mkdtempSync(path.join(tmpdir(), 'vivarium-bring-in-'));
const STEPS = { step1: 0, step2: 1, step3: 2, step4: 3 };
const steps = Object.fromEntries(Object.entries(STEPS).map(([name, nth]) => [name, { css: '.step, li', nth }]));

// The page of each step, with the same copy in the app and in the drawing.
const plan = {
  title: { text: 'Importar un árbol', within: 'header' },
  ...steps,
  heading: { css: 'h1' },
  intro: { text: '«Tidewater», en', starts: true },
  count1: { css: 'strong', nth: 0 },
  count4: { css: 'strong', nth: 3 },
  table: { css: '[role="table"]' },
  head: { css: '[role="row"]', nth: 0 },
  row1: { css: '[role="row"]', nth: 1 },
  row2: { css: '[role="row"]', nth: 2 },
  row4: { css: '[role="row"]', nth: 4 },
  note: { text: 'Los originales quedan archivados y enlazados a su sustituto.' },
  back: { button: 'Atrás' },
  ask: { button: 'Pedir la propuesta a la IA' },
};
const planSkip = { title: ['left', 'width'], count1: ['left', 'width'], count4: ['left', 'width'], table: ['height'], intro: ['width', 'height'], row1: ['height'], row2: ['height'], row4: ['height'] };

const proposal = {
  ...steps,
  groups: { text: 'Grupos' },
  rowA: { css: '.vv-row', nth: 0 },
  rowB: { css: '.vv-row', nth: 1 },
  rowC: { css: '.vv-row', nth: 2 },
  rowD: { css: '.vv-row', nth: 3 },
  chosenIcon: { css: '.vv-row[aria-current="page"] ki-icon' },
  metaA: { css: '.vv-row-meta', nth: 0 },
  metaB: { css: '.vv-row-meta', nth: 1 },
  eyebrow: { text: 'Grupo 2 de 4' },
  heading: { css: 'h1' },
  source: { text: 'Extraído de', starts: true },
  discard: { button: 'Descartar el grupo' },
  accept: { button: 'Aceptar el grupo' },
  name: { text: 'Nora e Iris' },
  status: { text: 'firme' },
  correct: { button: 'Corregir' },
  fieldBetween: { text: 'Entre' },
  fieldLabel: { text: 'Etiqueta' },
  fieldBible: { text: 'De la biblia' },
  alert: { css: 'ki-alert' },
  progress: { css: 'ki-progress' },
  reviewed: { text: '1 de 4 grupos revisados' },
  apply: { button: 'Aplicar la migración' },
};
const proposalSkip = { eyebrow: ['width'], heading: ['width'], source: ['width'], alert: ['top'], status: ['left'], correct: ['left'], name: ['width'] };

const inScope = (probes, within, withinNth) => Object.fromEntries(Object.entries(probes).map(([name, q]) => [name, { ...q, within, withinNth }]));

const inventory = {
  title: { text: 'Esto es lo que hay' },
  first: { text: 'Biblia' },
  second: { text: 'Manuscrito' },
  third: { text: 'Tono y skills' },
  fourth: { text: 'Sin reconocer' },
  meta: { css: '.vv-meta', nth: 0 },
  meta4: { css: '.vv-meta', nth: 3 },
  action: { button: 'Ver el plan' },
};
const applying = {
  title: { text: 'Convirtiendo el árbol' },
  progress: { css: 'ki-progress' },
  saved: { text: 'Versión de antes guardada' },
};
const stopped = {
  title: { text: 'La migración se detuvo' },
  body: { text: 'Se cerró Vivarium en el paso 4', starts: true },
  when: { css: '.vv-meta', nth: 0 },
  resume: { button: 'Retomar donde se quedó' },
  undo: { button: 'Deshacer la migración' },
};
const report = {
  title: { text: '«Tidewater» ya está en Vivarium' },
  label1: { text: 'raíces' },
  label4: { text: 'a revisar a mano' },
  open: { button: 'Abrir el árbol' },
  undo: { button: 'Deshacer la migración' },
};

async function shot(browser, name) {
  const png = Buffer.from(await browser.takeScreenshot(), 'base64');
  writeFileSync(path.join(OUT, `${name}.png`), png);
}

for (const [appearance, prefix] of [['light', ''], ['dark', 'Oscuro']]) {
  test(`bring-8 · in the ${appearance} appearance every step and state matches ${prefix}TraerObra, ${prefix}TraerObraPropuesta and ${prefix}EstadosMigracion, and shows only what works`, async () => {
    mkdirSync(OUT, { recursive: true });
    const renderer = await artboardRenderer();
    try {
      const drawn = {
        plan: onArtboard((await renderer.render(`${prefix}TraerObra`)).page),
        proposal: onArtboard((await renderer.render(`${prefix}TraerObraPropuesta`)).page),
        states: onArtboard((await renderer.render(`${prefix}EstadosMigracion`, { width: 1440, height: 1360 })).page),
      };
      await withBringIn({ appearance, hold: 3 }, async ({ app, browser, claude, start }) => {
        await sizeViewport(browser, 1440, 900);
        const state = (frame, nth) => ({ within: frame, withinNth: nth });
        const at = (side, probes, frame) => (frame ? side.take(inScope(probes, frame.within, frame.withinNth), { css: frame.within, nth: frame.withinNth }) : side.take(probes));
        const measure = async (what, probes, skip, { artFrame, appFrame, board = drawn.plan } = {}) => {
          const wanted = await at(board, probes, artFrame);
          const inTheApp = Object.fromEntries(Object.entries(probes).map(([name, q]) => [name, q.app ?? q]));
          const got = await at(inApp(app().browser), inTheApp, appFrame);
          compare(`${what} (${appearance})`, wanted, got, { skip });
        };

        // Step 1: the inventory, a card of the board of states.
        await openTheFolder(browser);
        await measure('the inventory', inventory, { title: ['width'], first: ['width'], second: ['width'], third: ['width'], fourth: ['width'], meta: ['left', 'width'], meta4: ['left', 'width'] },
          { board: drawn.states, artFrame: state('.st-frame', 0), appFrame: state('section.frame') });
        await shot(app().browser, `inventory-${appearance}`);
        const words = await screenText(browser);
        // Corrected on the product owner's decision of 2026-12-11 (E4, E5): the states «Archivo que no se puede leer» and
        // «Conflicto con un archivo que ya existe» work, and the plan and the proposal ask them. The inventory is only a
        // list, so it still shows none of their controls.
        assert.ok(!/Archivar tal cual|Omitir|Ver las dos|Quedarme con la que hay|Usar la de la biblia/.test(words), 'the inventory shows a decision that belongs to the plan');

        // Step 2: the plan.
        await press(browser, 'Ver el plan');
        await waitForText(browser, 'Qué se convierte en qué');
        await measure('the plan', plan, planSkip);
        await shot(app().browser, `plan-${appearance}`);

        // Step 3: the proposal, with the first group accepted and the second one open.
        await press(browser, 'Pedir la propuesta a la IA');
        await waitForText(browser, 'Aplicar la migración');
        await openGroup(browser, 'Personajes');
        await press(browser, 'Aceptar el grupo');
        await openGroup(browser, 'Relaciones');
        await waitForText(browser, '1 de 4 grupos revisados');
        await measure('the proposal', proposal, proposalSkip, { board: drawn.proposal });
        assert.ok(claude.saw('proposed'));
        await shot(app().browser, `proposal-${appearance}`);

        // A group longer than the window scrolls above the foot, which keeps its height: the button stays where it is drawn.
        await openGroup(browser, 'Ramas');
        await measure('the foot under a long group', { apply: proposal.apply }, {}, { board: drawn.proposal });

        // Step 4: applying, held after three files.
        for (const group of ['Secretos', 'Ramas']) {
          await openGroup(browser, group);
          await press(browser, 'Aceptar el grupo');
        }
        await openGroup(browser, 'Relaciones');
        await press(browser, 'Aceptar el grupo');
        await waitForText(browser, '4 de 4 grupos revisados');
        // The owner's decision of 2026-12-11 (E4): the file that is not Markdown is decided before the conversion.
        await archiveWhatCannotBeRead(browser);
        await press(browser, 'Aplicar la migración');
        await waitForText(browser, 'Convirtiendo el árbol');
        await waitForText(browser, 'Versión de antes guardada');
        await measure('the applying state', applying, { title: ['width'], saved: ['width'], progress: ['width'] },
          { board: drawn.states, artFrame: state('.st-frame', 3), appFrame: state('section.frame') });
        await shot(app().browser, `applying-${appearance}`);

        // The interrupted state: Vivarium stopped, the library offers the card.
        await app().crash();
        const next = await start({ VIVARIUM_DEBUG_MIGRATION_HOLD: '' });
        await waitForText(next, 'La migración se detuvo');
        await sizeViewport(next, 1440, 900);
        await measure('the interrupted migration', stopped, { title: ['width', 'family'], body: ['width', 'family'], when: ['width', 'family'] },
          { board: drawn.states, artFrame: state('ki-card', 0), appFrame: state('ki-card', 0) });
        await shot(app().browser, `interrupted-${appearance}`);

        // The final report.
        await press(next, 'Retomar donde se quedó');
        await waitForText(next, '«Tidewater» ya está en Vivarium');
        await measure('the final report', report, { title: ['width'], label1: ['left', 'width'], label4: ['left', 'width'] },
          { board: drawn.states, artFrame: state('.st-frame', 5), appFrame: state('section.frame') });
        await shot(app().browser, `report-${appearance}`);
      });
    } finally {
      await renderer.close();
    }
  });
}
