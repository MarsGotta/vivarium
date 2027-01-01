// gdd:second-3, second-8 — Approving a part and its second reading look as SegundaLectura, SegundaLecturaFin,
// SegundaLecturaFallo and the cells of AprobarEstados draw them, light and dark: calm, no warning color, and the setting is a
// switch of «Modelos y salud». Redrawn on 24 December 2026: the reading is a card under the title, not the state popover.
import assert from 'node:assert/strict';
import { launchApp } from '../support/app.mjs';
import { fakeClaude } from '../support/claude-review.mjs';
import { checkContrast } from '../support/contrast.mjs';
import { makeReviewSpace } from '../support/review-comments.mjs';
import { boards } from '../support/same-words.mjs';
import { approve, cardOf, FINDING, press, toastOf, until, withReading } from '../support/second-reading.mjs';
import { healthRowsSeen, openSection } from '../support/settings.mjs';
import { removeSpace } from '../support/space.mjs';
import { eventually, waitForLibrary } from '../support/ui.mjs';

const CARD = 'vv-second-reading .card';
/** AprobarEstados draws the card small; SegundaLecturaFallo, the whole screen, says how its buttons look. */
const SMALL = 'the small button of the cell stands for the one the whole screens (SegundaLecturaFin, SegundaLecturaFallo) draw';
/** A remark with nothing to accept, as the boards draw what a reading leaves. */
const second = { quote: 'Iris caminaba delante', label: 'oficio', rationale: '«Todavía» sale tres veces en seis líneas.' };

const reading = (options) => (appearance, work) => withReading({ ...options, appearance }, (context) => work(context));

/** No alert and no ink button on the card: the reading is told, not announced (S33). */
async function calm(browser) {
  const drawn = await browser.execute((card) => ({
    alerts: document.querySelectorAll(`${card} :is(ki-alert, [tone="warning"], [tone="error"])`).length,
    ink: [...document.querySelectorAll(`${card} ki-button`)].filter((button) => button.getAttribute('variant') === 'primary').length,
  }), CARD);
  assert.deepEqual(drawn, { alerts: 0, ink: 0 });
}

const PANEL = 'aside[aria-label="Panel"]';
/** The place kept for the comments to come starts where the board's does, under the line of the tabs. */
const waitingPlace = {
  app: { tabs: '.vv-tab-line', coming: '.coming' },
  drawn: { tabs: '.vv-tab-line', coming: '.sl-c' },
  read: ({ tabs, coming }, { box }) => ({ 'from the line of the tabs to the waiting card': box(coming).top - box(tabs).bottom }),
};

boards('second-3, E83 · while the part is read', reading({ orders: { hold: true } }), [
  { go: async ({ browser, codex }) => {
    await approve(browser);
    await cardOf(browser, 'Codex está leyendo la parte (II)');
    // The board is drawn at its second reading of the three.
    codex.letRuns(1);
    await until(browser, (shown) => shown.card?.phases[1] === 'Escritura:now', 'the second reading of the three');
    await calm(browser);
    await checkContrast(browser, 'the reading under way', ['Parar', 'Puedes seguir escribiendo']);
  }, board: 'SegundaLectura', within: CARD, drawnWithin: '.sl', least: 6 },
  { board: 'SegundaLectura', within: PANEL, drawnWithin: PANEL, least: 0, measures: waitingPlace },
]);

boards('second-3, E84 · read, with comments', reading({ codex: [FINDING, second] }), [
  { go: async ({ browser }) => {
    await approve(browser);
    await cardOf(browser, 'Codex la ha leído y deja 2 comentarios');
    await until(browser, (shown) => shown.groups?.length === 1, 'the group of the panel');
    await calm(browser);
    await checkContrast(browser, 'the reading ended', ['Aprobar', 'Seguir en borrador']);
  }, board: 'SegundaLecturaFin', within: CARD, drawnWithin: '.sl', least: 3 },
  // The remark that proposes no change is a quiet card: its words in ink and three ways to answer it.
  { board: 'SegundaLecturaFin', within: 'vv-comment-card', drawnWithin: '.sl-c', least: 4, must: ['Resuelto', 'No me convence', 'Responder'] },
  { board: 'AprobarEstados', cell: 'Con comentarios', within: CARD, least: 3, but: { Aprobar: SMALL, 'Seguir en borrador': SMALL } },
  { go: async ({ browser }) => {
    await press(browser, 'Aprobar');
    await toastOf(browser, 'Parte (II) aprobada');
  }, board: 'AprobarEstados', cell: 'Sin IA', within: 'ki-toast', least: 1 },
]);

boards('second-3 · it could not be read', reading({ orders: { run: 'expired' }, claude: { review: 'second' } }), [
  { go: async ({ browser }) => {
    await approve(browser);
    await cardOf(browser, 'Codex no ha podido leerla');
  }, board: 'SegundaLecturaFallo', within: CARD, drawnWithin: '.sl', least: 3 },
  { board: 'AprobarEstados', cell: 'No ha podido leerla', within: CARD, least: 3,
    but: { 'Volver a intentarlo': SMALL, 'Que la lea Claude': SMALL, 'Aprobar sin lectura': SMALL } },
]);

boards('second-3 · the usage limit', reading({ orders: { run: 'limit' } }), [
  { go: async ({ browser }) => {
    await approve(browser);
    await cardOf(browser, 'Codex ha llegado a su límite');
  }, board: 'AprobarEstados', cell: 'Límite de uso', within: CARD, least: 2,
    but: { 'Que la lea Claude': SMALL, 'Aprobar sin lectura': SMALL } },
]);

/** Where the action of a notice stands: from its words, and from the edge of the pill. */
const noticeAction = ({ words }) => {
  const pill = document.querySelector('ki-toast, [data-chosen] .vv-toast').getBoundingClientRect();
  const [said, act] = [words('Lectura parada'), words('Seguir')];
  return { between: Math.round(act.left - said.right), edge: Math.round(pill.right - act.right), height: Math.round(pill.height) };
};

boards('second-3 · stopped', reading({ codex: [FINDING], orders: { hold: true } }), [
  { go: async ({ browser }) => {
    await approve(browser);
    await cardOf(browser, 'Codex está leyendo la parte (II)');
    await press(browser, 'Parar');
    await toastOf(browser, 'Lectura parada');
  }, board: 'AprobarEstados', cell: 'Parar', within: 'ki-toast', least: 2, measure: noticeAction },
]);

boards('second-3 · with a single model', reading({ codex: null, claude: { review: 'hold' }, settings: { secondReading: true } }), [
  { go: async ({ browser }) => {
    await approve(browser);
    await cardOf(browser, 'Claude está leyendo la parte (II)');
  }, board: 'AprobarEstados', cell: 'Con un solo modelo conectado', within: CARD, least: 1 },
]);

const settings = async (appearance, work) => {
  const space = makeReviewSpace();
  const claude = fakeClaude({});
  let app;
  try {
    app = await launchApp(space, { appearance, env: claude.env });
    await waitForLibrary(app.browser);
    await work({ app, browser: app.browser });
  } finally {
    await app?.close();
    claude.close();
    removeSpace(space);
  }
};

boards('second-8 · the setting is a switch, and «Pulir mi voz» is not in Modelos', settings, [
  { go: async ({ browser }) => {
    await openSection(browser, 'Modelos y salud', 'Segunda lectura antes de aprobar');
    // A row of the health fades in once it is looked at, so the panel is measured once its rows have been in view.
    await browser.execute(() => document.querySelector('vv-health-settings').scrollIntoView({ block: 'start' }));
    await healthRowsSeen(browser);
    await browser.execute(() => document.querySelector('vv-models-settings ki-switch').scrollIntoView({ block: 'center' }));
    await eventually(() => browser.execute(() => document.getAnimations().every((animation) => animation.playState !== 'running' || animation.effect.getTiming().iterations === Infinity)),
      Boolean, { message: 'the rows faded in' });
    await checkContrast(browser, 'the models panel', ['Segunda lectura antes de aprobar']);
    assert.deepEqual(await browser.execute(() => {
      const switches = [...document.querySelectorAll('vv-models-settings ki-switch')];
      return [switches.length, switches[0].textContent.trim(), getComputedStyle(switches[0]).display];
    }), [1, 'Segunda lectura antes de aprobar', 'block'], '«Pulir mi voz» lives only in Ajustes › Voz (PropEstados cell 8)');
  }, board: 'AprobarEstados', cell: 'El ajuste', within: 'vv-models-settings ki-switch', least: 2 },
]);
