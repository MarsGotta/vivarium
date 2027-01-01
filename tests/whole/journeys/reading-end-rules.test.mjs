// What both apps say of a reading of «Revisar» that stopped (EstadosRevision); no window.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import '../support/ts-source.mjs';

const { goesOnWithCodex, sameModelReason, stoppedBody, stoppedTitle, stoppedWhy } = await import('../../../ui/src/rules/review/readings.ts');

test('after Claude\'s limit it goes on with Codex, when the Mac has it and it is not the one that stopped', () => {
  assert.equal(goesOnWithCodex('usageLimit', null, true), true);
  assert.equal(goesOnWithCodex('usageLimit', 'codex', true), false);
  assert.equal(goesOnWithCodex('usageLimit', 'claude', false), false);
  assert.equal(goesOnWithCodex('signedOut', 'claude', true), false);
});

test('it says why, what it had left and, with nobody else to read, when Claude is back', () => {
  const why = stoppedWhy('usageLimit', 'claude');
  const at = Date.parse('2026-12-24T18:00:00') / 1000;
  assert.equal(stoppedBody(why, { kept: 0, resetAt: at, codex: true }), why);
  assert.match(stoppedBody(why, { kept: 2, resetAt: at, codex: false }), /2.*18:00/);
  assert.equal(stoppedWhy('error', 'claude'), stoppedWhy('readingBranch', 'codex'));
  assert.equal(stoppedTitle('Historia'), 'La lectura se detuvo en Historia');
});

test('the same model for both is worth saying for a fallback, or for the reading against the facts', () => {
  assert.equal(sameModelReason('claude', ['continuidad'], null), 'chosen');
  assert.equal(sameModelReason('claude', ['voz'], null), null);
  assert.equal(sameModelReason('claude', ['voz'], 'codexOff'), 'codexOff');
});
