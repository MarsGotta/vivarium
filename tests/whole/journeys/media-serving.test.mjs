// gdd:media-1 media-2 media-3 media-4
// Round 6, media (core): files are copied in beside their document through the engine, and the window loads them
// from the space by the app's own address, and only them.
import assert from 'node:assert/strict';
import { existsSync, mkdirSync, readdirSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { launchApp } from '../support/app.mjs';
import { bytes, makeSpace, removeSpace, snapshot } from '../support/space.mjs';
import { silence } from '../support/media.mjs';
import { waitForLibrary } from '../support/ui.mjs';

const ROOT = 'tidewater/roots/characters/nora-vance.md';
const PART = 'branches/ep3-harvest-festival/branch.md';
// A 3 by 2 PNG, so that a load says its size.
const PNG = Buffer.from('iVBORw0KGgoAAAANSUhEUgAAAAMAAAACCAYAAACddGYaAAAAEklEQVR4nGP8z8DwnwEJMGIlABM9Af8wP1iFAAAAAElFTkSuQmCC', 'base64');

function addRoot(space) {
  const dir = path.join(space, 'tidewater/roots/characters');
  mkdirSync(dir, { recursive: true });
  writeFileSync(path.join(dir, 'nora-vance.md'), '---\ntype: Character\ntitle: Nora Vance\n---\n\nNora.\n');
}

/** What the window does when the author drops or picks a file: the bytes go to the engine as the body of one request. */
const importIn = (browser, work, owner, name, data) =>
  browser.executeAsync(
    (work, owner, name, data, size, done) => {
      const headers = { 'x-vivarium-owner': encodeURIComponent(owner), 'x-vivarium-name': encodeURIComponent(name) };
      if (work) headers['x-vivarium-work'] = encodeURIComponent(work);
      window.__TAURI_INTERNALS__
        .invoke('import_media', size ? new Uint8Array(size) : new Uint8Array(data), { headers })
        .then((path) => done({ path }), (error) => done({ code: error?.code ?? String(error) }));
    },
    work,
    owner,
    name,
    typeof data === 'number' ? [] : [...data],
    typeof data === 'number' ? data : 0,
  );

const loads = (browser, address) =>
  browser.executeAsync((address, done) => {
    const image = new Image();
    image.onload = () => done({ width: image.naturalWidth, height: image.naturalHeight });
    image.onerror = () => done(null);
    image.src = address;
  }, address);

const filesUnder = (dir) =>
  existsSync(dir) ? readdirSync(dir, { recursive: true }).sort().map(String) : [];

test('media-1 media-2 · a file is copied in beside its root under a safe name, and a taken name is never replaced', async () => {
  const space = makeSpace();
  addRoot(space);
  const before = bytes(space, ROOT);
  const app = await launchApp(space);
  try {
    const { browser } = app;
    await waitForLibrary(browser);
    const first = await importIn(browser, 'tidewater', 'roots/characters/nora-vance.md', 'Retrato de Nora (1).JPG', PNG);
    assert.deepEqual(first, { path: 'nora-vance.assets/retrato-de-nora-1.jpg' });
    assert.ok(bytes(space, 'tidewater/roots/characters/nora-vance.assets/retrato-de-nora-1.jpg').equals(PNG));
    assert.ok(bytes(space, ROOT).equals(before), 'the root file itself changed');

    const second = await importIn(browser, 'tidewater', 'roots/characters/nora-vance.md', 'a.png', Buffer.from('one'));
    const again = await importIn(browser, 'tidewater', 'roots/characters/nora-vance.md', 'a.png', Buffer.from('two'));
    const third = await importIn(browser, 'tidewater', 'roots/characters/nora-vance.md', 'A.PNG', Buffer.from('three'));
    assert.deepEqual([second.path, again.path, third.path], ['nora-vance.assets/a.png', 'nora-vance.assets/a-2.png', 'nora-vance.assets/a-3.png']);
    assert.equal(bytes(space, 'tidewater/roots/characters/nora-vance.assets/a.png').toString(), 'one');
  } finally {
    await app.close();
    removeSpace(space);
  }
});

test('media-3 · files that are not shown, too big, or for a document that cannot hold them are refused with a reason and nothing is added', async () => {
  const space = makeSpace();
  addRoot(space);
  const before = snapshot(space);
  const app = await launchApp(space);
  try {
    const { browser } = app;
    await waitForLibrary(browser);
    const owner = 'roots/characters/nora-vance.md';
    assert.equal((await importIn(browser, 'tidewater', owner, 'a.pdf', PNG)).code, 'mediaUnsupported');
    assert.equal((await importIn(browser, 'tidewater', owner, 'a.heic', PNG)).code, 'mediaHeic');
    assert.equal((await importIn(browser, 'tidewater', owner, 'film.mp4', 50 * 1024 * 1024 + 1)).code, 'mediaTooBig');
    assert.equal((await importIn(browser, 'tidewater', '../outside.md', 'a.png', PNG)).code, 'invalid');
    assert.equal((await importIn(browser, 'tidewater', '.vivarium/notes.md', 'a.png', PNG)).code, 'invalid');
    assert.deepEqual(snapshot(space), before, 'a refusal added or changed something in the space');
    // A part holds pictures since 24 December (P20): the file goes beside it, and the part is not touched.
    const part = bytes(space, `tidewater/${PART}`);
    assert.deepEqual(await importIn(browser, 'tidewater', PART, 'a.png', PNG), { path: `${path.basename(PART, '.md')}.assets/a.png` });
    assert.ok(bytes(space, `tidewater/${PART}`).equals(part));
  } finally {
    await app.close();
    removeSpace(space);
  }
});

test('media-4 · the window loads a picture of the space by its address, and nothing outside it', async () => {
  const space = makeSpace();
  addRoot(space);
  mkdirSync(path.join(space, 'tidewater/roots/characters/nora-vance.assets'), { recursive: true });
  writeFileSync(path.join(space, 'tidewater/roots/characters/nora-vance.assets/portrait.png'), PNG);
  writeFileSync(path.join(space, 'tidewater/roots/characters/nora-vance.assets/notes.txt'), 'text');
  writeFileSync(path.join(space, 'tidewater/roots/characters/nora-vance.assets/voice.wav'), silence());
  mkdirSync(path.join(space, '.vivarium'), { recursive: true });
  writeFileSync(path.join(space, '.vivarium/secret.png'), PNG);
  const app = await launchApp(space);
  try {
    const { browser } = app;
    await waitForLibrary(browser);
    const at = (relative) => `vivarium-media://localhost/${relative}`;
    assert.deepEqual(await loads(browser, at('tidewater/roots/characters/nora-vance.assets/portrait.png')), { width: 3, height: 2 });
    for (const hidden of [
      '.vivarium/secret.png',
      '%2evivarium/secret.png',
      'tidewater/../.vivarium/secret.png',
      'tidewater/roots/characters/nora-vance.assets/notes.txt',
      'tidewater/roots/characters/nora-vance.assets/missing.png',
      '%2Fetc%2Fhosts.png',
      '/etc/hosts.png',
    ]) {
      assert.equal(await loads(browser, at(hidden)), null, `${hidden} was shown`);
    }
    // A player asks for a file in parts: a sound of the space loads its length.
    const sound = await browser.executeAsync((address, done) => {
      const audio = new Audio();
      audio.onloadedmetadata = () => done({ seconds: Math.round(audio.duration * 10) / 10 });
      audio.onerror = () => done(null);
      audio.src = address;
    }, at('tidewater/roots/characters/nora-vance.assets/voice.wav'));
    assert.deepEqual(sound, { seconds: 0.1 });
    assert.ok(filesUnder(path.join(space, '.vivarium')).includes('secret.png'));
  } finally {
    await app.close();
    removeSpace(space);
  }
});
