// gdd:publish-facts-1, publish-facts-2, publish-facts-3
// Owner decision of 2026-12-11: the line the Publicar artboard draws about draft facts belongs to the first version.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { launchApp } from '../support/app.mjs';
import { openDialogFromTitleBar, openPart2, publishEnv } from '../support/publish.mjs';
import { makeFactsSpace } from '../support/publish-facts.mjs';
import { removeSpace, snapshot, snapshotDiff } from '../support/space.mjs';

async function dialogFor(t, options) {
  const space = makeFactsSpace(options);
  t.after(() => removeSpace(space));
  const app = await launchApp(space, { env: publishEnv() });
  t.after(() => app.close());
  await openPart2(app.browser);
  const before = snapshot(space);
  const words = await openDialogFromTitleBar(app.browser);
  return { space, words, before };
}

const factsLine = (words) => words.find((word) => word.includes('de borrador a firme'));

test('publish-facts-1 · «Al marcarla» starts with the facts that come from this part, in the kit\'s words', async (t) => {
  const { space, words, before } = await dialogFor(t, {});
  assert.equal(factsLine(words), '2 hechos que salen de esta parte pasan de borrador a firmes: Nora Vance sabe de Las cartas; Las cartas.');
  assert.ok(words.indexOf(factsLine(words)) < words.findIndex((word) => word.startsWith('Se abre el cierre de ciclo')), 'before the cycle-close line');
  assert.equal(snapshotDiff(before, snapshot(space)), '', 'telling the facts writes nothing');
});

test('publish-facts-2 · a part nothing points to shows no such line', async (t) => {
  const { words } = await dialogFor(t, { facts: false });
  assert.equal(factsLine(words), undefined);
  assert.ok(words.some((word) => word.startsWith('Se abre el cierre de ciclo')));
});

test('publish-facts-3 · more than three facts name three and count the rest', async (t) => {
  const { words } = await dialogFor(t, { extra: 3 });
  assert.equal(factsLine(words), '5 hechos que salen de esta parte pasan de borrador a firmes: Hallazgo 1; Hallazgo 2; Hallazgo 3; y 2 más.');
});
