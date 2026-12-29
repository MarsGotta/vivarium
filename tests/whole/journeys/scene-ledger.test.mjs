// gdd:scene-ledger-1, scene-ledger-2, scene-ledger-3, scene-ledger-4, scene-ledger-5, scene-ledger-6, scene-ledger-7
// (@assumed, owner decision of 2026-12-12)
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { readHistory, waitForRead } from '../support/claude-review.mjs';
import { withConsistency, openPart2 } from '../support/consistency.mjs';
import { pressReview, waitForResult } from '../support/norm.mjs';
import { byKind, checked, SCENES, storyApp, storySpace } from '../support/scene-story.mjs';
import { eventually, page } from '../support/ui.mjs';

test('scene-ledger-2 · a character who says a nickname that is not theirs is a card, and the ones who may say it are not', async (t) => {
  const space = storySpace(t, { body: `${SCENES}\n* * *\n\n—Ven, Ris —dijo Theo—. Nora ya está aquí.\n\n—Soy Iris, no Ris —dijo Iris.\n\nLa llamó Ris.\n` });
  const { browser } = await storyApp(t, space);
  const found = await checked(browser);
  const aliases = byKind(found, 'restrictedAlias');
  assert.equal(aliases.length, 1, JSON.stringify(aliases));
  // Corrected for E161: the view is «Descubrimientos».
  assert.equal(aliases[0].badge, 'Descubrimientos');
  assert.equal(aliases[0].quote, 'Ven, Ris');
  assert.equal(aliases[0].said, 'Mara Quill dice «Ris», un apodo de Iris Calloway que no es suyo.');
  assert.equal(aliases[0].fix, 'Qué hacer. Cambia el apodo en esta línea, o añade a Mara Quill a quienes lo usan en la ficha de Iris Calloway.');
});

test('scene-ledger-4 and scene-ledger-5 · a fact referred to before the scene where its character learns it, or by one who does not know it, is a card', async (t) => {
  const space = storySpace(t);
  const { browser } = await storyApp(t, space);
  const found = await checked(browser);
  const facts = byKind(found, 'unknownFact');
  assert.deepEqual(facts.map(({ quote, said }) => [quote, said]), [
    ['¿Dónde están las cartas?', 'Nora Vance habla de «las cartas» antes de la escena donde lo sabe (Parte (II) · escena 4).'],
    ['Dame el fajo', 'Iris Calloway habla de «el fajo», pero en la ficha de Las cartas figura que no lo sabe.'],
  ]);
  assert.equal(facts[1].fix, 'Qué hacer. Cambia la línea, o quita a Iris Calloway de quienes no lo saben.');
});

test('scene-ledger-6 · a line whose speaker the text does not name raises nothing', async (t) => {
  const body = '<!-- scene: sc1 -->\n\n—¿Dónde están las cartas?\n\n—Ven, Ris —dijo, mirando a Theo.\n\n—Dame el fajo —le dijo a Iris.\n\nMara dijo que Ris no volvería.\n';
  const space = storySpace(t, { body });
  const { browser } = await storyApp(t, space, undefined, 'Dónde están las cartas');
  await pressReview(browser);
  await waitForResult(browser);
  await new Promise((resolve) => setTimeout(resolve, 600));
  assert.deepEqual(await browser.execute(() => document.querySelectorAll('vv-story-warning-card').length), 0);
});

test('scene-ledger-3 · the nickname field is in the character form with a row for each user', async (t) => {
  const space = storySpace(t);
  const { browser } = await storyApp(t, space);
  await page(browser, 'click', 'Raíces', 'navigator');
  await eventually(() => page(browser, 'find', 'Iris Calloway', 'navigator'), (hits) => hits.length > 0, { message: 'the roots' });
  await page(browser, 'click', 'Iris Calloway', 'navigator');
  const shown = await eventually(() => page(browser, 'shownText', 'editor'), (text) => text.includes('Apodos que solo usan algunos'), { message: 'the field' });
  assert.match(shown, /nora-vance\.md|Nora Vance/);
  assert.match(shown, /Ris/);
});

test('scene-ledger-7 · the consistency check reads the warnings and the ledger at a scene through the tools', () =>
  withConsistency({ kind: 'knowledge', codex: 'signedOut' }, async (browser, fake) => {
    await openPart2(browser);
    // On 24 December 2026 «Revisar» and «Comprobar» became one (documento.md, P8): the consistency check is «Historia»,
    // asked for with «Leer la parte»; only it is marked here.
    await readHistory(browser);
    await waitForRead(browser);
    const story = JSON.parse(fake.read('claude-story'));
    assert.ok(Array.isArray(story.sceneChecks.warnings), 'read_scene_checks answered');
    assert.ok(Array.isArray(story.sceneChecks.storyOrder));
    assert.equal(story.sceneKnowledge.scene.index, 0, 'read_knowledge answered for a scene');
    assert.ok(Array.isArray(story.sceneKnowledge.restrictedNicknames));
    assert.match(fake.read('claude-root'), /Theo \(roots\/characters\/theo\.md\): does not know yet/);
  }));
