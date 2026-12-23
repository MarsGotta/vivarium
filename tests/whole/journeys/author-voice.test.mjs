// gdd:voice-1, voice-2, voice-3, voice-4, voice-5, voice-6, voice-7, voice-8, voice-9
import assert from 'node:assert/strict';
import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { waitForText } from '../support/claude-review.mjs';
import { accept, action, closeWords, FINISH, later, pending, publish, ROOT_FILE, waitForExit, withClose } from '../support/cycle-close.mjs';
import { decisionLines, openPart2 } from '../support/publish.mjs';
import { CLOSE_PART_2 } from '../support/resume.mjs';
import { git, removeSpace, snapshot, snapshotDiff, text } from '../support/space.mjs';
import { openSection } from '../support/settings.mjs';
import { closeWork, eventually, page, waitForLibrary } from '../support/ui.mjs';
import {
  CURRENT, DECLARED, DISTANCE, GAP, IDEAL, INDEX, LOG, LOG_LINES, logOf, makeVoiceSpace, launchVoice, openVoice,
  PARAGRAPH, PASSAGES, PLACE, press, TODAY, TRAITS, VOICE_FILES, writeInField, writeVoice,
} from '../support/voice.mjs';

const outsideVivarium = (diff) => diff.split('\n').filter((line) => line && !line.includes('.vivarium'));
const voiceFiles = (space) => Object.fromEntries(Object.keys(VOICE_FILES).map((name) => [name, text(space, name)]));
const settings = (space) => JSON.parse(readFileSync(path.join(space, '.vivarium/space.json'), 'utf8'));
const decisions = (space) => decisionLines(space).map(JSON.parse);
const TRAIT = 'Cortas la explicación después del gesto.';
const QUOTE = 'con las manos hundidas en el chaquetón, y Nora contaba';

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
  await waitForText(browser, 'Añadido a tu voz ideal');
  const ideal = text(space, IDEAL);
  assert.ok(ideal.includes(`> ${PARAGRAPH}\n`), ideal);
  assert.ok(ideal.includes(`*Tidewater · ${PLACE} · ${TODAY}*`), ideal);
  assert.deepEqual(logOf(text(space, LOG)), [[TODAY, 'passage', PARAGRAPH]]);
  assert.ok(existsSync(path.join(space, INDEX)));
  assert.deepEqual(outsideVivarium(snapshotDiff(before, snapshot(space))), [
    'added voice/', 'added voice/ideal/', 'added voice/ideal/narrative.md', 'added voice/index.md', 'added voice/log.md',
  ]);
  const once = [text(space, IDEAL), text(space, LOG)];
  await page(browser, 'selectBetween', 'Me quedo', 0, 'Me quedo', 2);
  await markFirstParagraph(browser);
  await waitForText(browser, 'Añadido a tu voz ideal');
  assert.deepEqual([text(space, IDEAL), text(space, LOG)], once);
}));

test('voice-2 · the voice screen shows what the voice files hold', () => withVoiceApp({}, async ({ browser, space }) => {
  const before = snapshot(space);
  await openVoice(browser);
  const words = await page(browser, 'shownWords', null);
  for (const expected of [
    'Tu voz', 'Sale de lo que escribes y de lo que aceptas como tuyo. Es común a todos tus árboles; cada árbol añade su tono.',
    'Voz actual', 'Voz ideal', 'Lo que declaras y lo que marcas como «esto es»', 'La distancia',
    'Dónde la actual aún no llega a la ideal', 'Registro', 'Ficción por entregas', ...TRAITS, DECLARED, ...PASSAGES,
    GAP.title, `«${GAP.before}`, GAP.cut, '»', PLACE, '2 dic', '21 nov', '14 nov', ...LOG_LINES.map(([, line]) => line),
  ]) assert.ok(words.some((word) => word.includes(expected)), `the screen shows "${expected}"`);
  assert.equal(words.filter((word) => word === `Esto es · ${PLACE}`).length, 2);
  assert.ok(!words.some((word) => /propuesta del último cierre/.test(word)));
  // R37 of the design review (decided on 13 December): «Pulir mi voz» is set in Ajustes › Voz only, never on this screen.
  assert.ok(!words.some((word) => word.includes('Pulir mi voz')), 'the voice screen holds no «Pulir mi voz»');
  assert.equal(await browser.execute(() => document.querySelector('vv-voice ki-switch')), null);
  assert.deepEqual(snapshotDiff(before, snapshot(space)), '');
}));

test('voice-3 · editing by hand is written through the store with its line in the log', () => withVoiceApp({}, async ({ browser, space }) => {
  await openVoice(browser);
  await press(browser, 'Editar', 0);
  await writeInField(browser, 'Diálogo con raya.\nObjetos que vuelven.');
  await press(browser, 'Guardar');
  await eventually(() => text(space, CURRENT), (source) => source.includes('- Diálogo con raya.\n'), { message: 'the traits saved' });
  assert.equal(text(space, CURRENT), VOICE_FILES[CURRENT].split('\n- ')[0] + '\n- Diálogo con raya.\n- Objetos que vuelven.\n');
  const logged = [
    [TODAY, 'current', 'Diálogo con raya.'], [TODAY, 'current', 'Objetos que vuelven.'],
    ...TRAITS.map((trait) => [TODAY, 'removed', trait]),
  ];
  // The lines go into the log one by one, after the traits are in their file.
  const lines = await eventually(() => logOf(text(space, LOG)).slice(LOG_LINES.length), (found) => found.length >= logged.length, { message: 'the lines of the edit in the log' });
  assert.deepEqual(lines, logged);
  await waitForText(browser, 'Diálogo con raya.');
  await press(browser, 'Editar', 1);
  await writeInField(browser, 'Que el final no se explique.');
  await press(browser, 'Guardar');
  await eventually(() => text(space, IDEAL), (source) => source.includes('Que el final no se explique.'), { message: 'the declared text saved' });
  assert.equal(text(space, IDEAL), VOICE_FILES[IDEAL].replace(DECLARED, 'Que el final no se explique.'));
  await waitForText(browser, 'Que el final no se explique.');
  // R37 of the design review: polishing is turned off where it lives, Ajustes › Voz.
  await browser.execute(() => document.querySelector('vv-voice').dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true })));
  await openSection(browser, 'Voz', 'Pulir mi voz');
  // The switch says what it does under its label, so it is pressed as the control it is.
  await browser.execute(() => {
    const control = [...document.querySelectorAll('ki-switch')].find((item) => item.textContent.includes('Pulir mi voz'));
    (control.shadowRoot?.querySelector('[role="switch"], input, button') ?? control).click();
  });
  await eventually(() => settings(space).voicePolish, (polish) => polish === false, { message: 'the switch saved' });
  assert.equal(await browser.execute(() => [...document.querySelectorAll('ki-switch')].find((item) => item.textContent.includes('Pulir mi voz'))?.checked), false);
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
  assert.deepEqual(saw.current, TRAITS);
  assert.equal(saw.ideal.declared, DECLARED);
  assert.deepEqual(saw.ideal.passages.map(({ text }) => text), PASSAGES);
  assert.ok(saw.ideal.passages.every(({ work, place }) => work && place), 'each marked passage comes with its work and place');
  assert.ok(saw.distance.every(({ title, quote }) => title && quote), 'each gap comes with its example');
  assert.deepEqual(['invented-refused', 'repeat-same-card', 'trait-kept', 'gap-kept'].map((name) => claude.read(name)), ['true', 'true', 'true', 'true']);
  assert.deepEqual(voiceFiles(space), before);

  await action(browser, 'Aceptar', TRAIT);
  await waitForText(browser, '1 de 4 aceptadas');
  assert.equal(text(space, CURRENT), `${before[CURRENT]}- ${TRAIT}\n`);
  assert.equal(text(space, LOG), `${before[LOG]}- ${TODAY} · current · ${TRAIT}\n`);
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
  assert.equal(text(space, LOG), `${before[LOG]}- ${TODAY} · current · ${TRAIT}\n`);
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
  await waitForText(browser, 'Añadido a tu voz ideal');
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
    assert.deepEqual(outsideVivarium(snapshotDiff(before, snapshot(space))), []);
    assert.ok(!existsSync(path.join(space, LOG)) && !existsSync(path.join(space, IDEAL)));
  } finally {
    await app?.close();
    removeSpace(space);
  }
});

test('voice-8 · an empty voice opens its fields and saves what the author writes through the store', () => withVoiceApp({ voice: false }, async ({ browser, space }) => {
  const before = snapshot(space);
  await openVoice(browser);
  assert.deepEqual(snapshotDiff(before, snapshot(space)), '');
  await press(browser, 'Editar', 0);
  await eventually(() => browser.execute(() => document.querySelector('vv-voice textarea')?.value), (value) => value === '', { message: 'the empty traits field' });
  await writeInField(browser, 'Diálogo con raya.');
  await press(browser, 'Guardar');
  await eventually(() => existsSync(path.join(space, CURRENT)) && text(space, CURRENT), (source) => source.includes('- Diálogo con raya.\n'), { message: 'the trait saved' });
  // The log is written after the voice.
  await eventually(() => existsSync(path.join(space, LOG)) && logOf(text(space, LOG)),
    (log) => log && log.some(([, kind, line]) => kind === 'current' && line === 'Diálogo con raya.'), { message: 'the trait in the log' });
  await waitForText(browser, 'Diálogo con raya.');
  await press(browser, 'Editar', 1);
  await eventually(() => browser.execute(() => document.querySelector('vv-voice textarea')?.value), (value) => value === '', { message: 'the empty declared field' });
  await writeInField(browser, 'Que el final no se explique.');
  await press(browser, 'Guardar');
  await eventually(() => existsSync(path.join(space, IDEAL)) && text(space, IDEAL), (source) => source.includes('Que el final no se explique.'), { message: 'the declared text saved' });
  await waitForText(browser, 'Que el final no se explique.');
}));

test('voice-9 · an empty voice says how each column fills, and the ideal action opens its editor', () => withVoiceApp({ voice: false }, async ({ browser }) => {
  await openVoice(browser);
  const words = await page(browser, 'shownWords', null);
  for (const expected of [
    'Sale de lo que escribes', 'crece con lo que escribes y con lo que aceptas como tuyo al cerrar un ciclo', '«Editar»',
    'los pasajes que marques con «Esto es» en el editor', 'Escribir mi voz ideal', 'Aparecerá cuando existan la voz actual y la ideal',
  ]) assert.ok(words.some((word) => word.includes(expected)), `the screen shows "${expected}"`);
  assert.equal(await browser.execute(() => document.querySelector('vv-voice .crumb-home').textContent.trim().length > 0), true);
  await press(browser, 'Escribir mi voz ideal');
  await eventually(() => browser.execute(() => document.querySelector('vv-voice vv-voice-ideal textarea')?.value), (value) => value === '', { message: 'the editor of the ideal voice' });
}));
