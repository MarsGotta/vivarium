// A small dictation model served from this machine, and an app that reads it. The real model is 670 MB; the
// checks use files of a few megabytes with the same shape (manifest, partial files, digests), and a
// recognizer that returns fixed words (VIVARIUM_DEBUG_DICTATION=fake, a debug build's setting).
import { createHash } from 'node:crypto';
import { closeSync, existsSync, mkdirSync, mkdtempSync, openSync, readSync, readdirSync, rmSync, statSync, writeFileSync } from 'node:fs';
import { createServer } from 'node:http';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { launchApp } from './app.mjs';
import { makeSpace } from './space.mjs';
import { eventually, openBranch, openWork, page } from './ui.mjs';
import { openConnectionsScreen } from './settings.mjs';

export const WORDS = 'Esto lo dicté sin teclado.';
export const BUTTON = 'Dictar';
export const STOP_BUTTON = 'Detener el dictado';
export const PILL = 'Dictando en la parte (II)';
/** The same notice when the words go to a field that is not the text of the part (E34). */
export const PILL_OF_A_FIELD = 'Dictando';
export const MISSING = 'Modelo de dictado sin descargar';
export const CARD = 'Dictado local';

const SIZES = { 'encoder.int8.onnx': 2_000_000, 'decoder.int8.onnx': 600_000, 'joiner.int8.onnx': 300_000, 'tokens.txt': 100_000 };
// The same bytes every run: the digests the manifest pins are those of these files.
const FILES = Object.fromEntries(Object.entries(SIZES).map(([name, size]) => [name, Buffer.from(
  createHash('sha512').update(name).digest('hex').repeat(Math.ceil(size / 128)).slice(0, size))]));

export const TOTAL = Object.values(SIZES).reduce((sum, size) => sum + size, 0);
export const sha256 = (content) => createHash('sha256').update(content).digest('hex');

/**
 * Serves the model's files over HTTP with Range support. `cutAfter` ends the connection of the first
 * request for the encoder after that many bytes, as a dropped network does. `slow` sends that first
 * encoder request in small pieces, ten seconds in all, so that the download stays in progress while a
 * check looks at it.
 */
export async function serveModel({ cutAfter = null, slow = false } = {}) {
  const requests = [];
  const timers = new Set();
  let first = true;
  const server = createServer((request, response) => {
    const name = decodeURIComponent(request.url.slice(1));
    const content = FILES[name];
    if (!content) {
      response.writeHead(404).end();
      return;
    }
    const range = /^bytes=(\d+)-$/.exec(request.headers.range ?? '');
    const from = range ? Number(range[1]) : 0;
    requests.push({ name, range: request.headers.range ?? null });
    const body = content.subarray(from);
    response.writeHead(range ? 206 : 200, { 'content-length': body.length, 'accept-ranges': 'bytes' });
    if (name !== 'encoder.int8.onnx' || !first) {
      response.end(body);
      return;
    }
    first = false;
    const end = cutAfter ?? body.length;
    let sent = 0;
    const send = () => {
      if (response.destroyed) return;
      if (sent >= end) {
        if (cutAfter === null) response.end();
        else response.destroy();
        return;
      }
      const chunk = body.subarray(sent, Math.min(end, sent + (slow ? 8192 : end)));
      sent += chunk.length;
      response.write(chunk, () => timers.add(setTimeout(send, slow ? 40 : 0)));
    };
    send();
  });
  await new Promise((resolve) => server.listen(0, '127.0.0.1', resolve));
  const { port } = server.address();
  return {
    requests,
    manifest: () => ({
      files: Object.entries(FILES).map(([name, content]) => ({
        name, url: `http://127.0.0.1:${port}/${encodeURIComponent(name)}`, bytes: content.length, sha256: sha256(content),
      })),
    }),
    close: async () => { for (const timer of timers) clearTimeout(timer); server.closeAllConnections(); await new Promise((resolve) => server.close(resolve)); },
  };
}

/** A folder for the model outside the space and a manifest file for the app to read. */
export function modelFolder(manifest, { ready = false } = {}) {
  const root = mkdtempSync(path.join(tmpdir(), 'vivarium-dictation-'));
  const folder = path.join(root, 'model');
  mkdirSync(folder);
  const file = path.join(root, 'manifest.json');
  writeFileSync(file, JSON.stringify(manifest));
  if (ready) for (const [name, content] of Object.entries(FILES)) writeFileSync(path.join(folder, name), content);
  return { root, folder, manifest: file, remove: () => rmSync(root, { recursive: true, force: true }) };
}

export function dictationApp(space, model, { mode = 'fake', appearance, env, sandbox } = {}) {
  return launchApp(space, {
    appearance, sandbox,
    env: {
      VIVARIUM_DEBUG_DICTATION: mode,
      VIVARIUM_DEBUG_DICTATION_TRACE: '1',
      VIVARIUM_DEBUG_DICTATION_TEXT: WORDS,
      VIVARIUM_DEBUG_DICTATION_DIR: model.folder,
      VIVARIUM_DEBUG_DICTATION_MANIFEST: model.manifest,
      ...env,
    },
  });
}

export function dictationTrace(app) {
  const prefix = 'vivarium-dictation-test ';
  const lines = app.output.join('').split('\n');
  lines.pop();
  return lines.filter((line) => line.startsWith(prefix)).map((line) => JSON.parse(line.slice(prefix.length)));
}

export function makePartSpace(options) {
  return makeSpace(options);
}

export async function openPart(browser) {
  await openWork(browser);
  await openBranch(browser, 'Parte (II)');
  await eventually(() => page(browser, 'editor'), (editor) => editor.exists && editor.blocks.length > 0);
}

/** Puts the caret at the end of the last paragraph of the part, as the author does before dictating. */
export async function caretAtEnd(browser) {
  await page(browser, 'caret', -1, 'end');
}

export function pressShortcut(browser) {
  return browser.execute(() => {
    const target = document.activeElement ?? document.body;
    return target.dispatchEvent(new KeyboardEvent('keydown', { key: ' ', code: 'Space', altKey: true, bubbles: true, cancelable: true }));
  });
}

export async function openConnections(browser) {
  await openConnectionsScreen(browser);
  await eventually(() => cardText(browser), (text) => text.length > 0, { message: 'the dictation card' });
}

export function cardText(browser) {
  return browser.execute(() => document.querySelector('vv-dictation-card')?.innerText.replace(/\s+/g, ' ').trim() ?? '');
}

export const AUDIO = /\.(wav|wave|aif|aiff|caf|m4a|mp3|mp4|flac|ogg|opus|pcm|raw|webm|amr|aac)$/i;
const SIGNATURES = [['RIFF', 0], ['FORM', 0], ['caff', 0], ['fLaC', 0], ['OggS', 0], ['ID3', 0], ['ftyp', 4]];

/** Every file under `folders` that is, or is called, a sound. */
export function audioFiles(folders) {
  const found = [];
  const walk = (dir) => {
    let names;
    try { names = readdirSync(dir); } catch { return; }
    for (const name of names) {
      const file = path.join(dir, name);
      let stat;
      try { stat = statSync(file); } catch { continue; }
      if (stat.isDirectory()) walk(file);
      else if (stat.isFile()) {
        const head = Buffer.alloc(12);
        try {
          const handle = openSync(file, 'r');
          readSync(handle, head, 0, 12, 0);
          closeSync(handle);
        } catch { /* unreadable */ }
        const signed = SIGNATURES.some(([tag, at]) => head.subarray(at, at + tag.length).toString('latin1') === tag);
        if (AUDIO.test(name) || signed) found.push(file);
      }
    }
  };
  for (const folder of folders) if (existsSync(folder)) walk(folder);
  return found;
}

