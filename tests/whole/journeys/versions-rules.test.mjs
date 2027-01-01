// What the list of versions says of a version, for the Mac and the phone alike. Plain TypeScript with no framework, so it is run
// as it is.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import '../support/ts-source.mjs';

const { versionRows } = await import('../../../ui/src/rules/writing/versions.ts');

/** Noon of a day on this computer's clock, in seconds. */
const noon = (year, month, day) => new Date(year, month - 1, day, 12).getTime() / 1000;

const listed = (name, now) => {
  const version = { id: 'a', at: now, automatic: false, subject: `Versión con nombre: ${name}` };
  return versionRows([version], 0, now)[1].primary;
};

test('the version a publication keeps says its day as the list says days', () => {
  const now = noon(2026, 3, 20);
  assert.equal(listed('Publicada el 2026-03-20', now), 'Publicada hoy');
  assert.equal(listed('Publicada el 2026-03-19', now), 'Publicada ayer');
  assert.equal(listed('Publicada el 2026-03-03', now), 'Publicada el 3 mar');
  assert.equal(listed('Publicada el 2025-12-31 (2)', now), 'Publicada el 31 dic 2025 (2)');
});

test('a name of hers stays as she wrote it', () => {
  const now = noon(2026, 3, 20);
  for (const name of ['Publicada el martes', 'Antes de cortar 2026-03-03', 'Publicada el 2026-03-03 en la web']) assert.equal(listed(name, now), name);
});
