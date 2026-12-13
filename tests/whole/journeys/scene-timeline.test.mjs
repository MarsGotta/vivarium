// gdd:scene-timeline-1, scene-timeline-2, scene-timeline-3, scene-timeline-4, scene-timeline-5, scene-timeline-6
// (@assumed, owner decision of 2026-12-12)
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { snapshot } from '../support/space.mjs';
import { byKind, cards, checked, PART_2, SCENES, storyApp, storySpace } from '../support/scene-story.mjs';
import { eventually, page } from '../support/ui.mjs';

const authored = (space) => Object.fromEntries(Object.entries(snapshot(space)).filter(([file]) => !file.includes('.vivarium')));

async function inComprobar(t, options) {
  const space = storySpace(t, options);
  const { browser } = await storyApp(t, space, options?.app);
  const before = authored(space);
  const found = await checked(browser);
  return { space, browser, found, before };
}

test('scene-timeline-1 · a scene told after one it happens before is a card with its quote, its place and what to do, and nothing is written', async (t) => {
  const { space, found, before } = await inComprobar(t);
  const [card] = byKind(found, 'outOfOrder');
  assert.deepEqual({ ...card, buttons: undefined }, {
    kind: 'outOfOrder',
    badge: 'Cronología',
    place: 'Parte (II) · escena 2 · El puerto',
    quote: 'Iris esperaba desde la tarde.',
    said: 'Se cuenta después de la escena 1 (2026-11-16 20:30) y ocurre antes (2026-11-16 18:00), y no dice que sea un recuerdo.',
    fix: 'Qué hacer. Corrige la fecha, mueve la escena o ponle el tipo «Recuerdo».',
    buttons: undefined,
  });
  assert.deepEqual(card.buttons, ['Ir a la escena']);
  assert.deepEqual(authored(space), before, 'the author\'s files are byte-identical');
});

test('scene-timeline-2 · a scene whose kind says it looks back is not a card', async (t) => {
  const body = SCENES.replace('place: El puerto\npresent: Iris Calloway\n-->', 'place: El puerto\npresent: Iris Calloway\nkind: memory\n-->');
  const { found } = await inComprobar(t, { body });
  assert.deepEqual(byKind(found, 'outOfOrder'), []);
  assert.equal(byKind(found, 'cueContradicts').length, 1, 'the other scenes are still checked');
});

test('scene-timeline-3 · an opening that says the scene comes after, with an earlier date, quotes its sentence', async (t) => {
  const { found } = await inComprobar(t);
  const [card] = byKind(found, 'cueContradicts');
  assert.equal(card.quote, 'Al día siguiente, Nora volvió.');
  assert.equal(card.place, 'Parte (II) · escena 3');
  assert.match(card.said, /^Abre con «al día siguiente», pero su fecha \(2026-11-16 08:00\) no es posterior a la de la escena 1 \(2026-11-16 20:30\)\.$/);
});

test('scene-timeline-4 · a chapter outside the days its episode covers is one card, and a work that says nothing gets none', async (t) => {
  const { found } = await inComprobar(t);
  const outside = byKind(found, 'outsideSpan');
  assert.equal(outside.length, 1);
  assert.equal(outside[0].said, 'Ocurre fuera de los 7 días que cubre su episodio (del 2026-11-16 al 2026-11-22).');
  assert.equal(outside[0].place, 'Parte (II) · escena 4');
  const index = readFileSync(path.join(import.meta.dirname, '../../../fixtures/scene-story/tidewater/index.md'), 'utf8');
  const quiet = await inComprobar(t, { extra: [['tidewater/index.md', index.replace('x-vivarium-episode-span-days: 7\n', '')]] });
  assert.deepEqual(byKind(quiet.found, 'outsideSpan'), []);
});

test('scene-timeline-5 · Cronología draws the scenes in a lane under their part and marks the ones with a question', async (t) => {
  const space = storySpace(t);
  const { browser } = await storyApp(t, space);
  const before = authored(space);
  await page(browser, 'click', 'Cronología', 'titleBar');
  const chips = await eventually(() => browser.execute(() => [...document.querySelectorAll('vv-timeline .vv-scene-chip')].map((chip) => ({
    scene: Number(chip.dataset.scene),
    text: chip.querySelector('button').innerText.replace(/\s+/g, ' ').trim(),
    warned: chip.querySelector('button').classList.contains('warned'),
    label: chip.querySelector('button').getAttribute('aria-label'),
  }))), (list) => list.length >= 4, { message: 'the scene chips' });
  const second = chips.filter((chip) => chip.label.includes('Parte (II)'));
  assert.deepEqual(second.map(({ scene, text, warned }) => [scene, text, warned]), [
    [0, '2026-11-16 20:30 El puerto', false],
    [1, '2026-11-16 18:00 El puerto', true],
    [2, '2026-11-16 08:00', true],
    [3, '2026-11-30', true],
  ]);
  assert.match(second[1].label, /Tiene un aviso en Comprobar/);
  assert.deepEqual(authored(space), before, 'opening Cronología writes nothing');
});

test('scene-timeline-6 · the scene popover offers the places and characters the scene names, and Guardar writes them into the marker', async (t) => {
  const body = `${SCENES.split('* * *')[0]}* * *\n<!-- scene: sc2299 -->\n\nEn El puerto, Nora esperó a La vigía.\n`;
  const space = storySpace(t, { body });
  const { browser } = await storyApp(t, space);
  const file = path.join(space, PART_2);
  const before = readFileSync(file, 'utf8');
  await eventually(() => browser.execute(() => document.querySelectorAll('.vv-prose .vv-scene').length), (count) => count === 2);
  await browser.execute(() => document.querySelector('.vv-scene-break .vv-scene-tab').click());
  const offered = await eventually(() => browser.execute(() => [...document.querySelectorAll('.popover .choices ki-button')].map((button) => button.textContent.trim())),
    (list) => list.length > 0, { message: 'the suggestions' });
  assert.deepEqual(offered, ['El puerto', 'Nora Vance', 'Iris Calloway']);
  await page(browser, 'click', 'El puerto', 'dialog');
  await page(browser, 'click', 'Nora Vance', 'dialog');
  assert.equal(readFileSync(file, 'utf8'), before, 'choosing writes nothing');
  // The button enables itself once the page has taken the two choices: a click before that is lost, as on a loaded machine.
  await eventually(() => page(browser, 'isDisabled', 'Guardar', 'dialog'), (disabled) => disabled === false, { message: 'Guardar to be enabled' });
  await page(browser, 'click', 'Guardar', 'dialog');
  await eventually(() => readFileSync(file, 'utf8'), (now) => now !== before, { timeout: 8000, message: 'the marker written' });
  assert.match(readFileSync(file, 'utf8'), /<!-- scene: sc2299\nplace: El puerto\npresent: Nora Vance\n-->/);
});
