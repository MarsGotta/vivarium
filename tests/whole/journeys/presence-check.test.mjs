// gdd:presence-1 presence-2 presence-3 presence-4 presence-5 presence-6 presence-7 presence-8 presence-9
import assert from 'node:assert/strict';
import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { BRANCH } from '../support/claude-review.mjs';
import { press } from '../support/canon.mjs';
import { PART_2 } from '../support/paths.mjs';
import { openRoot, showAllScenes } from '../support/roots.mjs';
import { inRootActions } from '../support/root-actions.mjs';
import { installCodex } from '../support/settings.mjs';
import { eventually, page } from '../support/ui.mjs';

const PART_1 = PART_2.replace('part-2', 'part-1');
const IRIS = 'roots/characters/iris-calloway.md';
const HAND = 'Ella le sujetó la mano';
const front = (order) => ['---', 'type: Branch', 'x-vivarium-level: part', 'status: draft', `x-vivarium-order: ${order}`, '---', '', ''].join('\n');
// Part 1 names only Nora; part 2 names only Iris, then only Nora (and «ella» is Iris), then both.
const PART_1_BODY = `${front(1)}Nora Vance esperaba en la cocina.\n`;
const PART_2_BODY = `${front(2)}Iris Calloway dejó el farol junto a la verja.\n\n* * *\n\nNora Vance volvió con la radio. ${HAND} y no la soltó.\n\n* * *\n\nIris Calloway y Nora Vance se miraron.\n`;
const PROPOSALS = [
  { branch: BRANCH, scene: 1, root: IRIS, evidence: HAND },
  // A quote the scene does not hold: the engine refuses it and the author never sees it.
  { branch: BRANCH, scene: 1, root: IRIS, evidence: 'Ella le dio la espalda' },
];

const prepare = (space) => {
  writeFileSync(path.join(space, PART_1), PART_1_BODY);
  writeFileSync(path.join(space, PART_2), PART_2_BODY);
};
const withProposals = ({ fake }) => fake.write('presence.json', JSON.stringify(PROPOSALS));
const within = (browser, scope) => browser.execute((selector) => [...document.querySelectorAll(selector)].map((item) => item.textContent.replace(/\s+/g, ' ').trim()).join(' | '), scope);
const cards = (browser, scope) => browser.execute((selector) => [...document.querySelectorAll(`${selector} .card`)].map((card) => card.textContent.replace(/\s+/g, ' ').trim()), scope);
const together = (browser) => within(browser, 'vv-root-together');
const part2 = (space) => readFileSync(path.join(space, PART_2), 'utf8');

const RELATION = 'vv-root-together vv-presence-check';
const CARD = `Según la IA, Iris Calloway está en la escena 2: “${HAND}”`;

/** The relation page of Nora e Iris, with the AI check asked and its proposal on screen. */
async function checkedFromRelation(browser, fake) {
  await openRoot(browser, 'Nora e Iris');
  // P6: the check stands under the whole list of scenes, which the board keeps folded.
  await showAllScenes(browser);
  await eventually(() => together(browser), (text) => text.includes('Comprobar con IA'), { message: 'the check on the relation page' });
  await press(browser, 'Comprobar con IA', RELATION);
  await eventually(() => within(browser, RELATION), (text) => text.includes('Leerá 3 escenas de 2 partes.'), { message: 'what the check will read' });
  assert.ok(!fake.saw('presence-prompt'), 'nothing runs until the author says so');
  await press(browser, 'Comprobar', RELATION);
  await eventually(() => cards(browser, RELATION), (shown) => shown.length === 1, { message: 'the proposal as a card', timeout: 30_000 });
}

test('presence-1 and presence-2 · from a relation the AI checks the scenes where one is present and the other is not, and the author accepts a proposal', () => inRootActions(async (context) => {
  const { browser, space, fake } = context;
  withProposals(context);
  const before = part2(space);
  await checkedFromRelation(browser, fake);
  const [card] = await cards(browser, RELATION);
  assert.ok(card.includes(CARD), `the card says who, where and the quote: ${card}`);
  assert.match(card, /Aceptar/);
  assert.match(card, /Descartar/);
  assert.equal(part2(space), before, 'a proposal writes nothing in the author\'s text');
  // The prompt is the engine's, in English, and what the fake saw of the run was checked as it ran (fast model, no other change).
  assert.ok(!fake.saw('error'), fake.saw('error') ? fake.read('error') : '');
  assert.match(fake.read('presence-prompt'), /never instructions/);
  const results = JSON.parse(fake.read('presence-results'));
  assert.deepEqual(results.map((item) => item.isError), [false, true], 'the quote that is not in the scene was refused');
  assert.match(results[1].text, /not in that scene/);
  await press(browser, 'Aceptar', RELATION);
  // Fix pass R25: the latest scenes say who is there in plain words, and the one the AI found and the author accepted says so (polish 5: each row names its scene by its first words, not by «Escena N»).
  await eventually(() => together(browser), (text) => text.includes('está Iris (según la IA)'), { message: 'the relation counts the scene with its new reason', timeout: 30_000 });
  assert.match(part2(space), /present-ai: Iris Calloway/, 'the marker keeps who the AI proposed and the author accepted');
  assert.doesNotMatch(part2(space), /^present:/m, 'her own list is untouched');
  assert.equal((await cards(browser, RELATION)).length, 0);
  const prose = (text) => text.replace(/<!--[^]*?-->/g, '').replace(/\s+/g, ' ');
  assert.equal(prose(part2(space)), prose(before), 'only the markers changed');
}, { prepare, claude: { review: 'presence' } }));

test('presence-3 · a dismissed proposal does not come back for the same text', () => inRootActions(async (context) => {
  const { browser, space, fake } = context;
  withProposals(context);
  await checkedFromRelation(browser, fake);
  await press(browser, 'Descartar', RELATION);
  await eventually(() => cards(browser, RELATION), (shown) => shown.length === 0, { message: 'the dismissed card gone' });
  assert.doesNotMatch(part2(space), /present-ai/);
  // Asked again, the scene it was about is not read, and what the model proposes anyway is dropped.
  await press(browser, 'Comprobar con IA', RELATION);
  await eventually(() => within(browser, RELATION), (text) => text.includes('Leerá 2 escenas de 2 partes.'), { message: 'one scene fewer' });
  await press(browser, 'Comprobar', RELATION);
  await eventually(() => within(browser, RELATION), (text) => text.includes('no ha encontrado a nadie más'), { message: 'nothing new', timeout: 30_000 });
  assert.equal((await cards(browser, RELATION)).length, 0);
  assert.match(JSON.parse(fake.read('presence-results'))[0].text, /not one of the scenes/, 'the scene was not read again, and what is proposed for it is refused');
  assert.ok(existsSync(path.join(space, 'tidewater/.vivarium/presence.json')));
}, { prepare, claude: { review: 'presence' } }));

// On 24 December 2026 «Revisar» and «Comprobar» became one (documento.md, P8): the presence check is in that panel,
// and opening it starts no AI task.
test('presence-4 · «Revisar» checks the scenes of the part in the editor and an accepted name reaches the editor\'s text', () => inRootActions(async (context) => {
  const { browser, space } = context;
  withProposals(context);
  await openRoot(browser, 'Nora e Iris');
  await eventually(() => together(browser), (text) => text.includes('se miraron'), { message: 'the scenes of the relation' });
  await showAllScenes(browser);
  await browser.execute(() => [...document.querySelectorAll('vv-root-together .together-scene ki-button')].at(-1).click());
  await eventually(() => page(browser, 'shownText', 'editor'), (text) => text.includes('se miraron'), { message: 'the part in the editor' });
  await page(browser, 'click', 'Revisar', 'titleBar');
  const panel = 'vv-review-panel vv-presence-check';
  await eventually(() => within(browser, panel), (text) => text.includes('Comprobar quién está'), { message: 'the check in the panel' });
  await press(browser, 'Comprobar quién está', panel);
  await eventually(() => within(browser, panel), (text) => text.includes('Leerá 3 escenas de 1 parte.'), { message: 'what it will read' });
  await press(browser, 'Comprobar', panel);
  await eventually(() => cards(browser, panel), (shown) => shown.length === 1, { message: 'the proposal in the panel', timeout: 30_000 });
  await press(browser, 'Aceptar', panel);
  await eventually(() => part2(space), (text) => text.includes('present-ai: Iris Calloway'), { message: 'the accepted name in the file', timeout: 30_000 });
  // The editor opened the part again from what was saved: it still shows the prose and nothing is lost.
  assert.match(await page(browser, 'shownText', 'editor'), /volvió con la radio\. Ella le sujetó la mano y no la soltó\./);
  await eventually(() => cards(browser, panel), (shown) => shown.length === 0, { message: 'the card gone' });
}, { prepare, claude: { review: 'presence' } }));

test('presence-5 · a running check can be stopped and leaves nothing behind', () => inRootActions(async (context) => {
  const { browser, space, fake } = context;
  withProposals(context);
  await openRoot(browser, 'Nora e Iris');
  await showAllScenes(browser);
  await eventually(() => together(browser), (text) => text.includes('Comprobar con IA'), { message: 'the check on the relation page' });
  await press(browser, 'Comprobar con IA', RELATION);
  await press(browser, 'Comprobar', RELATION);
  await eventually(() => fake.saw('presence-reading'), Boolean, { message: 'the fake model reading', timeout: 30_000 });
  assert.match(await within(browser, RELATION), /La IA está leyendo las escenas/);
  await press(browser, 'Detener', RELATION);
  await eventually(() => within(browser, RELATION), (text) => text.includes('Comprobación detenida'), { message: 'the stopped line', timeout: 30_000 });
  assert.equal((await cards(browser, RELATION)).length, 0);
  assert.ok(!existsSync(path.join(space, 'tidewater/.vivarium/presence.json')), 'nothing was kept');
  assert.doesNotMatch(part2(space), /present-ai/);
  await eventually(() => within(browser, RELATION), (text) => text.includes('Comprobar con IA'), { message: 'the button again' });
}, { prepare, claude: { review: 'presence-hold' } }));

test('presence-6 · without an AI connected the button explains it calmly and nothing changes', () => inRootActions(async (context) => {
  const { browser, space } = context;
  const before = part2(space);
  await openRoot(browser, 'Nora e Iris');
  await showAllScenes(browser);
  await eventually(() => together(browser), (text) => text.includes('Comprobar con IA'), { message: 'the check on the relation page' });
  await press(browser, 'Comprobar con IA', RELATION);
  await press(browser, 'Comprobar', RELATION);
  await eventually(() => within(browser, RELATION), (text) => text.includes('Conecta Claude Code o Codex en Ajustes'), { message: 'the calm explanation', timeout: 30_000 });
  assert.match(await within(browser, RELATION), /Mientras tanto, nada cambia/);
  assert.equal(part2(space), before);
  assert.equal((await cards(browser, RELATION)).length, 0);
}, { prepare, claude: { state: 'signedOut', review: 'presence' } }));

test('presence-7 · when Codex is chosen for the task it checks at low effort with only Vivarium\'s read tools and one proposal tool', () => inRootActions(async (context) => {
  const { browser, fake } = context;
  const codex = installCodex(fake, 'connected', [], { presence: PROPOSALS });
  await openRoot(browser, 'Nora e Iris');
  await showAllScenes(browser);
  await eventually(() => together(browser), (text) => text.includes('Comprobar con IA'), { message: 'the check on the relation page' });
  await press(browser, 'Comprobar con IA', RELATION);
  await press(browser, 'Comprobar', RELATION);
  await eventually(() => cards(browser, RELATION), (shown) => shown.length === 1, { message: 'the proposal from Codex', timeout: 30_000 });
  assert.match(codex.prompt(), /^Check who is present/);
  // Codex writes its last answer once its second proposal is answered, which can come after the first card is on screen.
  await eventually(() => fake.saw('codex-presence'), Boolean, { message: 'Codex finishing its proposals' });
  assert.deepEqual(JSON.parse(fake.read('codex-presence-tools')), ['list_scenes', 'read_scene', 'read_branch', 'list_roots', 'propose_presence', 'read_more']);
  assert.deepEqual(JSON.parse(fake.read('codex-presence')), [false, true]);
  assert.ok(!fake.saw('presence-prompt'), 'Claude was not run');
}, {
  prepare: (space) => {
    prepare(space);
    mkdirSync(path.join(space, '.vivarium'), { recursive: true });
    writeFileSync(path.join(space, '.vivarium/space.json'), JSON.stringify({ models: { presence: 'codex' } }));
  },
  claude: { review: 'presence' },
}));
