// gdd:dictate-1, dictate-2, dictate-3, dictate-4, dictate-5
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { existsSync, mkdtempSync, readFileSync, readdirSync, rmSync, statSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { test } from 'node:test';
import { insertAfterText } from '../support/bytes.mjs';
import {
  BUTTON, CARD, MISSING, PILL, PILL_OF_A_FIELD, STOP_BUTTON, TOTAL, WORDS, audioFiles, caretAtEnd, cardText, dictationApp, dictationTrace,
  makePartSpace, modelFolder, openConnections, openPart, pressShortcut, serveModel, sha256,
} from '../support/dictation.mjs';
import { watchListenNetwork } from '../support/listen-network.mjs';
import { PART_2, ROOT } from '../support/paths.mjs';
import { bytes, removeSpace, snapshot, snapshotDiff } from '../support/space.mjs';
import { eventually, page, waitForLibrary } from '../support/ui.mjs';

const LAST = 'En el bar del puerto alguien silbaba una canción con una tristeza que no era suya.';
const LAST_BLOCK = `Durante un rato solo se oyó el agua contra los pilotes. ${LAST}`;

async function launch(t, { ready = false, serve = {}, ...options } = {}) {
  const server = await serveModel(serve);
  const model = modelFolder(server.manifest(), { ready });
  const space = makePartSpace(options.space);
  const app = await dictationApp(space, model, options);
  t.after(async () => {
    await app.close();
    await server.close();
    model.remove();
    removeSpace(space);
  });
  return { ...app, server, model, space };
}

const statusBar = (browser) => page(browser, 'shownText', 'statusBar');
const words = (browser) => page(browser, 'shownWords', null);
const listed = (hits) => hits.length > 0;

test('dictate-1 · the card states the size before downloading, downloads when asked and resumes after a cut', async (t) => {
  const { browser, server, model, space } = await launch(t, { serve: { cutAfter: 1_200_000 } });
  const before = snapshot(space);
  await waitForLibrary(browser);
  await openConnections(browser);
  assert.match(await cardText(browser), /Dictado local · opcional Un modelo de 3 MB que funciona sin internet\. El audio no sale de tu Mac\. Descargar/);
  assert.deepEqual(server.requests, [], 'nothing is downloaded until the author asks');
  assert.deepEqual(readdirSync(model.folder), [], 'the model folder is empty');
  await page(browser, 'click', 'Descargar');
  // The connection drops 1.2 MB into the encoder: the card says where it stopped and offers to resume.
  await eventually(() => cardText(browser), (text) => /Se cortó en 1 de 3 MB/.test(text), { message: 'the interrupted card', timeout: 30_000 });
  assert.match(await cardText(browser), /La descarga se retoma donde se quedó\. Reanudar Cancelar/);
  const partial = path.join(model.folder, 'encoder.int8.onnx.part');
  assert.equal(statSync(partial).size, 1_200_000);
  await page(browser, 'click', 'Reanudar');
  await eventually(() => cardText(browser), (text) => /Descargado/.test(text), { message: 'the finished card', timeout: 30_000 });
  assert.deepEqual(server.requests.filter(({ name }) => name === 'encoder.int8.onnx').map(({ range }) => range), [null, 'bytes=1200000-'],
    'the second request continues from the bytes already received');
  assert.equal(existsSync(partial), false);
  // The model's CC BY 4.0 attribution is shown with the model: its name and link, the license and its link, and the modification.
  const attribution = await cardText(browser);
  for (const part of ['Parakeet TDT 0.6B v3 de NVIDIA (huggingface.co/nvidia/parakeet-tdt-0.6b-v3)', 'CC BY 4.0 (creativecommons.org/licenses/by/4.0)',
    'exportación int8 de sherpa-onnx (huggingface.co/csukuangfj/sherpa-onnx-nemo-parakeet-tdt-0.6b-v3-int8)', 'versión modificada del original']) {
    assert.ok(attribution.includes(part), `the card attributes the model: ${part}`);
  }
  const manifest = server.manifest();
  for (const file of manifest.files) assert.equal(sha256(readFileSync(path.join(model.folder, file.name))), file.sha256, `${file.name} is the file the manifest pins`);
  assert.equal(path.relative(space, model.folder).startsWith('..'), true, 'the model is outside the author space');
  assert.equal(snapshotDiff(before, snapshot(space)), '', 'no file of the author space changed');
  assert.equal(TOTAL, manifest.files.reduce((sum, { bytes }) => sum + bytes, 0));
});

test('dictate-1 · a download can be paused and the partial model deleted from the interrupted card', async (t) => {
  const { browser, model } = await launch(t, { serve: { slow: true } });
  await waitForLibrary(browser);
  await openConnections(browser);
  await page(browser, 'click', 'Descargar');
  await eventually(() => cardText(browser), (text) => /Descargando el modelo|de 3 MB/.test(text) && /Pausar/.test(text), { message: 'a download in progress' });
  // Paused before any of it has come, there is nothing to go on with, and the card offers the whole download again.
  const partial = path.join(model.folder, 'encoder.int8.onnx.part');
  await eventually(() => existsSync(partial) && statSync(partial).size, (size) => size > 0, { message: 'the first of its bytes' });
  await page(browser, 'click', 'Pausar');
  await eventually(() => cardText(browser), (text) => /Reanudar/.test(text), { message: 'the paused card' });
  await page(browser, 'click', 'Cancelar');
  await eventually(() => cardText(browser), (text) => /Descargar/.test(text) && !/Reanudar/.test(text), { message: 'the card offered again' });
  assert.deepEqual(existsSync(model.folder) ? readdirSync(model.folder) : [], [], 'no byte of the model is left');
});

test('dictate-2 · the button and the shortcut dictate into the editor at the caret, through the normal save', async (t) => {
  const { browser, space } = await launch(t, { ready: true });
  const original = bytes(space, PART_2);
  await waitForLibrary(browser);
  await openPart(browser);
  await caretAtEnd(browser);
  await page(browser, 'click', BUTTON, 'statusBar');
  await eventually(() => page(browser, 'find', PILL), listed);
  assert.equal((await page(browser, 'find', STOP_BUTTON, 'statusBar')).length, 1);
  // dictation-settings-6: the notice stands inside the text column, centred on it, not on the window.
  const placed = await browser.execute(() => {
    const pill = [...document.querySelectorAll('.vv-pop[role="status"]')].find((item) => item.textContent.includes('Dictando en'));
    const column = pill.closest('.centre').getBoundingClientRect();
    const box = pill.getBoundingClientRect();
    return { centre: Math.round(box.left + box.width / 2), column: Math.round(column.left + column.width / 2), inside: box.top >= column.top && box.bottom <= column.bottom };
  });
  assert.ok(Math.abs(placed.centre - placed.column) <= 1, `the notice is centred on the text column: ${JSON.stringify(placed)}`);
  assert.equal(placed.inside, true, 'the notice is inside the text column');
  await page(browser, 'click', STOP_BUTTON, 'statusBar');
  await eventually(() => page(browser, 'editor'), (editor) => editor.blocks.at(-1).text === `${LAST_BLOCK} ${WORDS}`, { message: 'the dictated words in the editor' });
  await eventually(() => page(browser, 'find', PILL), (hits) => hits.length === 0);
  const expected = insertAfterText(original, LAST, ` ${WORDS}`);
  await eventually(() => bytes(space, PART_2), (saved) => saved.equals(expected), { message: 'the normal autosave', timeout: 20_000 });
  // The shortcut: Option-Space starts, and the same keys stop.
  await caretAtEnd(browser);
  await pressShortcut(browser);
  await eventually(() => page(browser, 'find', PILL), listed);
  assert.equal(await browser.execute(() => document.querySelector('.vv-prose').textContent.includes(' ')), false, 'Option-Space typed nothing');
  await pressShortcut(browser);
  await eventually(() => page(browser, 'editor'), (editor) => editor.blocks.at(-1).text === `${LAST_BLOCK} ${WORDS} ${WORDS}`);
  assert.deepEqual(dictationTrace({ output: [] }), []);
});

test('dictate-2 · «Detener», in the notice over the text, stops it: nothing that is not seen lies over the foot of the text', async (t) => {
  const { browser } = await launch(t, { ready: true });
  await waitForLibrary(browser);
  await openPart(browser);
  await caretAtEnd(browser);
  await pressShortcut(browser);
  await eventually(() => page(browser, 'find', PILL), listed);
  await page(browser, 'click', 'Detener');
  await eventually(() => page(browser, 'editor'), (editor) => editor.blocks.at(-1).text === `${LAST_BLOCK} ${WORDS}`, { message: 'the dictated words in the editor' });
  assert.equal(await browser.execute(() => {
    const column = document.querySelector('.centre').getBoundingClientRect();
    return Boolean(document.elementFromPoint(column.left + 40, column.bottom - 24).closest('.centre'));
  }), true, 'a press at the foot of the column reaches it');
});

test('dictate-2 · dictation goes into any text field: a comment being drafted', async (t) => {
  const { browser, space } = await launch(t, { ready: true });
  const original = bytes(space, PART_2);
  await waitForLibrary(browser);
  await openPart(browser);
  await page(browser, 'selectBetween', LAST_BLOCK, 0, LAST_BLOCK, 8);
  await eventually(() => page(browser, 'find', 'Comentar', 'editor'), listed);
  await page(browser, 'click', 'Comentar', 'editor');
  const field = 'textarea[aria-label="Comentario tuyo"]';
  await browser.execute((selector) => document.querySelector(selector).focus(), field);
  await pressShortcut(browser);
  await eventually(() => page(browser, 'find', PILL_OF_A_FIELD), listed);
  await pressShortcut(browser);
  await eventually(() => browser.execute((selector) => document.querySelector(selector)?.value, field), (value) => value === WORDS);
  assert.deepEqual(bytes(space, PART_2), original, 'the part itself was not touched');
});

test('dictate-2 · a microphone that is unplugged ends the dictation: what it heard is written, and a notice says that there is no more', async (t) => {
  const { browser } = await launch(t, { ready: true, mode: 'unplugged' });
  await waitForLibrary(browser);
  await openPart(browser);
  await caretAtEnd(browser);
  await page(browser, 'click', BUTTON, 'statusBar');
  await eventually(() => page(browser, 'editor'), (editor) => editor.blocks.at(-1).text === `${LAST_BLOCK} ${WORDS}`, { message: 'the words heard until then' });
  await eventually(() => page(browser, 'find', PILL), (hits) => hits.length === 0, { message: 'nothing looks alive' });
  const notice = await browser.execute(() => document.querySelector('.notice[role="status"]')?.textContent.trim());
  assert.equal(notice, 'El micrófono ha dejado de oír antes de que lo detuvieras. Lo que ha oído ya está escrito: mira dónde acaba y dicta el resto.');
  await browser.keys('Escape');
  await eventually(() => browser.execute(() => document.querySelector('.notice[role="status"]')), (shown) => shown === null, { message: 'the notice goes away' });
});

test('dictate-2 · closing the app in the middle of a dictation writes its words before it ends', async (t) => {
  const { browser, space, quit } = await launch(t, { ready: true });
  const original = bytes(space, PART_2);
  await waitForLibrary(browser);
  await openPart(browser);
  await caretAtEnd(browser);
  await page(browser, 'click', BUTTON, 'statusBar');
  await eventually(() => page(browser, 'find', PILL), listed);
  await quit();
  assert.deepEqual(bytes(space, PART_2), insertAfterText(original, LAST, ` ${WORDS}`));
});

test('dictate-3 · dictating makes no request, starts no helper and writes no audio file', async (t) => {
  const network = watchListenNetwork(t);
  const home = mkdtempSync(path.join(tmpdir(), 'vivarium-tmp-'));
  t.after(() => rmSync(home, { recursive: true, force: true }));
  // Use a space without versioning so background git reads do not share the dictation's window.
  const app = await launch(t, { ready: true, sandbox: network.sandbox, env: { ...network.env, TMPDIR: home }, space: { gitRepo: false } });
  const { browser, space } = app;
  await waitForLibrary(browser);
  await openPart(browser);
  await network.start(browser);
  const before = snapshot(space, { skipGit: false });
  await caretAtEnd(browser);
  await page(browser, 'click', BUTTON, 'statusBar');
  await eventually(() => page(browser, 'find', PILL), listed);
  await page(browser, 'click', STOP_BUTTON, 'statusBar');
  await eventually(() => page(browser, 'editor'), (editor) => editor.blocks.at(-1).text.endsWith(WORDS));
  await eventually(() => bytes(space, PART_2), (saved) => saved.includes(Buffer.from(WORDS)), { timeout: 20_000 });
  await network.assertQuiet(browser, { outboundOnly: true, startupShell: path.join(app.home, 'login-shell') });
  assert.deepEqual(audioFiles([app.home, home, space, app.model.root]), [], 'no audio file anywhere the app can write');
  const changed = snapshotDiff(before, snapshot(space, { skipGit: false })).split('\n').filter(Boolean);
  assert.ok(changed.every((line) => !/\.(wav|caf|aiff|m4a|mp3|flac)$/i.test(line)), changed.join('\n'));
  assert.ok(changed.some((line) => line.includes('part-2.md')), 'the dictated words were saved in the part');
});

test('dictate-3 · the code that listens and recognizes holds no file and no network API', () => {
  for (const file of ['microphone.rs', 'recognizer.rs']) {
    const source = readFileSync(path.join(ROOT, 'src-tauri', 'src', 'dictation', file), 'utf8')
      .split('#[cfg(test)]')[0].split('\n').filter((line) => !/^\s*\/\//.test(line)).join('\n');
    assert.doesNotMatch(source, /std::fs|File::|fs::|OpenOptions|\bwrite_all\b|ureq|TcpStream|UdpSocket|hound|\.wav/, file);
  }
});

test('dictate-4 · the app declares why it listens and macOS is asked with that reason', () => {
  const reason = 'Vivarium usa el micrófono solo mientras dictas, para escribir lo que dices en el campo activo. El audio no se guarda ni sale de tu Mac.';
  const plist = path.join(ROOT, 'src-tauri', 'Info.plist');
  assert.equal(execFileSync('plutil', ['-extract', 'NSMicrophoneUsageDescription', 'raw', '-o', '-', plist], { encoding: 'utf8' }).trim(), reason);
  const entitlements = path.join(ROOT, 'src-tauri', 'Entitlements.plist');
  assert.equal(execFileSync('plutil', ['-extract', 'com\\.apple\\.security\\.device\\.audio-input', 'raw', '-o', '-', entitlements], { encoding: 'utf8' }).trim(), 'true');
  // Tauri's bundler merges src-tauri/Info.plist into the installed app, and the signed app needs the entitlement.
  const conf = JSON.parse(readFileSync(path.join(ROOT, 'src-tauri', 'tauri.conf.json'), 'utf8'));
  assert.equal(conf.bundle.macOS.entitlements, 'Entitlements.plist');
  execFileSync('plutil', ['-lint', plist, entitlements]);
});

test('dictate-4 · a microphone macOS does not give is explained and writes nothing', async (t) => {
  const { browser, space } = await launch(t, { ready: true, mode: 'denied' });
  const original = bytes(space, PART_2);
  await waitForLibrary(browser);
  await openPart(browser);
  await caretAtEnd(browser);
  await page(browser, 'click', BUTTON, 'statusBar');
  await eventually(() => words(browser), (shown) => shown.some((text) => text.startsWith('macOS no ha dado acceso al micrófono')), { message: 'the explanation' });
  assert.equal((await page(browser, 'find', PILL)).length, 0);
  assert.equal((await page(browser, 'editor')).blocks.at(-1).text, LAST_BLOCK);
  await new Promise((resolve) => setTimeout(resolve, 1500));
  assert.deepEqual(bytes(space, PART_2), original);
});

test('dictate-5 · without the model the button explains it and offers the card', async (t) => {
  const app = await launch(t, { ready: false });
  const { browser, space } = app;
  const original = bytes(space, PART_2);
  await waitForLibrary(browser);
  await openPart(browser);
  await caretAtEnd(browser);
  await page(browser, 'click', BUTTON, 'statusBar');
  await eventually(() => words(browser), (shown) => shown.includes(MISSING), { message: 'the notice' });
  assert.equal((await page(browser, 'find', PILL)).length, 0, 'nothing is being recorded');
  await pressShortcut(browser);
  await eventually(() => words(browser), (shown) => shown.includes(MISSING));
  await page(browser, 'click', 'Descargar');
  await eventually(() => cardText(browser), (text) => text.length > 0, { message: 'the dictation card' });
  assert.match(await cardText(browser), new RegExp(`${CARD} · opcional Un modelo de 3 MB`));
  assert.deepEqual(dictationTrace(app), [], 'the microphone was never opened');
  assert.deepEqual(app.server.requests, [], 'nothing was downloaded: the author has not chosen to');
  assert.deepEqual(bytes(space, PART_2), original);
});
