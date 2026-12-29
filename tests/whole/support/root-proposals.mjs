// A root with proposals nobody decided, read from the conversation files the chat leaves in the work.
import { createHash, randomUUID } from 'node:crypto';
import { mkdirSync, readdirSync, readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { NORA } from './root-actions.mjs';

export const PART_1 = 'branches/ep3-harvest-festival/ch-05-iris/part-1.md';
export const PART_2 = 'branches/ep3-harvest-festival/ch-05-iris/part-2.md';
export const ROLE = 'x-vivarium-role';

function suggestion(id, source, replacement, field = ROLE, quote = 'Vigila el puerto') {
  return {
    id, target: NORA.replace('tidewater/', ''), label: 'Nora Vance · Papel', quote, replacement, rationale: 'Lo dice el capítulo.',
    status: 'open', revision: createHash('sha256').update(source).digest('hex'), field, pending: null,
  };
}

/** Seeds one conversation holding an open proposal on Nora's role from a published part, and one from a draft part. */
export function seedProposals(space) {
  const source = readFileSync(path.join(space, NORA));
  const turn = (branch, label, proposal) => ({
    id: randomUUID(), branch: { id: branch, label }, quote: null, question: '¿Qué hace Nora?', model: 'claude-fake', reading: [],
    answer: 'Esto es lo que propongo.', stage: 'done', resetAt: null, proposals: [proposal], branchProposals: [],
  });
  const id = randomUUID();
  const folder = path.join(space, 'tidewater/.vivarium/conversations');
  mkdirSync(folder, { recursive: true });
  const first = suggestion('11111111-1111-4111-8111-111111111111', source, 'Custodia el puerto');
  const second = suggestion('22222222-2222-4222-8222-222222222222', source, 'Guarda el puerto', ROLE);
  writeFileSync(path.join(folder, `${id}.json`), `${JSON.stringify({
    version: 1, id, title: 'Nora', updatedAt: '2026-12-11T10:00:00Z',
    turns: [turn(PART_1, 'Parte (I)', first), turn(PART_2, 'Parte (II)', second)],
  })}\n`);
  return { id, first: first.id, second: second.id, file: path.join(folder, `${id}.json`) };
}

export function conversation(file) {
  return JSON.parse(readFileSync(file, 'utf8'));
}

export { readdirSync };
