// gdd:tone-view-1 — The Tono opens in its Vista as DocTono draws it: its line, «Cómo suena <title>», the three layers, the four
// dials (with the place their paragraphs write, and «Añadir» where the text writes none), a card per head in the tone of its
// thread with its example, and «Sí» and «Nunca» with what Comprobar finds of a rule that names one of its checks.
// gdd:tone-view-2 — Dragging a dial rewrites only the number of the marker in its own paragraph, and every other byte stays.
// gdd:tone-view-3 — «Proponer un ejemplo» runs the AI for one head; the card shows the exact text it proposes, the one that
// breaks the rule never shows, and «Aceptar» writes that paragraph right after the head's.
// gdd:tone-view-4 — Pointing at a dial says the author's own sentence at the point where it stands (ComoSeUsa).
// gdd:guide-view-1 — The practice guide opens in its Vista as DocGuia draws it: what is practised now with its examples and
// how many of the last parts the log names it in, what else is practised, a reader's words, the list before publishing and
// what is settled.
// gdd:guide-view-2 — «Dar por asentado» asks first, then moves only that thing's paragraphs to «Lo que ya tienes», with its days.
// gdd:guide-view-3 — The list before publishing shows in Revisar, and a tick there is a tick in the guide's text.
// gdd:guide-view-4 — Pointing at a square of the trace says which entry of the log it is and whether it was worked on in it; the
// arrows go from one square to the next (ComoSeUsa).
// gdd:where-notes-1 — Dónde estamos's «Sin clasificar» edit in place, as every view's.
//
// Each test prepares Tidewater as tests/whole/support/tone-guide.mjs describes it (invented text), starts the debug build on
// 19 December 2026 and reads what the author sees and what the files hold.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { setTimeout as sleep } from 'node:timers/promises';
import { fakeClaude, goToReview } from '../support/claude-review.mjs';
import { launchAt } from '../support/resume.mjs';
import { removeSpace } from '../support/space.mjs';
import { chooseFromSpaceMenu, eventually, expandAll, openBranch, openWork, page, type } from '../support/ui.mjs';
import { inView } from '../support/document-views.mjs';
import { DISTANCE, GUIDE, GUIDE_FILE, NORA, PRACTISED, TONE, TONE_FILE, inToneGuide, toneGuideSpace } from '../support/tone-guide.mjs';
import { pointAt, pointAway, pointOver } from '../support/views.mjs';
import { LOOSE_LINE, WHERE_FILE, inWhere, openWhere, readView, whereSpace } from '../support/where-we-are.mjs';

const NOW = new Date(2026, 11, 19, 10, 0, 0);
const read = (space, file) => readFileSync(path.join(space, file), 'utf8');
const holds = (space, file, wanted, message) => eventually(() => read(space, file), (source) => source === wanted, { timeout: 10_000, message });

async function inSpace(run, options = {}) {
  const space = toneGuideSpace();
  const fake = options.review ? fakeClaude({ review: options.review }) : null;
  const app = await launchAt(space, NOW, fake ? { env: fake.env } : {});
  try {
    return await run({ browser: app.browser, space, fake });
  } finally {
    try {
      await app.close();
    } finally {
      fake?.close();
      removeSpace(space);
    }
  }
}

async function openTone(browser) {
  await openWork(browser);
  await page(browser, 'click', 'Raíces', 'navigator');
  await sleep(200);
  await page(browser, 'click', 'Tono', 'navigator');
  return eventually(() => inToneGuide(browser, 'tone'), (tone) => tone && tone.dials.length === 4 && tone.heads.length > 0, { message: 'the Tono in its Vista' });
}

async function openGuide(browser) {
  await openWork(browser);
  await chooseFromSpaceMenu(browser, 'Guía de práctica');
  return eventually(() => inToneGuide(browser, 'guide'), (guide) => guide && guide.practised, { message: 'the guide in its Vista' });
}

test('tone-view-1 · the Tono shows its layers, its four dials as the text places them, a card per head and the two lists with a count', () => inSpace(async ({ browser }) => {
  const tone = await openTone(browser);
  assert.ok(tone.bar.startsWith('La obra · Tono') && tone.bar.includes('Actualizado el 4 oct'), `tone-view-1: the line on top reads "${tone.bar}"`);
  assert.equal(tone.title, 'Cómo suena Tidewater');
  assert.equal(tone.titleItalic, 'Tidewater');
  assert.deepEqual(tone.layers.map((layer) => [layer.name, layer.current, layer.link]), [['Esta obra', true, false], ['Tu voz', false, true], ['El oficio', false, true]]);
  assert.match(tone.layers[1].line, /^La de .+ en cualquier historia$/);
  assert.ok(tone.sections.includes('Tres capas si chocan, manda la de arriba'), JSON.stringify(tone.sections));
  assert.ok(tone.sections.includes('El tono en cuatro diales arrastra para cambiarlo · la IA lo usa al proponer'), JSON.stringify(tone.sections));
  assert.deepEqual(
    tone.dials.map((dial) => [dial.name, dial.value, dial.thumb, dial.add]),
    [['Distancia', '3', true, false], ['Lo dicho y lo callado', '8', true, false], ['Ritmo', null, false, true], ['Humor', null, false, true]],
    'tone-view-1: a dial with no place in the text shows empty with «Añadir», never a guessed one',
  );
  assert.deepEqual(tone.dials[0].ends, ['Dentro de la cabeza', 'Desde fuera']);
  assert.equal(tone.dials[0].says, 'Pegada a quien mira. Nunca sabe más que ella.');
  assert.equal(tone.dials[2].says, 'Se acelera en las tormentas y se para en los silencios.');
  assert.deepEqual(tone.heads.map((head) => [head.initials, head.name, head.thread]), [['IC', 'Iris Calloway', '1'], ['NV', 'Nora', '2']]);
  assert.deepEqual(tone.heads[0].lines, ['Lo anota todo; la narración duda con ella.', 'Frases largas cuando se justifica.']);
  assert.equal(tone.heads[0].example, 'Lo había leído dos veces. Eso no lo hacía cierto.');
  assert.deepEqual(tone.heads[1].buttons, ['Proponer un ejemplo']);
  assert.ok(tone.heads[1].meta.includes('El ejemplo lo propone la IA y lo apruebas tú'));
  assert.deepEqual(tone.yes, ['Detalles concretos del puerto', 'Cortar justo después de lo que cambia']);
  assert.deepEqual(tone.never, [
    { rule: 'Comillas rectas en los diálogos', count: '1 aviso' },
    { rule: 'Escenas de secundarios a solas', count: null },
  ], 'tone-view-1: the rule that names a check of Comprobar has its findings; the one that names none has no number');
  assert.deepEqual(tone.notes, ['Cómo suena la obra', 'Este documento dice cómo suena la obra, por encima de la voz y del oficio.'], 'tone-view-1: the title goes with the note written under it');
}));

test('tone-view-2 · dragging a dial rewrites only its marker, and «Añadir» opens a dial\'s paragraph in place', () => inSpace(async ({ browser, space }) => {
  await openTone(browser);
  await inToneGuide(browser, 'dragDial', 'Distancia', 0.7);
  const moved = TONE.replace(DISTANCE, DISTANCE.replace('(3 de 10)', '(7 de 10)'));
  await holds(space, TONE_FILE, moved, 'tone-view-2: tone.md with only the dial\'s number changed');
  await eventually(() => inToneGuide(browser, 'tone'), (tone) => tone.dials[0].value === '7', { message: 'tone-view-2: the dial at 7' });
  await inToneGuide(browser, 'pressOnDial', 'Humor', 'Añadir');
  await eventually(() => inView(browser, 'read'), (view) => view.editing.length === 1, { message: 'tone-view-2: the new paragraph open in place' });
  await inView(browser, 'caretAtEndOfInPlace');
  await type(browser, 'Seco, y nunca en el clímax.');
  await inView(browser, 'pressInPlace', 'Enter');
  const humour = moved.replace('para en los silencios.\n', 'para en los silencios.\n\n**Humor.** Seco, y nunca en el clímax.\n');
  await holds(space, TONE_FILE, humour, 'tone-view-2: the new dial paragraph after the last dial\'s');
  const tone = await eventually(() => inToneGuide(browser, 'tone'), (now) => now.dials[3].says === 'Seco, y nunca en el clímax.', { message: 'tone-view-2: Humor with its sentence' });
  assert.equal(tone.dials[3].value, null, 'tone-view-2: the new dial has no place until the author gives it one');
}));

test('tone-view-3 · «Proponer un ejemplo» shows the exact text the AI proposes, and «Aceptar» writes it after the head', () => inSpace(async ({ browser, space, fake }) => {
  await openTone(browser);
  await inToneGuide(browser, 'pressOnHead', 'Nora', 'Proponer un ejemplo');
  const proposed = '**Ejemplo.** Bajó al muelle sin mirar atrás. La marea ya subía.';
  let head;
  try {
    head = await eventually(() => inToneGuide(browser, 'tone'), (tone) => tone.heads[1].proposed !== null, { timeout: 30_000, message: 'tone-view-3: the proposed example on Nora\'s card' });
  } catch (error) {
    if (fake.saw('error')) error.message += `\nthe fake model failed: ${fake.read('error')}`;
    throw error;
  }
  assert.equal(head.heads[1].proposed, proposed, 'tone-view-3: the card shows the exact raw text');
  assert.deepEqual(head.heads[1].buttons, ['Aceptar', 'Descartar']);
  const results = JSON.parse(fake.read('head-example-results'));
  assert.deepEqual(results.map((result) => result.isError), [true, false], 'tone-view-3: the two paragraphs are refused, the one paragraph kept');
  assert.match(fake.read('head-example-prompt'), /«Nora»/);
  assert.equal(read(space, TONE_FILE), TONE, 'tone-view-3: nothing is written before the author accepts');
  await inToneGuide(browser, 'pressOnHead', 'Nora', 'Aceptar');
  await holds(space, TONE_FILE, TONE.replace(`${NORA}\n`, `${NORA}\n\n${proposed}\n`), 'tone-view-3: the example right after Nora\'s paragraph');
  const tone = await eventually(() => inToneGuide(browser, 'tone'), (now) => now.heads[1].example !== null, { message: 'tone-view-3: Nora\'s example' });
  assert.equal(tone.heads[1].example, 'Bajó al muelle sin mirar atrás. La marea ya subía.');
}, { review: 'head-example' }));

test('tone-view-4 · pointing at a dial says the author\'s sentence at that point, and one with no paragraph says nothing', () => inSpace(async ({ browser }) => {
  await openTone(browser);
  assert.deepEqual(await pointAt(browser, '.dn-track', 'Distancia'), { title: 'Distancia', body: 'Pegada a quien mira. Nunca sabe más que ella.', foot: '3 de 10' });
  await pointAway(browser);
  assert.deepEqual(await pointAt(browser, '.dn-track', 'Ritmo'), { title: 'Ritmo', body: 'Se acelera en las tormentas y se para en los silencios.', foot: 'Sin posición' });
  await pointAway(browser);
  await pointOver(browser, '.dn-track', 'Humor');
  await sleep(600);
  assert.equal(await browser.execute(() => document.querySelector('.vv-tip-card') === null && document.querySelector('.dn-track[title]') === null), true, 'tone-view-4: a card over a dial the text does not have');
}));

test('tone-view-4 · the card of a dial says the figure the arrows take it to while it is open', () => inSpace(async ({ browser }) => {
  await openTone(browser);
  assert.equal((await pointAt(browser, '.dn-track', 'Distancia')).foot, '3 de 10');
  await browser.execute(() => [...document.querySelectorAll('.dn-track')].find((track) => track.getAttribute('aria-label') === 'Distancia').focus());
  await browser.keys(['ArrowRight']);
  await eventually(() => browser.execute(() => document.activeElement.getAttribute('aria-valuetext')), (words) => words === '4 de 10', { message: 'tone-view-4: the dial moved' });
  const foot = () => browser.execute(() => document.querySelector('.vv-tip-card footer')?.textContent ?? null);
  await eventually(foot, (words) => words === '4 de 10', { timeout: 10_000, message: 'tone-view-4: the card with the figure of the dial now' });
  assert.equal(await browser.execute(() => document.querySelectorAll('.vv-tip-card').length), 1, 'tone-view-4: one card');
}));

test('guide-view-1 · the guide shows what is practised with its examples and trace, the reader\'s words, the list and what is settled', () => inSpace(async ({ browser }) => {
  const guide = await openGuide(browser);
  assert.ok(guide.bar.endsWith('· para todas tus obras Vivarium te lo recuerda al preparar una parte y lo mira al revisar'), guide.bar);
  assert.equal(guide.title, 'Guía de práctica');
  assert.equal(guide.eyebrow, 'Ahora practicas · desde el 24 nov');
  assert.equal(guide.practised, 'Subtexto en el diálogo');
  assert.equal(guide.sentence, 'Que no digan lo que sienten.');
  assert.deepEqual(guide.examples, ['Así no —Estoy molesta porque llegaste tarde.', 'Así sí —¿Qué tal la travesía? —Larga. Como siempre.']);
  assert.deepEqual(guide.squares, [false, true, false, true], 'guide-view-1: the log\'s last four entries, oldest first');
  assert.equal(guide.worked, 'Lo trabajaste en 2 de las últimas 4 partes');
  assert.deepEqual(guide.also, [{ eyebrow: 'También · desde el 2 dic', title: 'Cerrar antes', worked: '1 de 4' }]);
  assert.equal(guide.quote, '«Se lee como una carta que nadie mandó.»');
  assert.equal(guide.who, 'Una lectora, sobre 2 (I) · 26 nov · Añadir lo que te dicen');
  assert.deepEqual(guide.checklist, [
    { text: '¿Algún diálogo dice lo que ya muestra la escena? Comprobar lo marca en amarillo.', checked: true },
    { text: '¿La parte acaba en lo que cambia?', checked: false },
    { text: 'Léela en voz alta una vez Escuchar la lee por ti.', checked: false },
  ]);
  assert.deepEqual(guide.history, [
    { title: 'Subtexto en el diálogo', state: 'En curso', when: 'desde 24 nov', done: false },
    { title: 'Cerrar antes', state: 'En curso', when: 'desde 2 dic', done: false },
    { title: 'Una sola cabeza por parte', state: 'Asentado: sin avisos en las últimas partes', when: 'oct – nov', done: true },
    { title: 'Menos adverbios en -mente', state: 'Asentado', when: 'ago – sep', done: true },
  ]);
  assert.deepEqual(guide.notes, ['Lo que ya tienes', 'Una nota suelta de la guía.'], 'guide-view-1: a note keeps the heading it was written under');
}));

test('guide-view-2 · «Dar por asentado» asks first, then moves only that thing\'s paragraphs to what is settled, with its days', () => inSpace(async ({ browser, space }) => {
  await openGuide(browser);
  await inToneGuide(browser, 'pressInGuide', 'Dar por asentado');
  const asking = await eventually(() => inToneGuide(browser, 'guide'), (guide) => guide.asking !== null, { message: 'guide-view-2: the question' });
  assert.ok(asking.asking.includes('¿Dar por asentado «Subtexto en el diálogo»?'), asking.asking);
  assert.equal(read(space, GUIDE_FILE), GUIDE, 'guide-view-2: nothing moves before the author confirms');
  await eventually(() => inToneGuide(browser, 'pressInGuide', 'Dar por asentado'), Boolean, { message: 'guide-view-2: confirming' });
  const settled = PRACTISED.replace('(desde el 24 de noviembre)', '(asentado del 24 de noviembre al 19 de diciembre de 2026)');
  const wanted = GUIDE.replace(PRACTISED, '').replace('## Lo que ya tienes\n\n', `## Lo que ya tienes\n\n${settled}`);
  await holds(space, GUIDE_FILE, wanted, 'guide-view-2: the guide with only those paragraphs moved');
  const guide = await eventually(() => inToneGuide(browser, 'guide'), (now) => now.practised === 'Cerrar antes', { message: 'guide-view-2: what is practised now' });
  assert.deepEqual(guide.history[1], { title: 'Subtexto en el diálogo', state: 'Asentado: que no digan lo que sienten', when: 'nov – dic', done: true });
}));

test('guide-view-4 · a square of the trace says which entry of the log it is and whether it was worked on, and the arrows pass between them', () => inSpace(async ({ browser }) => {
  await openGuide(browser);
  const squares = '.dg-focus .dg-sq i';
  assert.deepEqual(await pointAt(browser, squares, '11 dic'), { title: '11 dic', body: 'Subtexto en el diálogo: dos escenas.', foot: 'Lo trabajaste en esta parte' });
  await pointAway(browser);
  assert.deepEqual(await pointAt(browser, squares, '4 dic'), { title: '4 dic', body: 'Cerrar antes.', foot: 'No lo trabajaste en esta parte' });
  await pointAway(browser);
  await browser.execute((all) => [...document.querySelectorAll(all)].at(-1).focus(), squares);
  const here = () => browser.execute(() => document.activeElement.getAttribute('aria-label'));
  const passed = [await here()];
  for (let turn = 0; turn < 4; turn += 1) {
    await browser.keys('ArrowLeft');
    passed.push(await here());
  }
  assert.deepEqual(passed.map((label) => /^\S+ \S+/.exec(label)[0]), ['11 dic', '4 dic', '1 dic', '25 nov', '25 nov']);
  assert.equal(await browser.execute((all) => document.querySelectorAll(`${all}[tabindex="0"]`).length, squares), 1, 'guide-view-4: Tab stops at more than one square');
}));

test('guide-view-3 · the list before publishing shows in Revisar, and a tick there ticks the guide\'s text', () => inSpace(async ({ browser, space }) => {
  await openWork(browser);
  await expandAll(browser);
  await openBranch(browser, 'Parte (II)');
  await goToReview(browser);
  const review = await eventually(() => inToneGuide(browser, 'review'), Boolean, { message: 'guide-view-3: the list in Revisar' });
  assert.equal(review.heading, 'Antes de publicar, mírate esto');
  assert.deepEqual(review.items.map((item) => item.checked), [true, false, false]);
  assert.equal(review.items[1].text, '¿La parte acaba en lo que cambia?');
  await inToneGuide(browser, 'tick', 'review', 1);
  await holds(space, GUIDE_FILE, GUIDE.replace('- [ ] ¿La parte', '- [x] ¿La parte'), 'guide-view-3: only that box ticked in the guide');
  await eventually(() => inToneGuide(browser, 'review'), (now) => now.items[1].checked, { message: 'guide-view-3: the tick read again' });
}, { review: 'success' }));

// Corrected for v1-spec.md, «Six gestures»: a press opens the note and ↵ ends it.
test('guide-view-1 · a press on an example writes in that example\'s paragraph, not in the one of what is practised', () => inSpace(async ({ browser, space }) => {
  await openGuide(browser);
  await browser.execute(() => document.querySelector('.dg-focus .dg-ex > div:last-child').click());
  const view = await eventually(() => inView(browser, 'read'), (now) => now.editing.length === 1, { message: 'the example open in place' });
  assert.equal(view.editing[0], 'Así sí. —¿Qué tal la travesía? —Larga. Como siempre.', 'the paragraph of the example, with its words');
  await inView(browser, 'caretAtEndOfInPlace');
  await type(browser, ' Siempre.');
  await inView(browser, 'pressInPlace', 'Enter');
  await holds(space, GUIDE_FILE, GUIDE.replace('Como siempre.', 'Como siempre. Siempre.'), 'only that example changed');
}));

test('where-notes-1 · a note of Dónde estamos opens in place on a press, and ↵ saves exactly that paragraph', async () => {
  const space = whereSpace();
  try {
    await inWhere(space, async ({ browser }) => {
      await openWhere(browser);
      await inView(browser, 'pressCard', LOOSE_LINE);
      await eventually(() => inView(browser, 'read'), (view) => view.editing.length === 1, { message: 'where-notes-1: the note open in place' });
      await inView(browser, 'caretAtEndOfInPlace');
      await type(browser, ' Y otra más.');
      await inView(browser, 'pressInPlace', 'Enter');
      await holds(space, 'tidewater/where-we-are.md', WHERE_FILE.replace(LOOSE_LINE, `${LOOSE_LINE} Y otra más.`), 'where-notes-1: where-we-are.md with only that note changed');
      await eventually(() => readView(browser), (view) => view?.notes.includes(`${LOOSE_LINE} Y otra más.`), { message: 'where-notes-1: the note as saved' });
    });
  } finally {
    removeSpace(space);
  }
});
