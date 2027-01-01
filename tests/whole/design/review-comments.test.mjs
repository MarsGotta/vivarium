// gdd:comments-8 — The comments beside the part look as Revision.dc.html draws them, and what is done with them as the cells of
// EstadosRevision.dc.html draw it, light and dark (P8; E38). Both boards were redrawn on 24 December 2026.
import assert from 'node:assert/strict';
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { launchApp } from '../support/app.mjs';
import { fakeClaude } from '../support/claude-review.mjs';
import { PART_2 } from '../support/paths.mjs';
import { makeReviewSpace, NORM, openComments, reviewComment, seedComments, VOICE } from '../support/review-comments.mjs';
import { boards, piece } from '../support/same-words.mjs';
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

/**
 * What the words do not say of the cards. What closes a head, the model's name on the board and the card's menu in the app,
 * stands at its right end. A quote starts at the card's left edge, in line with the reason under it. A proposal
 * that only cuts shows the words it takes away, struck, inside those of its sentence that stay, in ink: the fixture keeps other
 * words around them than the board's, so they are measured, not read.
 */
const cardMeasures = {
  app: {
    cut: 'p:has(.vv-del):not(:has(.vv-add:not(:empty)))',
    quote: 'p.review-quote:not(:has(.vv-del))',
    reason: 'p.review-quote:not(:has(.vv-del)) + p',
    head: '.review-card-head',
    closes: '.review-card-head ki-icon-button',
  },
  drawn: {
    cut: 'p:has(.vv-del):not(:has(.vv-add))',
    quote: 'p[style*="font-prose"]:not(:has(span))',
    reason: 'p[style*="font-prose"]:not(:has(span)) + p',
    head: 'div:has(> ki-badge)',
    closes: 'div:has(> ki-badge) > span[style*="margin-left: auto"]',
  },
  read: ({ cut, quote, reason, head, closes }, { box, css }) => {
    const struck = cut.querySelector('.vv-del');
    const [before, after] = cut.textContent.split(struck.textContent).map((words) => words.trim());
    const walker = document.createTreeWalker(quote, NodeFilter.SHOW_TEXT);
    while (walker.nextNode() && !walker.currentNode.data.includes('«'));
    const mark = document.createRange();
    mark.setStart(walker.currentNode, walker.currentNode.data.indexOf('«'));
    mark.setEnd(walker.currentNode, walker.currentNode.data.indexOf('«') + 1);
    return {
      'from what closes the head to its right end': box(head).right - box(closes).right,
      'quote from the left edge of the reason': mark.getBoundingClientRect().left - box(reason).left,
      'ends before the cut': before.endsWith('en el chaquetón'),
      'goes on after the cut': after.startsWith('y'),
      'colour of what stays': css(cut, 'color'),
      'colour of what goes': css(struck, 'color'),
    };
  },
};

boards('comments-8 · the comments beside the part', commented(drawnComments), [
  { go: choose, board: 'Revision', within: PANEL, drawnWithin: PANEL, least: 6, measures: cardMeasures },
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

/**
 * The head of a thread: the quote beside the label, cut and small, instead of a paragraph of its own; and, under the thread, the
 * root's link right after the button before it. The drawn quote is other words than the fixture's, so it is measured, not read.
 */
const threadHead = {
  app: { head: '.review-card-head', badge: '.review-card-head ki-badge', quote: '.review-card-head .review-head-quote', link: 'vv-comment-actions .review-actions > ki-button:last-child' },
  drawn: { head: '.st-card > div', badge: '.st-card ki-badge', quote: '.st-card span.vv-meta', link: '.st-card > div:last-child > ki-button:last-child' },
  read: ({ head, badge, quote, link }, { box, css }) => ({
    'label whole': box(badge).width,
    'quote size': css(quote, 'font-size'),
    'quote colour': css(quote, 'color'),
    'quote typeface': css(quote, 'font-family').split(',')[0],
    'quote after the label': box(quote).left - box(badge).right,
    'quote on the line of the label': box(quote).height < 2 * parseFloat(css(quote, 'font-size')),
    'quote within the head': box(quote).right <= box(head).right + 0.5,
    'quotes in the prose typeface': [...head.parentElement.querySelectorAll('p')].filter((one) => css(one, 'font-family').startsWith('Literata')).length,
    'link after the button before it': box(link).left - box(link.previousElementSibling).right,
  }),
};

boards('comments-8 · a thread with the AI', commented(discussed), [
  // The remark proposes nothing: it is in full ink though its card is not the chosen one.
  { board: 'EstadosRevision', cell: 'P8 · Responder: hilo con la IA', within: 'vv-comment-card', least: 7, measures: threadHead },
]);
boards('comments-8, E38 · the proposal the AI changed in the thread', commented(updated), [
  { board: 'EstadosRevision', cell: 'E38 · La IA cambia su propuesta en el hilo', within: 'vv-comment-card', least: 8 },
]);
/** A head with no model's name to push the menu: it stands at the right end all the same. No board draws a card's menu. */
const menuAtTheEnd = async ({ browser }) => assert.equal(await browser.execute(() => {
  const head = document.querySelector('.review-card-head');
  return Math.round(head.getBoundingClientRect().right - head.querySelector('ki-icon-button').getBoundingClientRect().right);
}), 0, 'from the card’s menu to the right end of its head');

boards('comments-8 · a comment of one’s own', commented(own), [
  { go: menuAtTheEnd, board: 'EstadosRevision', cell: 'P8 · Rechazar con motivo y comentario propio', within: 'vv-comment-card', least: 4 },
]);
// With every one decided the panel says so, as SegundaLectura draws the line of a part with no comment to show.
const decided = (body) => [reviewComment(body, TYPO, { label: 'norma', proposal: 'tristeza', status: 'accepted' })];
boards('comments-8 · every comment decided', commented(decided), [
  { board: 'SegundaLectura', state: { e: 'bor' }, within: PANEL, drawnWithin: PANEL, least: 0,
    pieces: [piece('the line under the tabs', '.none-open', 'aside[aria-label="Panel"] p[style*="margin:8px 2px"]',
      ['font-size', 'line-height', 'color', 'margin-top', 'margin-left'])] },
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
