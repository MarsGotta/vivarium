// «Descubrimientos, caso por caso» (board EstadosDescubrimientos): each case in the built app, by the board's title.
import assert from 'node:assert/strict';
import { chmodSync, readFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { group, inDiscoveries, KEY, KEY_VALUES, panel, PART, press, root, said, scene, story, toast, until, WORK, write } from '../support/discoveries.mjs';
import { openPart } from '../support/add-to-root.mjs';
import { accept, publish, withClose } from '../support/cycle-close.mjs';
import { waitForText } from '../support/claude-review.mjs';
import { reviewComment } from '../support/review-comments.mjs';
import { launchApp } from '../support/app.mjs';
import { inOutline } from '../support/outline-views.mjs';
import { bytes, makeSpace, removeSpace } from '../support/space.mjs';
import { eventually, openView, openWork } from '../support/ui.mjs';

const file = (space) => readFileSync(path.join(space, KEY), 'utf8');
const at = (part) => `../../${part}`;
const extra = (number) => `branches/ep4-low-tide/ch-06-nora/part-${number}.md`;
const inner = (browser, selector) => browser.execute((selector) => [...document.querySelectorAll(selector)].map((item) => item.innerText.replace(/\s+/g, ' ').trim()).join(' | '), selector);
const branch = (level, order, number, text, status = 'draft') =>
  `---\ntype: Branch\nx-vivarium-level: ${level}\nstatus: ${status}\nx-vivarium-order: ${order}\n${number ? `x-vivarium-number: ${number}\n` : ''}---\n\n${text}\n`;
const byPath = (browser) => press(browser, 'vv-who-knows .vv-seg ki-segment', 'Recorrido');
const openWaiting = (browser, id, name) => press(browser, `vv-who-knows [data-group="${id}"] button.row`, name);

const person = (space, name) => write(space, `${WORK}/roots/characters/${name.toLowerCase()}.md`, root('Character', name));
const value = (who, know, part) => `      - { who: ${who === 'reader' ? who : `../characters/${who}.md`}, value: ${know}${part ? `, since: ${at(part)}` : ''} }\n`;
const waits = (who, part, know = 'knows') => `      - { who: ../characters/${who}.md, value: not-yet, planned: { value: ${know}, in: ${at(part)} } }\n`;

/** Four parts to come in chapter 6, so that there are several between two rows. */
function longer(space, values = KEY_VALUES) {
  story(space, values);
  for (const number of [3, 4]) write(space, `${WORK}/${extra(number)}`, branch('part', number, null, 'La marea subía.'));
}

/** Drags `from` onto `to`, letting go at `height` of its box. */
const drag = (browser, from, to, height) => browser.execute((from, to, height) => {
  const pick = ([selector, words]) => [...document.querySelectorAll(selector)].find((item) => !words || item.textContent.includes(words));
  const [source, target] = [pick(from), pick(to)];
  const box = target.getBoundingClientRect();
  const dataTransfer = new DataTransfer();
  const event = (type) => new DragEvent(type, { bubbles: true, cancelable: true, dataTransfer, clientX: box.left + 20, clientY: box.top + box.height * height });
  source.dispatchEvent(event('dragstart'));
  target.dispatchEvent(event('dragover'));
  return new Promise((done) => setTimeout(() => {
    const line = document.querySelector('vv-who-knows .falls')?.textContent ?? '';
    target.dispatchEvent(event('drop'));
    source.dispatchEvent(event('dragend'));
    done(line);
  }, 50));
}, from, to, height);

test('case «Arrastrarlo en Momentos» · between two rows the line says the part, and with several it asks which', () => inDiscoveries(async (browser, space) => {
  await until(() => group(browser, 'coming'), 'Theo se entera.');
  const lena = ['vv-who-knows [data-group="undecided"] button.row', 'La llave'];
  const theo = ['vv-who-knows [data-group="coming"] button.row', 'Theo se entera.'];
  const line = await drag(browser, lena, theo, 0.95);
  assert.equal(line, '6 (III)');
  await until(() => inner(browser, 'vv-discovery-parts'), '6 (IV)');
  assert.equal(file(space).includes('planned: { value: knows, in: ../../' + extra(3)), false);
  await press(browser, 'vv-discovery-parts button', '6 (IV)');
  await until(() => toast(browser), 'Lena se entera en 6 (IV)');
}, longer));

test('case «Arrastrarlo en Recorrido» · dropping on an episode with several parts asks which in a little list', () => inDiscoveries(async (browser, space) => {
  await byPath(browser);
  await until(() => said(browser), 'Sin decidir');
  await drag(browser, ['vv-who-knows .line button.mark', 'Elegir'], ['vv-who-knows .line .slot:nth-of-type(4)'], 0.5);
  await until(() => inner(browser, 'vv-discovery-parts'), '6 (I)');
  assert.match(await inner(browser, 'vv-discovery-parts'), /Episodio 4/);
  await press(browser, 'vv-discovery-parts button', '6 (I)');
  await eventually(() => file(space), (text) => /lena\.md[^}]*planned/.test(text), { message: 'placed' });
}));

test('case «Sospechar también es un momento» and «Quitar a alguien» · the menu of the panel turns what happens, takes out and undoes', () => inDiscoveries(async (browser, space) => {
  await openWaiting(browser, 'undecided', 'La llave');
  await press(browser, 'vv-who-knows aside button.turn');
  await until(() => inner(browser, 'vv-who-knows aside [role="menu"]'), 'Quitar a Lena');
  assert.equal(await inner(browser, 'vv-who-knows aside [role="menu"] [aria-checked="true"]'), 'Se entera');
  await press(browser, 'vv-who-knows aside [role="menu"] button', 'Empieza a sospecharlo');
  await until(() => toast(browser), 'Lena empieza a sospecharlo');
  await until(() => group(browser, 'undecided'), 'Lena empieza a sospecharlo.');
  const before = file(space);
  await openWaiting(browser, 'undecided', 'La llave');
  await press(browser, 'vv-who-knows aside button.turn');
  await press(browser, 'vv-who-knows aside [role="menu"] button', 'Quitar a Lena');
  await until(() => toast(browser), 'Lena ya no sale en «La llave»');
  await press(browser, 'vv-notices ki-button', 'Deshacer');
  await eventually(() => file(space), (text) => text === before, { message: 'back again' });
}));

test('case «La parte ya está escrita» · placing it in a written part asks in the panel for the sentence', () => inDiscoveries(async (browser) => {
  await openWaiting(browser, 'undecided', 'La llave');
  await press(browser, 'vv-who-knows aside button.link', 'Ver más partes');
  await press(browser, 'vv-who-knows aside button.option', '5 (I)');
  await until(() => panel(browser), 'Ya está escrita. ¿En qué frase se entera?');
  assert.match(await panel(browser), /Señalarla en el texto/);
  await press(browser, 'vv-who-knows aside ki-button', 'Ahora no');
  await eventually(() => panel(browser), (text) => !text.includes('Ya está escrita'), { message: 'left for later' });
}));

test('case «Qué cree mientras tanto» · what she types is saved by itself in the root', () => inDiscoveries(async (browser, space) => {
  await openWaiting(browser, 'undecided', 'La llave');
  await until(() => panel(browser), 'Hasta entonces, Lena cree');
  await browser.execute(() => {
    const field = document.querySelector('vv-who-knows aside ki-textarea');
    field.value = 'Que no hay ninguna llave';
    field.dispatchEvent(new Event('change', { bubbles: true }));
  });
  await eventually(() => file(space), (text) => text.includes('believes: Que no hay ninguna llave'), { message: 'kept' });
}));

test('case «Dos en el mismo episodio» and «Muchos a la vez» · circles join, say the chapters and count the rest', () => inDiscoveries(async (browser) => {
  await byPath(browser);
  const marks = () => inner(browser, 'vv-who-knows .line button.mark');
  await until(marks, '6 y 7');
  assert.match(await marks(), /\+4/);
  assert.match(await marks(), /5 \(I\)/);
}, (space) => {
  const people = ['Iris', 'Marta', 'Simon', 'Tomas'];
  story(space, value('reader', 'knows', PART.one) + value('nora-vance', 'knows', PART.one)
    + people.map((name) => value(name.toLowerCase(), 'knows', PART.one)).join('')
    + waits('theo', PART.four) + waits('lena', 'branches/ep4-low-tide/ch-07-iris/part-1.md'));
  for (const name of people) person(space, name);
  write(space, `${WORK}/branches/ep4-low-tide/ch-07-iris/branch.md`, branch('chapter', 7, 7, ''));
  write(space, `${WORK}/branches/ep4-low-tide/ch-07-iris/part-1.md`, branch('part', 1, null, 'Nada todavía.'));
}));

test('case «Ya has publicado la parte», where what is published is a masculine noun · the mark agrees with it', () => inDiscoveries(async (browser) => {
  await until(() => said(browser), '¿Lena se entera aquí?');
  const marks = await inner(browser, 'vv-discovery-glances .when span');
  assert.match(marks, /publicado/);
  assert.doesNotMatch(marks, /publicada/);
}, (space) => {
  story(space, value('reader', 'knows', PART.one) + waits('lena', PART.one));
  const type = (id, label, plural) => ({ id, label, noun: label.toLowerCase(), plural, gender: 'masculine', numbering: { mode: 'work', numerals: 'arabic' }, groups: id !== 'part', publishable: id === 'part' });
  write(space, `${WORK}/.vivarium/types.json`, JSON.stringify({ types: [type('episode', 'Episodio', 'episodios'), type('chapter', 'Capítulo', 'capítulos'), type('part', 'Tema', 'temas')] }));
}));

test('case «Ya has publicado la parte» · it asks once: both answers leave it answered', () => inDiscoveries(async (browser, space) => {
  await until(() => said(browser), '¿Lena se entera aquí?');
  assert.match(await said(browser), /publicada/);
  assert.match(await said(browser), /¿Theo se entera aquí\?/);
  assert.doesNotMatch(await said(browser), /Está bien así/);
  await press(browser, 'vv-discovery-glances ki-button', 'Elegir otra parte');
  await until(() => panel(browser), '¿Dónde se entera?');
  await eventually(() => inner(browser, 'vv-discovery-glances .said'), (text) => text.split('se entera aquí').length === 2, { message: 'one is left' });
  await press(browser, 'vv-discovery-glances ki-button', 'Sí, aquí');
  await eventually(() => inner(browser, 'vv-discovery-glances'), (text) => !text.includes('se entera aquí'), { message: 'answered' });
  await openView(browser, 'Métricas');
  await openView(browser, 'Descubrimientos');
  await until(() => said(browser), 'Momentos');
  assert.doesNotMatch(await said(browser), /se entera aquí\?/);
  assert.match(file(space), /value: knows/);
}, (space) => story(space, waits('lena', PART.one) + waits('theo', PART.one))));

test('case «Hace mucho que no sale» · the row offers to go where it was last named', () => inDiscoveries(async (browser) => {
  await until(() => said(browser), 'no sale en el texto desde 1 (I)');
  await press(browser, 'vv-who-knows button.gone', 'Ir a 1 (I)');
  await until(() => inner(browser, 'vv-titlebar, header'), 'Parte (I)');
}, (space) => {
  story(space, value('nora-vance', 'knows', PART.one) + `      - { who: reader, value: not-yet, planned: { value: knows, in: ${at('branches/ep5-ebb/ch-08-iris/part-1.md')} } }\n`);
  for (const [episode, chapter, words] of [[1, 1, 'La llave seguía allí.'], [2, 3, 'Nada todavía.']]) {
    const folder = `${WORK}/branches/ep${episode}-old`;
    write(space, `${folder}/branch.md`, branch('episode', episode, episode, ''));
    write(space, `${folder}/ch-old/branch.md`, branch('chapter', chapter, chapter, ''));
    write(space, `${folder}/ch-old/part-1.md`, branch('part', 1, null, words));
  }
  write(space, `${WORK}/branches/ep5-ebb/branch.md`, branch('episode', 5, 5, ''));
  write(space, `${WORK}/branches/ep5-ebb/ch-08-iris/branch.md`, branch('chapter', 8, 8, ''));
  write(space, `${WORK}/branches/ep5-ebb/ch-08-iris/part-1.md`, branch('part', 1, null, 'Nada todavía.'));
}));

test('case «Alguien sin nada por descubrir» and «Ya está todo descubierto»', () => inDiscoveries(async (browser) => {
  await until(() => said(browser), 'No queda nada por descubrir.');
  assert.match(await said(browser), /Ya pasó · \d/);
  await press(browser, 'vv-who-knows .chips button', 'Lena');
  await until(() => said(browser), 'Lena no descubre nada en la obra. Lo que ya sabe está en Recorrido.');
}, (space) => story(space, value('reader', 'knows', PART.one) + value('nora-vance', 'knows', PART.one) + value('lena', 'knows'))));

test('case «Una obra larga» · from twelve columns it scrolls sideways, the names stay and it opens where she is', () => inDiscoveries(async (browser) => {
  await byPath(browser);
  await until(() => said(browser), 'Sin decidir');
  const measure = () => browser.execute(() => {
    const host = document.querySelector('vv-discovery-path');
    const name = () => host.querySelector('.line .head').getBoundingClientRect().left;
    const [before, left] = [name(), host.scrollLeft];
    host.scrollLeft = left + 200;
    const moved = [host.scrollLeft - left, name() - before];
    host.scrollLeft = left;
    return { wide: host.scrollWidth > host.clientWidth, moved };
  });
  const found = await eventually(measure, (shown) => shown.wide, { message: 'wider than the window' });
  assert.ok(found.moved[0] > 0 && Math.abs(found.moved[1]) < 2, JSON.stringify(found));
}, (space) => {
  story(space);
  for (let episode = 5; episode < 17; episode += 1) {
    const folder = `${WORK}/branches/ep${episode}-x`;
    write(space, `${folder}/branch.md`, branch('episode', episode, episode, ''));
    write(space, `${folder}/ch-${episode + 10}-x/branch.md`, branch('chapter', episode + 10, episode + 10, ''));
    write(space, `${folder}/ch-${episode + 10}-x/part-1.md`, branch('part', 1, null, 'Nada todavía.'));
  }
}));

test('case «No se ha guardado» · it says so, offers to try again and the moment goes back', () => inDiscoveries(async (browser, space) => {
  const before = file(space);
  const folder = path.join(space, path.dirname(KEY));
  await until(() => group(browser, 'undecided'), 'La llave');
  // The disk refuses the write, as a folder she cannot write in would.
  chmodSync(folder, 0o555);
  await openWaiting(browser, 'undecided', 'La llave');
  await press(browser, 'vv-who-knows aside button.option', '6 (I)');
  await until(() => toast(browser), 'No se ha podido guardar');
  assert.equal(file(space), before);
  await until(() => group(browser, 'undecided'), 'Lena se entera.');
  chmodSync(folder, 0o755);
  await press(browser, 'vv-notices ki-button', 'Volver a intentarlo');
  await until(() => group(browser, 'coming'), 'Lena se entera.');
}));

test('case «Con el teclado» · ↵ opens the panel, ⌘Z takes back, and in Recorrido ← → go from circle to circle', () => inDiscoveries(async (browser, space) => {
  const before = file(space);
  await until(() => group(browser, 'undecided'), 'La llave');
  await browser.execute(() => document.querySelector('vv-who-knows [data-group="undecided"] button.row').focus());
  await browser.keys(['Enter']);
  await until(() => panel(browser), '¿Dónde se entera?');
  await press(browser, 'vv-who-knows aside button.option', '6 (I)');
  await until(() => toast(browser), 'Lena se entera en 6 (I)');
  await browser.execute(() => document.querySelector('vv-who-knows [data-discovery]').focus());
  await browser.execute(() => document.activeElement.dispatchEvent(new KeyboardEvent('keydown', { key: 'z', metaKey: true, bubbles: true, cancelable: true })));
  await eventually(() => file(space), (text) => text === before, { message: 'taken back' });
  await byPath(browser);
  await until(() => said(browser), 'Sin decidir');
  const focused = () => browser.execute(() => document.activeElement?.getAttribute('aria-label') ?? '');
  await browser.execute(() => document.querySelector('vv-who-knows .line button.mark').focus());
  const first = await focused();
  await browser.keys(['ArrowRight']);
  await eventually(focused, (label) => label !== first && label.startsWith('La llave'), { message: 'the next circle' });
}));

test('case «Preparar, con más gente» · one line for each thing that changes what each one of three would say', () => inDiscoveries(async (browser) => {
  await openPart(browser, 'Parte (II)');
  await press(browser, 'vv-prepare-bar .prepare-bar');
  const card = () => inner(browser, 'vv-prepare-scene');
  await until(card, 'Iris calla');
  const shown = await card();
  assert.match(shown, /Iris, Nora y Theo/);
  assert.match(shown, /Theo sospecha La llave/);
  assert.match(shown, /Nora cree La llave está perdida/);
}, scene(3)));

test('case «Alguien habla de más» · the comment of Revisar offers to see it in Descubrimientos or leave it', async () => inDiscoveries(async (browser, space) => {
  await openPart(browser, 'Parte (II)');
  await press(browser, 'aside[aria-label="Panel"] [role="tab"]', 'Comentarios');
  const card = () => inner(browser, 'vv-comment-card');
  await until(card, 'Ver en Descubrimientos');
  assert.match(await card(), /Está bien así/);
  await press(browser, 'vv-comment-card ki-button', 'Ver en Descubrimientos');
  await until(() => said(browser), 'Momentos');
  await openPart(browser, 'Parte (II)');
  await press(browser, 'vv-comment-card ki-button', 'Está bien así');
  await eventually(card, (text) => !text.includes('Ver en Descubrimientos'), { message: 'set aside' });
}, (space) => {
  story(space);
  const source = bytes(space, `${WORK}/${PART.two}`).toString().replace(/^---[\s\S]*?\n---\n/, '');
  const comment = reviewComment(source, 'Iris caminaba delante', { label: 'continuidad', root: 'roots/secrets/key.md', proposal: null, rationale: 'Iris habla de la llave y todavía no lo sabe.' });
  write(space, `${WORK}/.vivarium/leaves/${PART.two}.json`, JSON.stringify({ version: 1, comments: [comment] }));
}));

test('case «Lo que propone la IA al cerrar» · its card is accepted on screen and only then the root changes', () => withClose({
  review: 'close-discovery',
  prepare: (space) => story(space),
}, async ({ browser, space }) => {
  const before = file(space);
  await publish(browser);
  await waitForText(browser, 'Descubrimientos');
  await waitForText(browser, 'aceptadas');
  const card = () => inner(browser, 'vv-cycle-close .vv-prop');
  await until(card, 'Theo lo sospecha desde 5 (II)');
  assert.equal(file(space), before);
  await accept(browser, 'La llave · Descubrimientos');
  await eventually(() => file(space), (text) => text !== before, { message: 'written on acceptance' });
}));


/** The buttons of the discovery's own card: the close proposes other things too. */
const OWN = 'vv-cycle-close .vv-prop:has(.found-quote) ki-button';
const proposing = (run) => withClose({ review: 'close-discovery', prepare: (space) => story(space) }, async ({ browser, space }) => {
  const before = file(space);
  await publish(browser);
  await waitForText(browser, 'Descubrimientos');
  await waitForText(browser, 'aceptadas');
  const card = () => inner(browser, 'vv-cycle-close .vv-prop:has(.found-quote)');
  await until(card, 'Theo lo sospecha desde 5 (II)');
  await run({ browser, space, before, card });
});

test('E172 · what the close proposes can be changed in its card, and accepting writes what the author left', () => proposing(async ({ browser, space, before, card }) => {
  await press(browser, OWN, 'Editar');
  await press(browser, 'vv-close-found .vv-chip', 'Lena');
  await press(browser, 'vv-close-found .vv-seg ki-segment', 'Lo sabe');
  await press(browser, 'vv-close-found ki-button', '5 (II)');
  await press(browser, 'vv-discovery-parts button', '6 (II)');
  await until(card, 'Lena lo sabe desde 6 (II)');
  assert.equal(file(space), before, 'nothing is written until she accepts');
  await press(browser, OWN, 'Aceptar');
  const written = await eventually(() => file(space), (text) => text !== before, { message: 'written on acceptance' });
  assert.match(written, /lena\.md, value: not-yet, planned: \{ value: knows, in: [^ ]*ch-06-nora\/part-2\.md/);
  assert.ok(!written.includes('Iris caminaba delante'), 'the sentence of another part is not written');
  await until(card, 'Lena lo sabe desde 6 (II)');
}));

test('E172 · what the close proposes and she rejects changes nothing', () => proposing(async ({ browser, space, before, card }) => {
  await press(browser, OWN, 'Rechazar');
  await eventually(() => browser.execute(() => Boolean(document.querySelector('vv-cycle-close .vv-prop:has(.found-quote) ki-textarea'))), Boolean, { message: 'the reason' });
  await press(browser, OWN, 'Rechazar');
  await until(card, 'Rechazada');
  assert.equal(file(space), before);
}));

test('case «En la Escaleta» · a part shows what is found out in it, and moved on the Tablero it takes its moment along', () => inDiscoveries(async (browser, space) => {
  await openView(browser, 'Escaleta');
  await eventually(() => inOutline(browser, 'recorrido'), (view) => view !== null && view.stations.length > 0, { timeout: 15_000, message: 'the outline' });
  await inOutline(browser, 'press', 'Mover partes en el Tablero');
  const board = () => inOutline(browser, 'board');
  await eventually(board, (view) => view?.columns.length > 1, { message: 'the Tablero' });
  await until(() => inner(browser, 'vv-outline-board .dt-card'), 'Theo se entera · La llave');
  await inOutline(browser, 'drag', PART.four, PART.two, 'after');
  const moved = () => browser.execute(() => [...document.querySelectorAll('vv-outline-board .dt-card[data-unit^="branches/ep3"]')]
    .map((card) => card.innerText.replace(/\s+/g, ' ')).find((text) => text.includes('Theo se entera · La llave')) ?? '');
  await eventually(moved, Boolean, { message: 'the moment moved with the part' });
  await openView(browser, 'Descubrimientos');
  await until(() => group(browser, 'coming'), 'Theo se entera.');
}, (space) => {
  story(space);
  write(space, `${WORK}/outline.md`, '---\ntype: Document\ntitle: Escaleta\n---\n\nLo que viene.\n');
}));

/** A guide of the Libre species as the app itself creates it, with blocks and themes. */
async function libre(t) {
  const space = makeSpace();
  t.after(() => removeSpace(space));
  const app = await launchApp(space);
  t.after(() => app.close());
  const level = (id, singular, plural) => ({ id, singular, plural, gender: 'masculine', numbered: true });
  const draft = {
    id: 'huerto',
    details: { name: 'Huerto', kitId: 'free', form: 'together', levels: [level('n1', 'Bloque', 'Bloques'), level('n2', 'Tema', 'Temas')] },
    zeed: { premise: 'Un huerto', centralProblem: '', intention: '' },
    turns: [], authored: [], roots: [],
  };
  await app.browser.executeAsync((draft, done) => {
    window.__TAURI_INTERNALS__.invoke('create_tree', { draft }).then(() => done(''), (error) => done(String(error)));
  }, draft);
  const tree = 'huerto';
  assert.match(readFileSync(path.join(space, tree, 'species.md'), 'utf8'), /x-vivarium-species: free/);
  const themes = [['Antes', 'El mantillo tapa la tierra.'], ['El compost', 'El compost son restos que se vuelven tierra.'], ['Regar', 'Una capa de compost guarda el agua. El abono verde ayuda.']];
  // A theme is a file of its own; only what holds other branches is a folder.
  write(space, `${tree}/branches/b1/branch.md`, branch('n1', 1, 1, ''));
  themes.forEach(([, words], index) => {
    const text = index === 0 ? `${words} Por encima, un dedo de compost.` : words;
    write(space, `${tree}/branches/b1/t${index + 1}.md`, branch('n2', index + 1, index + 1, text));
  });
  const learnt = (title, values) => root('Root', title, values);
  write(space, `${tree}/roots/concepts/compost.md`, learnt('Compost', `      - { who: reader, value: knows, since: ../../branches/b1/t2.md }\n`));
  write(space, `${tree}/roots/concepts/abono.md`, learnt('Abono verde', '      - { who: reader, value: not-yet }\n'));
  await openWork(app.browser, 'Huerto');
  await openView(app.browser, 'Descubrimientos');
  return app.browser;
}

test('case LibreSabe and LibreSabeRecorrido · a tree of the Libre species tells where each thing is named, explained and used', async (t) => {
  const browser = await libre(t);
  await until(() => said(browser), 'Se nombra antes de explicarse.');
  assert.match(await said(browser), /Qué aprende quien lee/);
  assert.match(await said(browser), /Falta explicarlo\. Se nombra en /);
  assert.match(await said(browser), /Ya explicado · 1|Lo que viene/);
  await byPath(browser);
  await until(() => said(browser), 'Quien lee se lo encuentra sin saber qué es.');
  const shown = await said(browser);
  assert.match(shown, /Se nombra en .* y se explica en /);
  assert.match(shown, /Falta explicarlo Sale en el texto y ningún tema lo cuenta\./);
  const dots = await inner(browser, 'vv-who-knows .line button.mark');
  for (const word of ['se nombra', 'se explica', 'se usa', 'Elegir']) assert.ok(dots.includes(word), dots);
  const crowded = await browser.execute(() => [...document.querySelectorAll('vv-who-knows .line')].some((line) => {
    const places = [...line.querySelectorAll('button.mark')].map((mark) => mark.style.left);
    return new Set(places).size !== places.length;
  }));
  assert.equal(crowded, false, 'what happens in one column is said under one dot');
});
