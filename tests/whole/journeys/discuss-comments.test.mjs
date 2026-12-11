// gdd:discuss-1, discuss-2, discuss-3, discuss-4, discuss-5, discuss-6
import assert from 'node:assert/strict';
import { writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { launchApp } from '../support/app.mjs';
import { fakeClaude, goToReview, QUOTE, waitForText } from '../support/claude-review.mjs';
import { PART_2 } from '../support/paths.mjs';
import { DECISIONS, LEAVES, makeReviewSpace, openComments, reviewComment, seedComments } from '../support/review-comments.mjs';
import { bytes, removeSpace, splitBranch, text } from '../support/space.mjs';
import { eventually, page } from '../support/ui.mjs';

const REPLY = 'No, Iris todavía no lo sabe.';
const ANSWER = 'Entonces cambio la propuesta.';
const UPDATED = 'Una propuesta distinta';
const click = (browser, label) => page(browser, 'click', label, 'panel');
const leaves = (space) => JSON.parse(text(space, LEAVES)).comments;

async function visit(outcome, run) {
  const space = makeReviewSpace();
  const fake = fakeClaude({ review: outcome });
  let app;
  const open = async () => {
    await app?.close();
    app = await launchApp(space, { env: fake.env });
    await openComments(app.browser);
    return app.browser;
  };
  try {
    await run({ space, fake, open });
  } finally {
    await app?.close();
    fake.close();
    removeSpace(space);
  }
}

function seed(space, changes = {}, additional = []) {
  const { body } = splitBranch(bytes(space, PART_2));
  const comment = reviewComment(body, QUOTE, { proposal: 'El muelle olía a salitre', ...changes });
  seedComments(space, [comment, ...additional]);
  return comment;
}

async function reply(browser, words) {
  await waitForText(browser, 'Responder', 'panel');
  await click(browser, 'Responder');
  await (await browser.$('textarea[aria-label="Responder"]')).setValue(words);
  await click(browser, 'Enviar');
}

async function proposal(browser) {
  await waitForText(browser, ANSWER, 'panel');
  assert.equal(await browser.execute(() => document.querySelector('vv-comment-card .vv-add')?.textContent), UPDATED);
}

test('discuss-1 and discuss-5 · a reply updates the original card and the next run sees its saved thread', () => visit('discuss', async ({ space, fake, open }) => {
  const original = seed(space);
  const before = bytes(space, PART_2);
  let browser = await open();
  await reply(browser, REPLY);
  await proposal(browser);
  const [updated] = leaves(space);
  assert.equal(updated.id, original.id);
  assert.equal(updated.proposal, UPDATED);
  assert.deepEqual(updated.thread.map(({ author, text }) => [author, text]), [['author', REPLY], ['ai', ANSWER]]);
  const context = JSON.parse(fake.read('thread'));
  assert.equal(context.rationale, original.rationale);
  assert.equal(context.proposal, original.proposal);
  assert.deepEqual(context.thread.map(({ text }) => text), [REPLY]);

  browser = await open();
  await proposal(browser);
  await waitForText(browser, REPLY, 'panel');
  fake.set('connected', 'discuss-answer');
  await reply(browser, '¿Puedes explicarlo?');
  await eventually(() => leaves(space)[0].thread.length, (length) => length === 4, { message: 'the second exchange' });
  assert.deepEqual(JSON.parse(fake.read('thread')).thread.map(({ text }) => text), [REPLY, ANSWER, '¿Puedes explicarlo?']);
  assert.equal(leaves(space)[0].proposal, UPDATED);
  assert.deepEqual(bytes(space, PART_2), before);

  await click(browser, 'Aceptar');
  await eventually(() => leaves(space)[0].status, (status) => status === 'accepted', { message: 'the accepted revision' });
  assert.equal(text(space, PART_2), before.toString().replace(QUOTE, UPDATED));
}));

test('discuss-1 · an unusable replacement leaves the answer and current proposal on the card', () => visit('discuss', async ({ space, open }) => {
  const { body } = splitBranch(bytes(space, PART_2));
  const original = reviewComment(body, QUOTE, { proposal: 'El muelle olía a salitre' });
  seedComments(space, [original]);
  const marked = text(space, PART_2).replace('muelle olía a sal y a gasóleo', '**muelle olía a sal y a gasóleo**');
  writeFileSync(path.join(space, PART_2), marked);
  const browser = await open();
  await reply(browser, REPLY);
  await waitForText(browser, ANSWER, 'panel');
  assert.equal(leaves(space)[0].proposal, original.proposal);
  assert.equal(text(space, PART_2), marked);
}));

test('discuss-5 · reopening a detached comment restores its exchange and proposal', () => visit('discuss', async ({ space, open }) => {
  seed(space);
  let browser = await open();
  await reply(browser, REPLY);
  await proposal(browser);
  writeFileSync(path.join(space, PART_2), text(space, PART_2).replace(QUOTE, ''));
  browser = await open();
  await click(browser, '1 comentario suelto: su fragmento ya no está');
  for (const words of [REPLY, ANSWER, UPDATED]) await waitForText(browser, words, 'panel');
  assert.equal(await browser.execute(() => document.querySelector('.review-loose .vv-add')?.textContent), UPDATED);
}));

test('discuss-2 · sending a selection creates an author thread with a proposal', () => visit('discuss', async ({ space, fake, open }) => {
  const before = bytes(space, PART_2);
  const browser = await open();
  assert.equal(await page(browser, 'selectWord', 2, 'quedo'), true);
  await waitForText(browser, 'Comentar', 'editor');
  await page(browser, 'click', 'Comentar', 'editor');
  const note = '¿Funciona esta palabra?';
  await (await browser.$('textarea[aria-label="Comentario tuyo"]')).setValue(note);
  await waitForText(browser, 'Enviar a la IA', 'editor');
  await page(browser, 'click', 'Enviar a la IA', 'editor');
  await proposal(browser);
  const [comment] = leaves(space);
  assert.equal(comment.author, 'author');
  assert.equal(comment.quote, 'quedo');
  assert.equal(comment.rationale, note);
  assert.deepEqual(comment.thread.map(({ text }) => text), [ANSWER]);
  assert.equal(JSON.parse(fake.read('thread')).rationale, note);
  assert.deepEqual(bytes(space, PART_2), before);

  await click(browser, 'Aceptar');
  await eventually(() => leaves(space)[0].status, (status) => status === 'accepted', { message: 'the accepted suggestion from Claude' });
  assert.equal(leaves(space)[0].author, 'author');
  const decision = text(space, DECISIONS).trim().split('\n').map((line) => JSON.parse(line))
    .find((entry) => entry.commentId === comment.id);
  assert.equal(decision.proposedBy, 'ai');
  assert.equal(decision.decidedBy, 'author');
}));

test('discuss-3 · label and status filters intersect', () => visit('success', async ({ space, open }) => {
  const { body } = splitBranch(bytes(space, PART_2));
  seedComments(space, [
    reviewComment(body, QUOTE, { rationale: 'Voz abierta' }),
    reviewComment(body, QUOTE, { label: 'norma', rationale: 'Norma abierta' }),
    reviewComment(body, QUOTE, { label: 'norma', status: 'rejected' }),
    reviewComment(body, QUOTE, { label: 'norma', quote: 'Cita borrada', rationale: 'Norma suelta' }),
    reviewComment(body, QUOTE, { status: 'accepted' }),
  ]);
  const browser = await open();
  await waitForText(browser, 'Norma', 'panel');
  await click(browser, 'Norma');
  const cards = () => browser.execute(() => [...document.querySelectorAll('vv-comment-card')].map((card) =>
    [card.querySelector('ki-badge').textContent.trim(), card.querySelector('.review-byline').textContent.trim()]));
  assert.equal((await cards()).length, 1);
  await waitForText(browser, 'Norma abierta', 'panel');
  await click(browser, '1 comentario suelto: su fragmento ya no está');
  await waitForText(browser, 'Norma suelta', 'panel');
  await click(browser, 'Norma');
  await click(browser, 'Resueltos');
  await click(browser, 'Resueltos');
  assert.deepEqual(await cards(), [['Norma', 'Rechazado']]);
  assert.equal(await browser.execute(() => document.querySelector('.review-loose')), null);
  assert.deepEqual(await browser.execute(() => [...document.querySelectorAll('vv-comment-panel ki-button[toggle]')]
    .filter((button) => button.selected).map((button) => button.textContent.trim())), ['Norma', 'Resueltos']);
  await click(browser, 'Todas');
  assert.equal((await cards()).length, 2);
  await click(browser, 'Abiertos');
  await waitForText(browser, 'Voz abierta', 'panel');
  await waitForText(browser, 'Norma abierta', 'panel');
}));

test('discuss-4 · four lenses start checked, the norm lens is left to the check, and only checked lenses reach Claude', () => visit('success', async ({ fake, open }) => {
  const browser = await open();
  await goToReview(browser);
  assert.deepEqual(await browser.execute(() => [...document.querySelectorAll('ki-dialog[open] ki-checkbox')].map((lens) =>
    [lens.textContent.trim(), lens.checked])), // Owner decision of 2026-12-11: the dialog follows the canvas (EstadosRevision): «Norma · se hace al comprobar» starts unchecked.
    [['Oficio', true], ['Voz', true], ['Tono', true], ['Continuidad', true], ['Norma · se hace al comprobar', false]]);
  await browser.execute(() => {
    const tone = [...document.querySelectorAll('ki-dialog[open] ki-checkbox')].find((item) => item.textContent.trim() === 'Tono');
    tone.shadowRoot.querySelector('input').click();
  });
  await page(browser, 'click', 'Revisar', 'dialog');
  await waitForText(browser, 'Revisión terminada');
  assert.deepEqual(JSON.parse(fake.read('lenses')), ['craft', 'voice', 'continuity']);
}));

test('discuss-4 · a voice-only review cannot save a norm comment', () => visit('unchecked-lens', async ({ space, fake, open }) => {
  const browser = await open();
  await goToReview(browser);
  await browser.execute(() => {
    for (const lens of document.querySelectorAll('ki-dialog[open] ki-checkbox')) {
      if (lens.textContent.trim() !== 'Voz' && lens.checked) lens.shadowRoot.querySelector('input').click();
    }
  });
  await page(browser, 'click', 'Revisar', 'dialog');
  await waitForText(browser, 'Reintentar', 'panel');
  assert.equal(JSON.parse(fake.read('unchecked-lens')), true);
  assert.deepEqual(JSON.parse(fake.read('criteria')), { voice: true, norm: false });
  assert.deepEqual(leaves(space).map(({ label }) => label), ['voz']);
}));

for (const outcome of ['discuss-invalid', 'discuss-stdout', 'discuss-interrupted']) {
  test(`discuss-6 · ${outcome} leaves only the author's pending reply`, () => visit(outcome, async ({ space, fake, open }) => {
    const { body } = splitBranch(bytes(space, PART_2));
    const other = outcome === 'discuss-invalid'
      ? reviewComment(body, 'gasóleo frío', { rationale: 'Otro comentario', root: null })
      : null;
    const original = seed(space, {}, other ? [other] : []);
    if (other) fake.set('connected', outcome, other.id);
    const before = bytes(space, PART_2);
    const browser = await open();
    await reply(browser, REPLY);
    await waitForText(browser, 'Reintentar', 'panel');
    const [saved, ...unrelated] = leaves(space);
    if (other) assert.deepEqual(JSON.parse(fake.read('isolation')), { reply: true, proposal: true });
    assert.deepEqual(unrelated, other ? [other] : []);
    assert.equal(saved.proposal, original.proposal);
    assert.deepEqual(saved.thread.map(({ author, text }) => [author, text]), [['author', REPLY]]);
    assert.deepEqual(bytes(space, PART_2), before);

    fake.set('connected', 'discuss');
    await click(browser, 'Reintentar');
    await proposal(browser);
    assert.deepEqual(leaves(space)[0].thread.map(({ text }) => text), [REPLY, ANSWER]);
    assert.deepEqual(leaves(space).slice(1), other ? [other] : []);
  }));
}
