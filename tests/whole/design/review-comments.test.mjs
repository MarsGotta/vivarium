// gdd:comments-8 — The comments beside the part look as Revision.dc.html draws them, and what is done with them as the cells of
// EstadosRevision.dc.html draw it, light and dark (P8; E38). Both boards were redrawn on 24 December 2026.
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { launchApp } from '../support/app.mjs';
import { fakeClaude } from '../support/claude-review.mjs';
import { PART_2 } from '../support/paths.mjs';
import { makeReviewSpace, NORM, openComments, reviewComment, seedComments, VOICE } from '../support/review-comments.mjs';
import { boards } from '../support/same-words.mjs';
import { bytes, removeSpace, splitBranch } from '../support/space.mjs';
import { eventually, page } from '../support/ui.mjs';

const BELL = 'Durante un rato solo se oyó el agua contra los pilotes.';
/** The boards' part misspells «tristeza»; the fixture's is made to say the same. */
const TYPO = 'tristesa';
const PANEL = 'aside[aria-label="Panel"]';

/** The three comments the board draws, with its words, over the fragments the fixture's part has. */
const drawnComments = (body) => [
  reviewComment(body, BELL, { label: 'continuidad', model: 'codex', proposal: null, root: 'roots/objects/campana.md',
    rationale: 'En la parte (I) solo Nora conoce la campana. Si aquí Iris la reconoce, contradice la raíz; si no reacciona, como ahora, funciona.' }),
  reviewComment(body, TYPO, { label: 'norma', model: 'claude', proposal: 'tristeza', rationale: 'Lleva tilde: hiato de vocal cerrada tónica.' }),
  reviewComment(body, VOICE, { label: 'voz', model: 'claude', proposal: '', rationale: 'El gesto ya lo cuenta. En tus partes publicadas cortas la explicación justo aquí.' }),
];

const commented = (seed) => async (appearance, work) => {
  const space = makeReviewSpace();
  // The root the board's first card links.
  mkdirSync(path.join(space, 'tidewater/roots/objects'), { recursive: true });
  writeFileSync(path.join(space, 'tidewater/roots/objects/campana.md'), '---\ntype: Object\ntitle: La campana\n---\n');
  const fake = fakeClaude();
  const part = path.join(space, PART_2);
  writeFileSync(part, readFileSync(part, 'utf8').replace(NORM, TYPO));
  seedComments(space, seed(splitBranch(bytes(space, PART_2)).body));
  let app;
  try {
    app = await launchApp(space, { appearance, env: fake.env });
    await openComments(app.browser);
    await eventually(() => app.browser.execute(() => document.querySelectorAll('vv-comment-card, vv-comment-panel .vv-chip').length), (count) => count > 0, { message: 'the comments' });
    await work({ app, browser: app.browser, space });
  } finally {
    await app?.close();
    fake.close();
    removeSpace(space);
  }
};

/** The board draws the first card as the one she is on: she clicks its fragment in the text. */
const choose = ({ browser }) => browser.execute(() => [...document.querySelectorAll('.ProseMirror .vv-leaf')]
  .find((mark) => mark.textContent.startsWith('Durante')).click());

boards('comments-8 · the comments beside the part', commented(drawnComments), [
  { go: choose, board: 'Revision', within: PANEL, drawnWithin: PANEL, least: 6 },
]);

const discussed = (body) => [
  reviewComment(body, BELL, { label: 'continuidad', model: 'codex', proposal: null, root: 'roots/objects/campana.md',
    rationale: 'En la parte (I) solo Nora conoce la campana.', thread: [
      { author: 'author', text: 'Iris también estaba en el muelle, ¿no?', at: '2026-12-09T12:00:00Z' },
      { author: 'ai', model: 'codex', text: 'Sí, pero es de fuera: lo dice la raíz «La campana», desde 6 (I).', at: '2026-12-09T12:01:00Z' },
    ] }),
];
const updated = (body) => [
  reviewComment(body, VOICE, { label: 'voz', model: 'claude', proposal: ', con el cuello subido,', proposalUpdated: true, thread: [
    { author: 'author', text: 'No, Iris todavía no lo sabe.', at: '2026-12-09T12:00:00Z' },
    { author: 'ai', model: 'claude', text: 'Entonces que no mire el abrigo. Cambio la propuesta.', at: '2026-12-09T12:01:00Z' },
  ] }),
];
// One accepted, as it stays among the resolved ones, and one whose fragment the part no longer has.
const GONE = 'como quien espera un barco';
const settled = (body) => [
  reviewComment(body, TYPO, { label: 'norma', proposal: 'tristeza', status: 'accepted' }),
  reviewComment(`${body} ${GONE}`, GONE, { label: 'voz', proposal: null, rationale: 'La imagen funciona; no la repitas en el capítulo 9.' }),
];
const own = (body) => [
  reviewComment(body, VOICE, { author: 'author', label: null, proposal: null, rationale: 'Revisar el ritmo de toda esta escena mañana.' }),
];

/** EstadosRevision draws every card's words in full ink; Revision.dc.html, the whole screen, only those of the card she is on. */
const NOT_CHOSEN = 'Revision.dc.html, the whole screen, draws the words of a card that is not chosen in the second ink';

boards('comments-8 · a thread with the AI', commented(discussed), [
  { board: 'EstadosRevision', cell: 'P8 · Responder: hilo con la IA', within: 'vv-comment-card', least: 7,
    but: { 'En la parte (I) solo Nora conoce la campana.': NOT_CHOSEN } },
]);
boards('comments-8, E38 · the proposal the AI changed in the thread', commented(updated), [
  { board: 'EstadosRevision', cell: 'E38 · La IA cambia su propuesta en el hilo', within: 'vv-comment-card', least: 8 },
]);
boards('comments-8 · a comment of one’s own', commented(own), [
  { board: 'EstadosRevision', cell: 'P8 · Rechazar con motivo y comentario propio', within: 'vv-comment-card', least: 4 },
]);
boards('comments-8 · rejecting a proposal with its reason', commented((body) => [drawnComments(body)[2]]), [
  { go: ({ browser }) => page(browser, 'click', 'Rechazar', 'panel'), board: 'EstadosRevision', cell: 'P8 · Rechazar con motivo y comentario propio', within: 'vv-comment-card', least: 5,
    but: { 'Es mi estilo': 'drawn as the one being chosen' } },
]);
boards('comments-8 · the resolved ones and the loose ones', commented(settled), [
  { go: ({ browser }) => page(browser, 'click', 'Resueltos', 'panel'), board: 'EstadosRevision', cell: 'P8 · Resueltos y comentarios sueltos', within: 'vv-comment-panel', least: 5 },
  // The board draws the loose ones under the resolved; the app keeps them with the open ones, folded.
  { go: async ({ browser }) => {
    await page(browser, 'click', 'Abiertos', 'panel');
    await page(browser, 'click', '1 comentario suelto: su fragmento ya no está', 'panel');
  }, board: 'EstadosRevision', cell: 'P8 · Resueltos y comentarios sueltos', within: 'vv-comment-panel', least: 4,
    but: { Abiertos: 'the board has «Resueltos» chosen', Resueltos: 'the board has «Resueltos» chosen' } },
]);
