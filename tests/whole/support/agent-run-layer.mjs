// What a review, a close and a draft are given besides their own task: the same fixed layer the chat gets.
import assert from 'node:assert/strict';
import { existsSync, mkdirSync, readdirSync, writeFileSync } from 'node:fs';
import path from 'node:path';

const AGENT = '.vivarium/agent';

const put = (space, relative, text) => {
  mkdirSync(path.dirname(path.join(space, relative)), { recursive: true });
  writeFileSync(path.join(space, relative), text);
};

/** Her files for the team, as an author who has written some of them would have left them. */
export function seedTeam(space) {
  put(space, `${AGENT}/identity.md`, 'Somos el equipo de Marisa.\n');
  put(space, `${AGENT}/author.md`, 'Cuando revisa, quiere que se le pregunte primero qué pretendía.\n');
  put(space, `${AGENT}/memory.md`, '- [Cierre con gesto](memory/cierre.md) — acuerdo\n');
  put(space, `${AGENT}/memory/cierre.md`, '---\ntype: agreement\nstatus: accepted\nmodified: 2026-12-12\n---\nCerrar las escenas con un gesto, no con una idea.\n');
  put(space, `tidewater/${AGENT}/work.md`, 'En esta novela Iris no miente.\n');
  put(space, `tidewater/${AGENT}/memory.md`, '- [El faro](memory/faro.md)\n');
}

/** What the run was told, as the fake Claude wrote it down: her pieces, in the order of the chat's layer. */
export function assertFixedLayer(system) {
  assert.match(system, /^These pages are put together by Vivarium for every turn\./);
  assert.match(system, /## The editorial team\nSomos el equipo de Marisa\./);
  assert.match(system, /## The author, in her own words\nCuando revisa, quiere que se le pregunte primero/);
  assert.match(system, /## This work, in her own words\nEn esta novela Iris no miente\./);
  assert.match(system, /an index: open one with read_memory\)\n- \[Cierre con gesto\]\(memory\/cierre\.md\)/);
  assert.match(system, /in this work \(an index[^\n]*\n- \[El faro\]\(memory\/faro\.md\)/);
  assert.ok(system.indexOf('Somos el equipo') < system.indexOf('Iris no miente') && system.indexOf('Iris no miente') < system.indexOf('Cierre con gesto'));
  assert.doesNotMatch(system, /## Where she is/, 'what changes with each turn is not part of the fixed layer');
}

/** The files of fixed layers the app has waiting in its cache, below the launch's own HOME. */
export function waitingLayers(home) {
  const caches = path.join(home, 'Library', 'Caches');
  if (!existsSync(caches)) return [];
  return readdirSync(caches).flatMap((app) => {
    const folder = path.join(caches, app, 'agent-prompts');
    return existsSync(folder) ? readdirSync(folder) : [];
  });
}
