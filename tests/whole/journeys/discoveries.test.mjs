// «Descubrimientos» (P22): in which part each person finds something out, worked out from «Quién lo sabe» of the roots.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { group, guide, inDiscoveries, KEY, panel, PART, press, root, said, story, toast, until, WORK, write } from '../support/discoveries.mjs';
import { openCard, openPart, pressIn, search, shows } from '../support/add-to-root.mjs';
import { eventually, openView } from '../support/ui.mjs';
import { slow } from '../support/waits.mjs';

const file = (space) => readFileSync(path.join(space, KEY), 'utf8');

test('E169 · a moment with no place is chosen in the panel, goes to «Lo que viene», is written in the root and undone', () => inDiscoveries(async (browser, space) => {
  const before = file(space);
  await until(() => group(browser, 'undecided'), 'Lena se entera.');
  assert.match(await group(browser, 'undecided'), /Quien lee lo espera desde 5 \(I\)\./);
  await press(browser, 'vv-who-knows [data-group="undecided"] button.row', 'La llave');
  await until(() => panel(browser), '¿Dónde se entera?');
  await press(browser, 'vv-who-knows aside button.option', '6 (I)');
  await until(() => toast(browser), 'Lena se entera en 6 (I)');
  await until(() => group(browser, 'coming'), 'Lena se entera.');
  const coming = await group(browser, 'coming');
  assert.ok(coming.indexOf('6 (I)') < coming.indexOf('6 (II)'), coming);
  assert.match(file(space), /in: \.\.\/\.\.\/branches\/ep4-low-tide\/ch-06-nora\/part-1\.md/);
  await press(browser, 'vv-notices ki-button', 'Deshacer');
  await eventually(() => file(space), (text) => text === before, { message: 'the root as it was' });
}));

test('E170 · «Recorrido» keeps what was chosen, puts it where who reads is ahead and tells its history', () => inDiscoveries(async (browser) => {
  await press(browser, 'vv-who-knows [data-group="undecided"] button.row', 'La llave');
  await press(browser, 'vv-who-knows .vv-seg ki-segment', 'Recorrido');
  await until(() => said(browser), 'Quien lee va por delante');
  await until(() => said(browser), 'Sin decidir');
  await until(() => panel(browser), 'Hasta ahora');
  const told = await panel(browser);
  assert.match(told, /Nora y quien lee lo saben/);
  assert.match(told, /Theo lo sospecha/);
  assert.match(told, /Lena se entera Elegir dónde/);
  const marks = await browser.execute(() => [...document.querySelectorAll('vv-who-knows .line button.mark')].map((mark) => mark.innerText.replace(/\s+/g, ' ').trim()));
  assert.ok(marks.some((mark) => mark.includes('Elegir')) && marks.some((mark) => mark.includes('6 (II)')), marks.join(' | '));
  await press(browser, 'vv-who-knows .vv-seg ki-segment', 'Momentos');
}));

test('E142 · «Quién lo sabe» on any root shows its moments, and a change from the view changes that root', () => inDiscoveries(async (browser, space) => {
  await until(() => group(browser, 'coming'), 'El bolso');
  assert.match(await group(browser, 'coming'), /Theo empieza a sospecharlo\./);
  await press(browser, 'vv-who-knows [data-group="coming"] button.row', 'El bolso');
  await press(browser, 'vv-who-knows aside button.option', 'Todavía no lo sé');
  await until(() => group(browser, 'undecided'), 'El bolso');
  assert.doesNotMatch(readFileSync(path.join(space, WORK, 'roots/objects/bag.md'), 'utf8'), /in: /);
}, (space) => {
  story(space);
  write(space, `${WORK}/roots/objects/bag.md`, root('Object', 'El bolso', `      - { who: ../characters/theo.md, value: not-yet, planned: { value: suspects, in: ../../${PART.four} } }\n`));
}));

test('E174 · knowing before suspecting is something to look at, without AI, and leaves when corrected', () => inDiscoveries(async (browser) => {
  await until(() => said(browser), 'Lena lo sabe antes de sospecharlo.');
  await press(browser, 'vv-who-knows ki-button', 'Elegir dónde');
  await until(() => panel(browser), '¿Dónde');
  await press(browser, 'vv-who-knows aside button.option', 'Todavía no lo sé');
  await eventually(() => said(browser), (text) => !text.includes('antes de sospecharlo'), { message: 'corrected' });
}, (space) => story(space, `      - { who: ../characters/lena.md, value: not-yet, planned: { value: knows, in: ../../${PART.three} } }
      - { who: ../characters/lena.md, value: not-yet, planned: { value: suspects, in: ../../${PART.four} } }
`)));

test('E173 · a deleted part sends its moment back to «Sin decidir dónde», which says where it was', () => inDiscoveries(async (browser, space) => {
  await until(() => group(browser, 'coming'), 'Theo se entera.');
  await browser.execute((work, id) => window.__TAURI_INTERNALS__.invoke('delete_branch', { workId: work, branchId: id }), WORK, PART.four);
  await eventually(() => file(space), (text) => text.includes('was: 6 (II)'), { message: 'where it was, written' });
  await press(browser, 'vv-who-knows .vv-seg ki-segment', 'Recorrido');
  await press(browser, 'vv-who-knows .vv-seg ki-segment', 'Momentos');
}));

test('E159 · in a guide, what is explained in a part shows there and what never is stays undecided', () => inDiscoveries(async (browser) => {
  await until(() => said(browser), 'Qué aprende quien lee');
  await until(() => group(browser, 'undecided'), 'Remate Falta explicarlo.');
  await until(() => said(browser), 'Se nombra antes de explicarse.');
  assert.equal(await browser.execute(() => document.querySelectorAll('vv-who-knows .chips').length), 0);
  assert.doesNotMatch(await said(browser), /Está bien así/);
  assert.match(await said(browser), /Ir a 5 \(I\)/);
  await press(browser, 'vv-discovery-glances button.told', 'Hilván');
  await until(() => panel(browser), 'Qué puedes hacer');
  const told = await panel(browser);
  assert.match(told, /5 \(I\) Se nombra Sin el hilván la tela baila\./);
  assert.match(told, /5 \(II\) Se explica/);
  assert.match(told, /Explicarlo en 5 \(I\) con una frase, cambiar la palabra o dejarlo como está\./);
  await press(browser, 'vv-who-knows aside ki-button', 'Está bien así');
  await eventually(() => said(browser), (text) => !text.includes('antes de explicarse'), { message: 'answered' });
}, guide));

const text = (browser, selector) => browser.execute((selector) => document.querySelector(selector)?.innerText.replace(/\s+/g, ' ').trim() ?? '', selector);

/** The part «5 (II)» open in the editor. */
async function inPart(browser) {
  await openPart(browser, 'Parte (II)');
}

test('E171 · «Preparar», open, says who keeps what quiet, what each one believes and what is found out here', () => inDiscoveries(async (browser) => {
  await inPart(browser);
  await press(browser, 'vv-prepare-bar .prepare-bar');
  const card = () => text(browser, 'vv-prepare-scene');
  await until(card, 'Nora calla');
  const shown = await card();
  assert.match(shown, /Iris cree La llave está perdida/);
  await press(browser, 'vv-prepare-scene button', 'Ver en Descubrimientos');
  await until(() => said(browser), 'Momentos');
}, (space) => {
  story(space, `      - { who: ../characters/nora-vance.md, value: knows, since: ../../${PART.one} }
      - { who: ../characters/iris-calloway.md, value: not-yet, believes: La llave está perdida, planned: { value: knows, in: ../../${PART.three} } }
`);
  for (const [file, name, alias] of [['iris-calloway', 'Iris Calloway', 'Iris'], ['nora-vance', 'Nora Vance', 'Nora']]) {
    write(space, `${WORK}/roots/characters/${file}.md`, root('Character', name).replace(`title: ${name}\n`, `title: ${name}\nx-vivarium-alias: [${alias}]\n`));
  }
}));

test('E172 · marking it on a sentence moves what was planned to this part and writes the sentence', () => inDiscoveries(async (browser, space) => {
  await inPart(browser);
  await openCard(browser, 0, 'Iris caminaba delante, con las manos hundidas');
  await search(browser, 'llave');
  await browser.keys(['Enter']);
  await shows(browser, 'Alguien se entera aquí');
  await browser.execute(() => {
    const select = document.querySelector('vv-root-card vv-keep-options ki-select');
    select.value = [...select.querySelectorAll('ki-option')].find((option) => option.textContent.trim() === 'Theo').getAttribute('value');
    select.dispatchEvent(new Event('change', { bubbles: true }));
  });
  await shows(browser, 'Lo tenías previsto en 6 (II). Pasa a 5 (II).');
  await pressIn(browser, 'Añadir');
  await eventually(() => file(space), (written) => /theo\.md, value: knows, since: [^}]*part-2\.md/.test(written) && !written.includes('planned'), { message: 'it happened here' });
  assert.match(file(space), /Iris caminaba delante, con las manos hundidas/);
}));

test('E172 · added before «Descubrimientos» has been read, it is still the moment that was planned, moved here', () => inDiscoveries(async (browser, space) => {
  await inPart(browser);
  await slow(browser, 'discoveries', 3000);
  await openCard(browser, 0, 'Iris caminaba delante, con las manos hundidas');
  await search(browser, 'llave');
  await browser.keys(['Enter']);
  await shows(browser, 'Alguien se entera aquí');
  await browser.execute(() => {
    const select = document.querySelector('vv-root-card vv-keep-options ki-select');
    select.value = [...select.querySelectorAll('ki-option')].find((option) => option.textContent.trim() === 'Theo').getAttribute('value');
    select.dispatchEvent(new Event('change', { bubbles: true }));
  });
  const before = file(space);
  await pressIn(browser, 'Añadir');
  await eventually(() => file(space), (written) => written !== before, { message: 'written' });
  assert.match(file(space), /theo\.md, value: knows, since: [^}]*part-2\.md/);
  assert.doesNotMatch(file(space).split('theo.md')[1].split('- {')[0], /planned/, 'nothing is left to come');
}));

test('E160 · what is named before it is explained is said in Métricas too, and «Está bien así» sets it aside everywhere', () => inDiscoveries(async (browser) => {
  await openView(browser, 'Métricas');
  const line = () => text(browser, 'vv-metrics-story');
  await until(line, 'Hilván sale en 5 (I) y no se explica hasta 5 (II).');
  await press(browser, 'vv-metrics-story ki-button', 'Está bien así');
  await eventually(line, (shown) => !shown.includes('Hilván sale en'), { message: 'set aside' });
  await openView(browser, 'Descubrimientos');
  await until(() => said(browser), 'Hilván');
  assert.doesNotMatch(await said(browser), /antes de explicarse/);
}, guide));

test('P19 · the outline shows in each part what is found out in it, and the arrows move through the moments', () => inDiscoveries(async (browser) => {
  const row = () => browser.execute(() => document.querySelector('vv-who-knows [data-discovery][aria-current="true"]')?.innerText.replace(/\s+/g, ' ').trim() ?? '');
  await press(browser, 'vv-who-knows [data-group="coming"] button.row');
  await until(row, 'Theo se entera.');
  const focused = () => browser.execute(() => document.activeElement?.innerText.replace(/\s+/g, ' ').trim() ?? '');
  await browser.keys(['ArrowDown']);
  await until(focused, 'Lena se entera.');
  await browser.keys(['Escape']);
  await eventually(row, (shown) => shown === '', { message: 'nothing chosen' });
  await openView(browser, 'Escaleta');
  await until(() => text(browser, 'main'), 'La llave');
}, (space) => {
  story(space);
  write(space, `${WORK}/outline.md`, '---\ntype: Document\ntitle: Escaleta\n---\n\nLo que viene.\n');
}));
