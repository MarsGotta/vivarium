// How the copy is said to be, for the Mac and the phone alike. Plain TypeScript with no framework, so it is run as it is.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import '../support/ts-source.mjs';

const { stateView } = await import('../../../ui/src/rules/cloud/cloud.ts');

const NOW = 1_800_000_000;
const running = (progress) => stateView({ state: { type: 'catchingUp', progress, incoming: null }, cut: null, pending: 0, questions: [], caughtUpAt: null }, NOW);

test('E128 · a space that is still coming is brought, and a first copy goes up', () => {
  const coming = running({ done: 3, total: 9, voice: 'here', trees: [{ name: 'Tidewater', state: 'coming' }] });
  assert.deepEqual([coming.title, coming.detail], ['Trayendo tu obra', '3 de 9 archivos']);
  const going = running({ done: 3, total: 9 });
  assert.deepEqual([going.title, going.detail], ['Subiendo tu obra', '3 de 9 archivos. Puedes seguir escribiendo.']);
});
