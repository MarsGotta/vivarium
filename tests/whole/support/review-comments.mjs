import { randomUUID } from 'node:crypto';
import { mkdirSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { PART_2 } from './paths.mjs';
import { makeSpace } from './space.mjs';
import { expandAll, openBranch, openWork, page } from './ui.mjs';

export const LEAVES = `tidewater/.vivarium/leaves/${PART_2.slice('tidewater/'.length)}.json`;
export const DECISIONS = 'tidewater/.vivarium/decisions.jsonl';
export const VOICE = ', como hacía su padre,';
export const NORM = 'tristeza';
export const RATIONALE = 'El gesto ya lo cuenta.';

export function makeReviewSpace() {
  return makeSpace({ additions: [['space-additions/part-2-review.md', PART_2]] });
}

export function reviewComment(source, quote, changes = {}) {
  const offset = source.indexOf(quote);
  if (offset < 0) throw new Error(`Fixture lacks ${quote}`);
  const end = offset + quote.length;
  return {
    id: randomUUID(), author: 'ai', label: 'voz', quote,
    prefix: Array.from(source.slice(0, offset)).slice(-32).join(''),
    suffix: Array.from(source.slice(end)).slice(0, 32).join(''),
    rationale: RATIONALE, proposal: ',', status: 'open', reason: null,
    createdAt: '2026-12-09T12:00:00Z', thread: [], ...changes,
  };
}

export function seedComments(space, comments) {
  const file = path.join(space, LEAVES);
  mkdirSync(path.dirname(file), { recursive: true });
  writeFileSync(file, JSON.stringify({ version: 1, comments }));
}

export async function openComments(browser) {
  await openWork(browser);
  await expandAll(browser);
  await openBranch(browser, 'Parte (II)');
  await page(browser, 'click', 'Comentarios', 'panel');
}

export function commentHighlights(browser) {
  return browser.execute(() => [...document.querySelectorAll('.ProseMirror .vv-leaf')].map((mark) => mark.textContent));
}

/** Presses «Comentarios» in the panel, giving the panel back to the chat first when something else (the versions) holds it. */
export async function clickComments(browser) {
  if ((await page(browser, 'find', 'Cerrar y volver al chat', 'panel')).length) await page(browser, 'click', 'Cerrar y volver al chat', 'panel');
  await page(browser, 'click', 'Comentarios', 'panel');
}
