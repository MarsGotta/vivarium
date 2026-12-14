// gdd:charfunc-1 charfunc-2 charfunc-3 charfunc-4 charfunc-5 charfunc-6 charfunc-7 charfunc-8 charfunc-9 (@assumed, owner decision of 2026-12-12)
import assert from 'node:assert/strict';
import { mkdirSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { waitForText } from '../support/claude-review.mjs';
import { setTimeout as sleep } from 'node:timers/promises';
import { accept, action, authorFiles as closeFiles, later, pending, publish, waitForExit, withClose } from '../support/cycle-close.mjs';
import { openMetrics } from '../support/metrics.mjs';
import { decisionLines, openPart2, pressComprobar, proseOf, TYPED } from '../support/publish.mjs';
import { openRootView, unfoldRootTypes } from '../support/roots.mjs';
import { authorFiles, inFunction, stripCells, waitForStoryCards } from '../support/story-function.mjs';
import { bytes, text } from '../support/space.mjs';
import { PART_2 } from '../support/paths.mjs';
import { eventually, openWork, page, typeAtEnd } from '../support/ui.mjs';

const QUIET = /Nora aparece en 5 partes seguidas \(Parte \(I\) a Parte \(V\)\) y no mueve nada\./;
const STALLED = /El arco «El deshielo» está anunciado y no avanza desde hace 4 partes\. Avanzó por última vez en Parte \(I\)\./;

const withNoraAndArc = (space) => {
  mkdirSync(path.join(space, 'tidewater/roots/arcs'), { recursive: true });
  writeFileSync(path.join(space, 'tidewater/roots/characters/nora.md'), '---\ntype: Character\ntitle: Nora\n---\n\nNora.\n');
  writeFileSync(path.join(space, 'tidewater/roots/arcs/deshielo.md'), '---\ntype: Arc\ntitle: El deshielo\n---\n\nDe la desconfianza a la ayuda.\n');
};

test('charfunc-6, charfunc-7, charfunc-1 · Comprobar says who moves nothing and which arc stalls, with the sentence and what to do, and writes nothing', () =>
  inFunction(async (browser, space) => {
    const before = authorFiles(space);
    await openPart2(browser);
    await pressComprobar(browser);
    const cards = await waitForStoryCards(browser, ['function']);
    const card = cards.find((item) => item.group === 'function');
    assert.match(card.text, QUIET);
    assert.match(card.text, STALLED);
    assert.match(card.text, /«Nora la esperaba en la cocina/, 'the sentence where she appears in the first part of the run');
    assert.match(card.text, /Dale algo que mover en una próxima parte/);
    assert.match(card.text, /ajusta lo que anuncia outline\.md/);
    assert.doesNotMatch(card.text, /Iris aparece/, 'Iris moves something in every part');
    assert.deepEqual(authorFiles(space), before, 'looking at the checks writes nothing');
  }));

test('charfunc-6, charfunc-7 · Métricas shows the same warnings, and a part nobody looked at ends the run', () =>
  inFunction(async (browser, space) => {
    await openWork(browser);
    await openMetrics(browser);
    const cards = await waitForStoryCards(browser, ['function']);
    assert.match(cards[0].text, QUIET);
    assert.match(cards[0].text, STALLED);
    // Nora's third part is not looked at: her run is cut in two and neither is long enough.
    const third = path.join(space, 'tidewater/branches/ep3-harvest-festival/ch-05-iris/part-3.md');
    const source = text(space, 'tidewater/branches/ep3-harvest-festival/ch-05-iris/part-3.md');
    writeFileSync(third, source.replace(/x-vivarium-moves:\n  - "Iris: bebe sola"\n/, ''));
    await eventually(() => browser.execute(() => document.querySelector('vv-story-warnings')?.innerText ?? ''),
      (shown) => !QUIET.test(shown.replace(/\s+/g, ' ')), { message: 'the run cut at the part nobody looked at', timeout: 15_000 });
  }));

test('charfunc-8 · the root card of a character draws a cell for each part and the arc card the parts that advance it', () =>
  inFunction(async (browser) => {
    await openWork(browser);
    await page(browser, 'click', 'Raíces', 'navigator');
    await eventually(() => page(browser, 'find', 'Iris', 'navigator'), (hits) => hits.length > 0, { message: 'the roots' });
    await page(browser, 'click', 'Iris', 'navigator');
    await openRootView(browser, 'Iris');
    const iris = await eventually(() => stripCells(browser), (cells) => cells.length === 5, { message: 'the strip of Iris' });
    assert.deepEqual(iris.map((cell) => cell.state), ['moved', 'moved', 'moved', 'moved', 'moved']);
    assert.match(iris[0].title, /Parte \(I\): mueve «El deshielo»: se atreve a pedir ayuda/);
    assert.match(iris[1].title, /Parte \(II\): mueve vuelve al puerto/);
    await page(browser, 'click', 'Nora', 'navigator');
    await openRootView(browser, 'Nora');
    const nora = await eventually(() => stripCells(browser), (cells) => cells.length === 5, { message: 'the strip of Nora' });
    assert.deepEqual(nora.map((cell) => cell.state), ['quiet', 'quiet', 'quiet', 'quiet', 'quiet']);
    assert.match(nora[2].title, /aparece y no mueve nada/);
    // Corrected for S37 of the second review: the lateral opens with the people and their ties; the arcs' type is opened first.
    await unfoldRootTypes(browser);
    await page(browser, 'click', 'El deshielo', 'navigator');
    await openRootView(browser, 'El deshielo');
    const arc = await eventually(() => stripCells(browser), (cells) => cells.length === 5, { message: 'the strip of the arc' });
    assert.deepEqual(arc.map((cell) => cell.state), ['moved', 'absent', 'absent', 'absent', 'absent']);
  }));

test('charfunc-3, charfunc-5, charfunc-9 · the close proposes a function; accepting it writes only the part\'s front matter', () =>
  withClose({ review: 'close-function', prepare: withNoraAndArc }, async ({ browser, space, claude }) => {
    const before = closeFiles(space);
    await publish(browser);
    await waitForText(browser, '0 de 3 aceptadas');
    for (const words of ['Qué mueve cada personaje', 'Nora > El deshielo: le devuelve la llave']) await waitForText(browser, words);
    assert.deepEqual(pending(space).map(({ kind }) => kind).sort(), ['function', 'root', 'root']);
    assert.equal(claude.read('function-kept'), 'true');
    assert.equal(claude.read('function-repeat-same-card'), 'true', 'a retried request leaves one card');
    assert.equal(claude.read('function-refused'), '[true,true,true,true]', 'a character or an arc the work does not have, "../" and an absolute path are refused');
    const read = JSON.parse(claude.read('functions-read'));
    assert.equal(read.supported, true);
    const marked = bytes(space, PART_2);
    assert.equal(closeFiles(space)[PART_2] !== undefined, true);
    await accept(browser, 'le devuelve la llave');
    await waitForText(browser, '1 de 3 aceptadas');
    const after = bytes(space, PART_2);
    assert.equal(proseOf(after), proseOf(marked), 'the prose is byte-identical');
    assert.match(after.toString('utf8'), /x-vivarium-moves:\n {2}- "Nora > El deshielo: le devuelve la llave"\n/);
    const logged = decisionLines(space).map(JSON.parse).filter(({ kind }) => kind === 'acceptClose');
    assert.ok(logged.some(({ target, proposal }) => target.endsWith('part-2.md') && proposal === 'Nora > El deshielo: le devuelve la llave'), 'the decision is logged');
    assert.notDeepEqual(closeFiles(space), before);
  }));

test('charfunc-4 · the author edits the line before accepting it', () =>
  withClose({ review: 'close-function', prepare: withNoraAndArc }, async ({ browser, space }) => {
    await publish(browser);
    await waitForText(browser, '0 de 3 aceptadas');
    await action(browser, 'Editar', 'le devuelve la llave');
    const input = await browser.$('vv-cycle-close ki-textarea').shadow$('textarea');
    await input.setValue('Nora > El deshielo: perdona a Iris');
    await accept(browser, 'le devuelve la llave');
    await waitForText(browser, '1 de 3 aceptadas');
    assert.match(text(space, PART_2), /- "Nora > El deshielo: perdona a Iris"/);
    const logged = decisionLines(space).map(JSON.parse).filter(({ kind }) => kind === 'acceptClose');
    assert.ok(logged.some(({ edited, proposal }) => edited === true && proposal === 'Nora > El deshielo: perdona a Iris'));
  }));

test('charfunc-4 · rejecting a function changes no file of the work', () =>
  withClose({ review: 'close-function', prepare: withNoraAndArc }, async ({ browser, space }) => {
    await publish(browser);
    await waitForText(browser, '0 de 3 aceptadas');
    const before = closeFiles(space);
    await action(browser, 'Rechazar', 'le devuelve la llave');
    await action(browser, 'Rechazar', 'le devuelve la llave');
    await waitForText(browser, 'Rechazada');
    assert.deepEqual(closeFiles(space), before);
  }));

test('charfunc-3 · after accepting, the editor takes the part in again and the author keeps writing without a conflict', () =>
  withClose({ review: 'close-function', prepare: withNoraAndArc }, async ({ browser, space }) => {
    await publish(browser);
    await waitForText(browser, '0 de 3 aceptadas');
    await accept(browser, 'le devuelve la llave');
    await waitForText(browser, '1 de 3 aceptadas');
    await later(browser);
    await waitForExit(browser);
    const before = bytes(space, PART_2);
    await sleep(1500);
    // The closed part is published, so its text is locked until the author unlocks it (publication-state).
    await page(browser, 'click', 'Editar igualmente', null);
    await sleep(500);
    await typeAtEnd(browser, -1, TYPED, { gap: 20 });
    const saved = await eventually(() => bytes(space, PART_2), (now) => now.includes('Fin.'), { timeout: 10_000, message: 'the typed words saved' });
    assert.equal(proseOf(saved).replace(TYPED, ''), proseOf(before), 'only the typed words changed the prose');
    assert.match(saved.toString('utf8'), /x-vivarium-moves:\n {2}- "Nora > El deshielo: le devuelve la llave"\n/, 'the function is still in the front matter');
    const shown = await page(browser, 'shownText', 'editor');
    assert.doesNotMatch(shown ?? '', /fuera de Vivarium/);
  }));
