// gdd:voice-1, voice-2, voice-3, voice-4, voice-5, voice-6, voice-7, voice-8, voice-9
import assert from 'node:assert/strict';
import { chmodSync, existsSync, mkdirSync, readFileSync, renameSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { setTimeout as sleep } from 'node:timers/promises';
import { waitForText } from '../support/claude-review.mjs';
import { accept, action, closeWords, FINISH, later, pending, publish, ROOT_FILE, waitForExit, withClose } from '../support/cycle-close.mjs';
import { answer, askToClose, KEEP_WRITING, stillOpen, waitForQuestion } from '../support/forms.mjs';
import { decisionLines, openPart2 } from '../support/publish.mjs';
import { CLOSE_PART_2 } from '../support/resume.mjs';
import { git, removeSpace, snapshot, snapshotDiff, text } from '../support/space.mjs';
import { openSection } from '../support/settings.mjs';
import { closeWork, eventually, page, waitForLibrary } from '../support/ui.mjs';
import {
  CURRENT, DECLARED, DISTANCE, GAP, IDEAL, INDEX, LOG, LOG_LINES, logOf, makeVoiceSpace, launchVoice, openVoice,
  escapeVoice, fieldWords, nameTrait, PARAGRAPH, PASSAGES, PLACE, pressIn, TODAY, TRAITS, VOICE_FILES, writeInField, writeVoice,
} from '../support/voice.mjs';

const outsideVivarium = (diff) => diff.split('\n').filter((line) => line && !line.includes('.vivarium'));
const voiceFiles = (space) => Object.fromEntries(Object.keys(VOICE_FILES).map((name) => [name, text(space, name)]));
const settings = (space) => JSON.parse(readFileSync(path.join(space, '.vivarium/space.json'), 'utf8'));
const decisions = (space) => decisionLines(space).map(JSON.parse);
const TRAIT = 'Cortas la explicación después del gesto.';
const QUOTE = 'con las manos hundidas en el chaquetón, y Nora contaba';
const DECLARE = 'Lo que declaras para tu voz ideal';
const IN_NO_FILE = 'Lo que has escrito en Tu voz se perderá si cierras Vivarium ahora.';

async function withVoiceApp(options, run) {
  const space = makeVoiceSpace(options);
  let app;
  try {
    app = await launchVoice(space, options);
    await run({ app, browser: app.browser, space });
  } finally {
    await app?.close();
    removeSpace(space);
  }
}

async function markFirstParagraph(browser) {
  const shown = await page(browser, 'selectBetween', PARAGRAPH.slice(0, 40), 0, PARAGRAPH.slice(-40), 40);
  assert.equal(shown, PARAGRAPH);
  await eventually(() => page(browser, 'find', 'Esto es', 'editor'), (hits) => hits.length > 0, { message: 'Esto es on the selection' });
  await page(browser, 'click', 'Esto es', 'editor');
}

test('voice-1 · marking a paragraph adds it to the ideal voice with its work and its date', () => withVoiceApp({ voice: false }, async ({ browser, space }) => {
  await openPart2(browser);
  const before = snapshot(space);
  await markFirstParagraph(browser);
  await waitForText(browser, 'Guardado en tu voz ideal'); // board VozEstados: the popover replaces the toast
  const ideal = text(space, IDEAL);
  assert.ok(ideal.includes(`> ${PARAGRAPH}\n`), ideal);
  assert.ok(ideal.includes(`*Tidewater · [${PLACE}](../../`), 'P14: a passage keeps its link to the part');
  assert.ok(ideal.includes(` · ${TODAY}*`), ideal);
  assert.deepEqual(logOf(text(space, LOG)), [[TODAY, 'passage', PARAGRAPH]]);
  assert.ok(existsSync(path.join(space, INDEX)));
  assert.deepEqual(outsideVivarium(snapshotDiff(before, snapshot(space))), [
    'added voice/', 'added voice/ideal/', 'added voice/ideal/narrative.md', 'added voice/index.md', 'added voice/log.md',
  ]);
  const once = [text(space, IDEAL), text(space, LOG)];
  await page(browser, 'selectBetween', 'Me quedo', 0, 'Me quedo', 2);
  await markFirstParagraph(browser);
  await waitForText(browser, 'Guardado en tu voz ideal');
  assert.deepEqual([text(space, IDEAL), text(space, LOG)], once);
}));

test('voice-2 · P14 · the voice screen shows what the voice files hold, and looking changes no byte', () => withVoiceApp({}, async ({ browser, space }) => {
  const before = snapshot(space);
  await openVoice(browser);
  const words = await page(browser, 'shownWords', null);
  for (const expected of [
    'Tu voz', 'Sale de lo que escribes y de lo que aceptas como tuyo. Es común a todos tus árboles; cada árbol añade su tono.',
    'Voz actual', 'Cómo escribes ahora · 4 rasgos', 'Voz ideal', 'Lo que declaras y lo que marcas como «esto es»', 'La distancia',
    'Dónde la actual aún no llega a la ideal', 'Registro', 'Ficción por entregas', ...TRAITS, DECLARED, PASSAGES.at(-1),
    'Ver los 2 pasajes', GAP.title, GAP.before, GAP.cut, PLACE, '2 dic', '21 nov', '14 nov', ...LOG_LINES.map(([, line]) => line),
  ]) assert.ok(words.some((word) => word.includes(expected)), `the screen shows "${expected}"`);
  assert.ok(!words.some((word) => /propuesta del último cierre/.test(word)));
  // R37 of the design review (decided on 13 December): «Pulir mi voz» is set in Ajustes › Voz only, never on this screen.
  assert.equal(await browser.execute(() => document.querySelector('vv-voice ki-switch')), null);
  assert.deepEqual(snapshotDiff(before, snapshot(space)), '');
}));

const OPEN = TRAITS[3];

test('E77 · «Quiero cambiarlo» keeps the trait, puts it in La distancia and notes it with its date, with no button to save', () => withVoiceApp({}, async ({ browser, space }) => {
  await openVoice(browser);
  await pressIn(browser, 'Editar la voz actual');
  await pressIn(browser, OPEN, 'vv-voice nav');
  await pressIn(browser, 'Quiero cambiarlo', 'vv-voice footer');
  const marked = VOICE_FILES[CURRENT].replace(`- ${OPEN}\n`, `- ${OPEN}\n\n  *Quiero cambiarlo.*\n`);
  await eventually(() => text(space, CURRENT), (source) => source === marked, { message: 'only the lines of that trait changed' });
  await eventually(() => logOf(text(space, LOG)).slice(LOG_LINES.length), (found) => found.length === 1, { message: 'the line in the log' });
  assert.deepEqual(logOf(text(space, LOG)).at(-1), [TODAY, 'changed', OPEN]);
  await escapeVoice(browser);
  const distance = await eventually(() => browser.execute(() => document.querySelector('vv-voice-column-distance')?.innerText ?? ''),
    (shown) => shown.includes(OPEN), { message: 'the trait in La distancia' });
  assert.ok(distance.includes('quiero cambiarlo') && distance.includes(`Cambiaste «${OPEN}»`), distance);
  assert.ok((await page(browser, 'shownWords', null)).some((word) => word.includes('9 dic')));
}));

test('P14 · a trait is written like a document, saves by itself, is removed only after asking, and ⌘Z brings it back', () => withVoiceApp({}, async ({ browser, space }) => {
  await openVoice(browser);
  await pressIn(browser, 'Añadir un rasgo');
  await writeInField(browser, 'Cómo es', 'Los objetos cargan lo que no se dice.');
  await browser.execute(() => {
    const name = document.querySelector('vv-voice-trait .name');
    name.value = 'Cosas que reaparecen';
    name.dispatchEvent(new Event('change', { bubbles: true }));
  });
  const added = `${VOICE_FILES[CURRENT]}\n- **Cosas que reaparecen**\n\n  Los objetos cargan lo que no se dice.\n`;
  await eventually(() => text(space, CURRENT), (source) => source === added, { message: 'the new trait' });
  await writeInField(browser, 'Cuándo no', 'En una despedida.');
  await eventually(() => text(space, CURRENT), (source) => source.includes('  **Cuándo no:** En una despedida.\n'), { message: 'saved after a pause' });
  const written = text(space, CURRENT);
  await pressIn(browser, 'Más: duplicar, ver cambios, eliminar');
  await pressIn(browser, 'Eliminar');
  await waitForText(browser, '¿Eliminar «Cosas que reaparecen»?');
  assert.equal(text(space, CURRENT), written, 'nothing leaves before the answer');
  await pressIn(browser, 'Eliminar', 'vv-voice ki-dialog');
  await eventually(() => text(space, CURRENT), (source) => !source.includes('Cosas que reaparecen'), { message: 'removed' });
  await eventually(() => browser.execute(() => Boolean(document.querySelector('vv-voice-overview'))), Boolean, { message: 'the overview' });
  await browser.execute(() => document.querySelector('vv-voice').dispatchEvent(new KeyboardEvent('keydown', { key: 'z', metaKey: true, bubbles: true })));
  await eventually(() => text(space, CURRENT), (source) => source === written, { message: '⌘Z puts it back' });
}));

/** Opens the first trait of the voice and presses the button of «Así suena» that says `words`. */
async function fromTheFirstTrait(browser, words) {
  await openVoice(browser);
  await pressIn(browser, 'Editar la voz actual');
  await pressIn(browser, words);
}

test('P14 · a passage she pastes into a saved trait is kept with it', () => withVoiceApp({}, async ({ browser, space }) => {
  await fromTheFirstTrait(browser, 'Pegar texto');
  await eventually(() => browser.execute((words) => {
    const field = document.querySelector('vv-voice-passage-add textarea[aria-label="Texto del pasaje"]');
    if (field) field.value = words;
    return Boolean(field);
  }, 'La barca golpeaba el muelle, y nadie la miraba.'), Boolean, { message: 'the field for the text' });
  await pressIn(browser, 'Añadir', 'vv-voice-passage-add');
  await eventually(() => text(space, CURRENT), (source) => source.includes('La barca golpeaba el muelle, y nadie la miraba.'), { message: 'the pasted passage' });
}));

test('P14 · a pasted passage that cannot be saved stays where she pasted it, and is added as soon as it can be', () => withVoiceApp({}, async ({ browser, space }) => {
  const folder = path.dirname(path.join(space, CURRENT));
  const pasted = 'La campana sonó una sola vez.';
  const field = () => browser.execute(() => document.querySelector('vv-voice-passage-add textarea')?.value ?? null);
  await fromTheFirstTrait(browser, 'Pegar texto');
  await eventually(() => browser.execute((words) => {
    const box = document.querySelector('vv-voice-passage-add textarea');
    if (box) box.value = words;
    return Boolean(box);
  }, pasted), Boolean, { message: 'the field for the text' });
  chmodSync(folder, 0o555);
  try {
    await pressIn(browser, 'Añadir', 'vv-voice-passage-add');
    await waitForText(browser, 'No se pudo leer o guardar tu voz.');
    assert.equal(await field(), pasted);
    assert.equal(text(space, CURRENT), VOICE_FILES[CURRENT]);
  } finally {
    chmodSync(folder, 0o755);
  }
  await pressIn(browser, 'Añadir', 'vv-voice-passage-add');
  await eventually(() => text(space, CURRENT), (source) => source.includes(pasted), { message: 'the pasted passage' });
  await eventually(field, (value) => value === null, { message: 'the card closes once it is in the file' });
}));

test('P14 · the sentence the arrows are on stays in sight in «Añadir un pasaje», so ↵ takes the one she reads', () => withVoiceApp({}, async ({ browser }) => {
  await fromTheFirstTrait(browser, 'Añadir un pasaje');
  await eventually(() => browser.execute(() => {
    const field = document.querySelector('vv-voice-passage-add input');
    if (!field) return false;
    field.value = 'a';
    field.dispatchEvent(new Event('input', { bubbles: true }));
    return true;
  }), Boolean, { message: 'the search field' });
  const found = await eventually(() => browser.execute(() => document.querySelectorAll('vv-voice-passage-add [role="option"]').length), (count) => count > 8, { message: 'sentences enough to pass the list' });
  await browser.execute((times) => {
    const field = document.querySelector('vv-voice-passage-add input');
    for (let at = 0; at < times; at += 1) field.dispatchEvent(new KeyboardEvent('keydown', { key: 'ArrowDown', bubbles: true }));
  }, found - 1);
  await eventually(() => browser.execute(() => {
    const list = document.querySelector('vv-voice-passage-add [role="listbox"]').getBoundingClientRect();
    const lit = document.querySelector('vv-voice-passage-add [role="option"][aria-selected="true"]').getBoundingClientRect();
    return { last: document.querySelector('vv-voice-passage-add [role="option"]:last-child').getAttribute('aria-selected'), inSight: lit.top >= list.top - 1 && lit.bottom <= list.bottom + 1 };
  }), ({ last, inSight }) => last === 'true' && inSight, { message: 'the last sentence, lit and in sight' });
}));

test('P14 · what the author declares is saved by itself, and not over what the file has come to say', () => withVoiceApp({}, async ({ app, browser, space }) => {
  await openVoice(browser);
  await pressIn(browser, 'Editar la voz ideal');
  await writeInField(browser, DECLARE, 'Que el final no se explique.');
  await eventually(() => text(space, IDEAL), (source) => source === VOICE_FILES[IDEAL].replace(DECLARED, 'Que el final no se explique.'), { message: 'saved' });
  const outside = text(space, IDEAL).replace('Que el final no se explique.', 'Que los silencios digan.');
  // Saved whole, as an editor saves: a file read half written is another case.
  writeFileSync(path.join(space, `${IDEAL}.tmp`), outside);
  renameSync(path.join(space, `${IDEAL}.tmp`), path.join(space, IDEAL));
  await writeInField(browser, DECLARE, 'Que el final calle.');
  await waitForText(browser, 'Ahora dice: «Que los silencios digan.»');
  assert.equal(text(space, IDEAL), outside);
  assert.equal(await fieldWords(browser, DECLARE), 'Que el final calle.', 'her words stay');
  // They are in no file: closing the app asks before losing them, and shows where they are.
  await escapeVoice(browser);
  await askToClose(browser);
  const question = await waitForQuestion(browser);
  assert.equal(question.body, IN_NO_FILE);
  // Also when she was told while still typing: what she typed before being told is not put over the file by leaving.
  assert.equal(text(space, IDEAL), outside);
  await answer(browser, KEEP_WRITING);
  await eventually(() => fieldWords(browser, DECLARE).catch(() => null), (words) => words === 'Que el final calle.', { message: 'back at her words' });
  assert.ok(stillOpen(app), 'the app stays open');
  await writeInField(browser, DECLARE, 'Que el final calle y escuche.');
  await eventually(() => text(space, IDEAL), (source) => source.includes('Que el final calle y escuche.'), { message: 'writing again puts hers over it' });
}));

test('P14 · what she writes in her voice and cannot be saved is asked about on closing, and is saved as soon as it can be', () => withVoiceApp({}, async ({ app, browser, space }) => {
  const folder = path.dirname(path.join(space, IDEAL));
  await openVoice(browser);
  await pressIn(browser, 'Editar la voz ideal');
  chmodSync(folder, 0o555);
  try {
    await writeInField(browser, DECLARE, 'Que el final calle.');
    await waitForText(browser, 'No se pudo leer o guardar tu voz.');
    await askToClose(browser);
    assert.equal((await waitForQuestion(browser)).body, IN_NO_FILE);
    await answer(browser, KEEP_WRITING);
    assert.ok(stillOpen(app), 'the app stays open');
    assert.equal(text(space, IDEAL), VOICE_FILES[IDEAL]);
    await escapeVoice(browser);
  } finally {
    chmodSync(folder, 0o755);
  }
  await pressIn(browser, 'Editar la voz ideal');
  await eventually(() => fieldWords(browser, DECLARE), (words) => words === 'Que el final calle.', { message: 'her words are there' });
  await eventually(() => text(space, IDEAL), (source) => source === VOICE_FILES[IDEAL].replace(DECLARED, 'Que el final calle.'), { message: 'and are saved with nothing more from her' });
}));

test('P14 · what she writes in a trait with no name yet is there when she comes back, closing asks about it, and its name saves it', () => withVoiceApp({ voice: false }, async ({ app, browser, space }) => {
  await openVoice(browser);
  await pressIn(browser, 'Escribir el primer rasgo');
  await writeInField(browser, 'Cómo es', 'Dejo el gesto solo.');
  await askToClose(browser);
  assert.equal((await waitForQuestion(browser)).body, IN_NO_FILE);
  await answer(browser, KEEP_WRITING);
  assert.ok(stillOpen(app), 'the app stays open');
  await escapeVoice(browser);
  await pressIn(browser, 'Escribir el primer rasgo');
  await eventually(() => fieldWords(browser, 'Cómo es'), (words) => words === 'Dejo el gesto solo.', { message: 'her words are there' });
  await nameTrait(browser, 'Sin explicar');
  await eventually(() => existsSync(path.join(space, CURRENT)) && text(space, CURRENT),
    (source) => source && source.includes('- **Sin explicar**') && source.includes('Dejo el gesto solo.'), { message: 'the trait saved with its words' });
}));

test('voice-3 · polishing is turned off where it lives, Ajustes › Voz, and Tu voz says so', () => withVoiceApp({}, async ({ browser, space }) => {
  await openVoice(browser);
  await escapeVoice(browser);
  await openSection(browser, 'Voz', 'Pulir mi voz');
  // The words stand beside the switch, which is named by them for who cannot see them.
  await browser.execute(() => {
    const control = document.querySelector('ki-switch[aria-label="Pulir mi voz"]');
    (control.shadowRoot?.querySelector('[role="switch"], input, button') ?? control).click();
  });
  await eventually(() => settings(space).voicePolish, (polish) => polish === false, { message: 'the switch saved' });
}));

test('P14 · Ajustes › Voz takes her to Tu voz, in the main window', () => withVoiceApp({}, async ({ browser }) => {
  await openSection(browser, 'Voz', 'Pulir mi voz');
  await eventually(() => browser.execute(() => {
    const button = [...document.querySelectorAll('vv-voice-settings ki-button')].find((item) => item.textContent.trim() === 'Abrir Tu voz');
    button?.click();
    return Boolean(button);
  }), Boolean, { message: 'the button that opens Tu voz' });
  await browser.switchToWindow('main');
  await waitForText(browser, 'Voz actual');
}));

test('voice-4 · the close proposes a trait and a gap, quoting the part, and the author decides', () => withClose({
  review: 'close-voice', prepare: (space) => writeVoice(space),
}, async ({ browser, space, claude }) => {
  const before = voiceFiles(space);
  await publish(browser);
  await waitForText(browser, '0 de 4 aceptadas');
  await waitForText(browser, 'Claude · listo');
  for (const words of ['Voz', TRAIT, `Cita: «${QUOTE}»`, GAP.title]) await waitForText(browser, words);
  assert.deepEqual(pending(space).filter(({ voice }) => voice).map(({ replacement, quote, voice }) => [replacement, quote, voice.toward, voice.cut]), [
    [TRAIT, QUOTE, 'current', null], [GAP.title, QUOTE, 'ideal', ', y Nora contaba'],
  ]);
  const card = (name) => browser.execute((target) => {
    const found = [...document.querySelectorAll('vv-cycle-close .vv-prop')].find((item) => item.textContent.includes(target));
    return [...found.querySelectorAll('ki-button')].map((button) => button.textContent.trim());
  }, name);
  assert.deepEqual(await card(TRAIT), ['Aceptar', 'Rechazar']);
  assert.deepEqual(await card(GAP.title), ['Aceptar', 'Rechazar']);
  const saw = JSON.parse(claude.read('voice'));
  assert.equal(saw.polish, true);
  assert.deepEqual(saw.current.map(({ name }) => name), TRAITS); // P14: the agent reads whole traits, in their order
  assert.equal(saw.ideal.declared, DECLARED);
  assert.deepEqual(saw.ideal.passages.map(({ text }) => text), PASSAGES);
  assert.ok(saw.ideal.passages.every(({ work, place }) => work && place), 'each marked passage comes with its work and place');
  assert.ok(saw.distance.every(({ title, quote }) => title && quote), 'each gap comes with its example');
  assert.deepEqual(['invented-refused', 'repeat-same-card', 'trait-kept', 'gap-kept'].map((name) => claude.read(name)), ['true', 'true', 'true', 'true']);
  assert.deepEqual(voiceFiles(space), before);

  await action(browser, 'Aceptar', TRAIT);
  await waitForText(browser, '1 de 4 aceptadas');
  assert.equal(text(space, CURRENT), `${before[CURRENT]}- ${TRAIT}\n`);
  assert.equal(text(space, LOG), `${before[LOG]}- ${TODAY} · accepted · Claude\n`);
  const [accepted] = decisions(space);
  assert.deepEqual(['kind', 'target', 'proposedBy', 'provider', 'decidedBy', 'quote', 'proposal'].map((key) => accepted[key]),
    ['acceptClose', CURRENT, 'ai', 'claude', 'author', QUOTE, TRAIT]);

  await action(browser, 'Rechazar', GAP.title);
  // voice-4: the close's reason field is a ki-textarea; its native field is in its shadow root.
  await (await browser.$('vv-cycle-close ki-textarea').shadow$('textarea')).setValue('Es mi estilo');
  await action(browser, 'Rechazar', GAP.title);
  await waitForText(browser, 'Rechazada');
  assert.equal(text(space, DISTANCE), before[DISTANCE]);
  assert.equal(text(space, IDEAL), before[IDEAL]);
  assert.equal(text(space, LOG), `${before[LOG]}- ${TODAY} · accepted · Claude\n`);
  const rejected = decisions(space).at(-1);
  assert.deepEqual(['kind', 'target', 'decidedBy', 'reason'].map((key) => rejected[key]), ['rejectClose', DISTANCE, 'author', 'Es mi estilo']);

  await accept(browser, 'Iris · Personaje');
  await waitForText(browser, '2 de 4 aceptadas');
  await accept(browser, 'Nora no suelta las cartas');
  await waitForText(browser, '3 de 4 aceptadas');
  await page(browser, 'click', FINISH);
  await waitForExit(browser);
  assert.equal(git(space, 'log', '-1', '--format=%s').trim(), CLOSE_PART_2);
  assert.ok(!git(space, 'show', '--name-only', '--format=', 'HEAD').split('\n').some((name) => name.startsWith('voice/')));
  assert.ok(existsSync(path.join(space, ROOT_FILE)));
}));

test('voice-5 · looking at the voice, a close left for later and polishing off change nothing', () => withClose({
  review: 'close-voice', prepare: (space) => writeVoice(space, { polish: false }),
}, async ({ browser, space, claude }) => {
  const before = snapshot(space);
  const files = voiceFiles(space);
  await closeWork(browser);
  await openVoice(browser);
  assert.equal(settings(space).voicePolish, false, 'polishing stays off; its switch lives in Ajustes › Voz (R37)');
  await browser.execute(() => document.querySelector('vv-voice').dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true })));
  await eventually(() => page(browser, 'find', 'Tidewater', 'library'), (hits) => hits.length > 0, { message: 'the library again' });
  assert.deepEqual(outsideVivarium(snapshotDiff(before, snapshot(space))), []);
  await openPart2(browser);
  await publish(browser);
  await waitForText(browser, '0 de 3 aceptadas');
  await waitForText(browser, 'Claude · listo');
  await waitForText(browser, TRAIT);
  assert.equal(JSON.parse(claude.read('voice')).polish, false);
  assert.equal(claude.read('trait-kept'), 'true');
  assert.equal(claude.read('gap-kept'), 'false');
  const words = await page(browser, 'shownWords', null);
  assert.ok(!words.some((word) => word.includes(GAP.title)));
  assert.deepEqual(pending(space).filter(({ voice }) => voice).map(({ replacement }) => replacement), [TRAIT]);
  assert.deepEqual(voiceFiles(space), files);
  await later(browser);
  await waitForExit(browser);
  assert.deepEqual(voiceFiles(space), files);
  assert.deepEqual(pending(space).map(({ status }) => status), ['pending', 'pending', 'pending']);
}));

test('voice-6 · a marked passage reaches a version with the other voice files that changed', () => withVoiceApp({ env: { VIVARIUM_DEBUG_VERSION_PAUSE_MS: '600' } }, async ({ browser, space }) => {
  const head = git(space, 'rev-parse', 'HEAD').trim();
  await openPart2(browser);
  await markFirstParagraph(browser);
  await waitForText(browser, 'Guardado en tu voz ideal');
  await eventually(() => git(space, 'rev-parse', 'HEAD').trim(), (next) => next !== head, { timeout: 20_000, message: 'a version of the voice' });
  const files = git(space, 'diff', '--name-only', head, 'HEAD').trim().split('\n').sort();
  assert.deepEqual(files, [IDEAL, LOG]);
  // The version is there a moment before git's index says so.
  await eventually(() => git(space, 'status', '--porcelain', '--', 'voice').trim(), (left) => left === '', { message: 'nothing of the voice left out of the version' });
}));

test('voice-7 · a work called voice stays in the library and the voice is not kept there', async () => {
  const space = makeVoiceSpace({ voice: false });
  mkdirSync(path.join(space, 'voice'));
  writeFileSync(path.join(space, 'voice/index.md'), '---\nokf_version: "0.3"\ntitle: Mi voz de cuentos\n---\n');
  git(space, 'add', '-A');
  git(space, 'commit', '-q', '-m', 'A work called voice');
  let app;
  try {
    app = await launchVoice(space, {});
    const { browser } = app;
    await waitForLibrary(browser, 'Mi voz de cuentos');
    await page(browser, 'click', 'Tu voz', 'library');
    await waitForText(browser, 'Tu voz no se puede guardar ahora: ya hay un árbol en la carpeta «voice». Si le cambias el nombre, Vivarium podrá guardarla.');
    await browser.execute(() => document.querySelector('vv-voice').dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true })));
    await waitForLibrary(browser, 'Mi voz de cuentos');
    await openPart2(browser);
    const before = snapshot(space);
    await markFirstParagraph(browser);
    await waitForText(browser, 'No se pudo añadir a tu voz ideal.');
    assert.equal(await browser.execute(() => document.querySelectorAll('vv-notices ki-toast ki-icon').length), 0, 'what could not be done carries no icon');
    assert.deepEqual(outsideVivarium(snapshotDiff(before, snapshot(space))), []);
    assert.ok(!existsSync(path.join(space, LOG)) && !existsSync(path.join(space, IDEAL)));
  } finally {
    await app?.close();
    removeSpace(space);
  }
});

test('voice-8 · P14 · an empty voice takes its first trait and its ideal by writing, through the store', () => withVoiceApp({ voice: false }, async ({ browser, space }) => {
  const before = snapshot(space);
  await openVoice(browser);
  assert.deepEqual(snapshotDiff(before, snapshot(space)), '');
  await pressIn(browser, 'Escribir el primer rasgo');
  await nameTrait(browser, 'Diálogo con raya');
  await eventually(() => existsSync(path.join(space, CURRENT)) && text(space, CURRENT), (source) => source.includes('- Diálogo con raya\n'), { message: 'the trait saved' });
  await eventually(() => existsSync(path.join(space, LOG)) && logOf(text(space, LOG)),
    (log) => log && log.some(([, kind, line]) => kind === 'added' && line === 'Diálogo con raya'), { message: 'the trait in the log' });
  await pressIn(browser, 'Voz ideal', 'vv-voice nav');
  await writeInField(browser, DECLARE, 'Que el final no se explique.');
  await eventually(() => existsSync(path.join(space, IDEAL)) && text(space, IDEAL), (source) => source.includes('Que el final no se explique.'), { message: 'the declared text saved' });
}));

test('voice-9 · P14 · an empty voice says how to start each column (board VozEstados)', () => withVoiceApp({ voice: false }, async ({ browser }) => {
  await openVoice(browser);
  const words = await page(browser, 'shownWords', null);
  for (const expected of [
    'Tu voz aún está en blanco', 'Escribir el primer rasgo', 'Traer un documento', 'Aún no has dicho cómo te gustaría escribir',
    'Escribir mi voz ideal', 'Todavía no hay nada que comparar',
  ]) assert.ok(words.some((word) => word.includes(expected)), `the screen shows "${expected}"`);
  assert.equal(await browser.execute(() => document.querySelector('vv-voice .crumb-home').textContent.trim().length > 0), true);
  await pressIn(browser, 'Escribir mi voz ideal');
  await eventually(() => fieldWords(browser, DECLARE), (value) => value === '', { message: 'the editor of the ideal voice' });
}));

test('voice-9 · «Atrás», as the boards draw it, goes from a voice to «Tu voz» and from there to the library', () => withVoiceApp({}, async ({ browser }) => {
  await openVoice(browser);
  await pressIn(browser, 'Editar la voz actual');
  await pressIn(browser, 'Atrás', 'vv-voice .bar');
  await eventually(() => browser.execute(() => Boolean(document.querySelector('vv-voice-overview'))), Boolean, { message: 'the overview of Tu voz' });
  await pressIn(browser, 'Atrás', 'vv-voice .bar');
  await eventually(() => browser.execute(() => !document.querySelector('vv-voice') && Boolean(document.querySelector('vv-library'))), Boolean, { message: 'the library again' });
}));

const openTrait = (browser, nth) => eventually(() => browser.execute((at) => {
  const found = document.querySelectorAll('vv-voice .vz-li.trait')[at];
  found?.click();
  return Boolean(found);
}, nth), Boolean, { message: `the trait ${nth} of the list` });

test('P14 · words of a trait that could not be saved stay with it when its place in the list changes', () => withVoiceApp({}, async ({ browser, space }) => {
  const folder = path.dirname(path.join(space, CURRENT));
  await openVoice(browser);
  await pressIn(browser, 'Editar la voz actual');
  await openTrait(browser, 1);
  chmodSync(folder, 0o555);
  try {
    await writeInField(browser, 'Cómo es', 'Sin acotar nada.');
    await waitForText(browser, 'No se pudo leer o guardar tu voz.');
    // Leaving the trait tries once more, and fails too.
    await openTrait(browser, 0);
    await sleep(1000);
  } finally {
    chmodSync(folder, 0o755);
  }
  await eventually(() => browser.execute(() => {
    document.getElementById('voice-trait-more').click();
    const item = document.querySelector('vv-voice-trait ki-menu-item[value="remove"]');
    item?.shadowRoot?.querySelector('[part~=item]')?.click();
    return Boolean(document.querySelector('vv-voice-trait-dialogs ki-dialog'));
  }), Boolean, { message: 'the question before removing' });
  await pressIn(browser, 'Eliminar', 'vv-voice-trait-dialogs');
  await eventually(() => text(space, CURRENT), (source) => !source.includes(TRAITS[0]), { message: 'the first trait gone' });
  await pressIn(browser, 'Editar la voz actual');
  await openTrait(browser, 1);
  await sleep(2000);
  assert.equal(await fieldWords(browser, 'Cómo es'), '', 'the trait that took its place shows its own words');
  await openTrait(browser, 0);
  await eventually(() => text(space, CURRENT),
    (source) => source.indexOf('Sin acotar nada.') > source.indexOf(TRAITS[1]) && source.indexOf('Sin acotar nada.') < source.indexOf(TRAITS[2]),
    { message: 'her words saved in the trait she wrote them in' });
}));
