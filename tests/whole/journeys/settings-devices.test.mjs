// «Conectar un iPhone o iPad» in Ajustes › Conexiones: the pairing window with its QR code, the phone that pairs with it and the
// list of paired devices with «Quitar». The phone is a foreign TLS client (support/phone.mjs); nothing here reads a credential.
import assert from 'node:assert/strict';
import { createHash, X509Certificate } from 'node:crypto';
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { createConnection } from 'node:net';
import { test } from 'node:test';
import { launchApp } from '../support/app.mjs';
import { fakeClaude } from '../support/claude-review.mjs';
import { ask, connect, exchange, makePhone } from '../support/phone.mjs';
import { makeReviewSpace } from '../support/review-comments.mjs';
import { openSection } from '../support/settings.mjs';
import { removeSpace } from '../support/space.mjs';
import { eventually, waitForLibrary } from '../support/ui.mjs';

/** The version of the talk between the devices, as this build says it. */
const PROTOCOL = Number(/PROTOCOL: u32 = (\d+);/.exec(readFileSync(new URL('../../../crates/engine/src/phone/link/wire.rs', import.meta.url), 'utf8'))?.[1]);

async function withConnections(run, env = {}) {
  const space = makeReviewSpace();
  const claude = fakeClaude();
  let app;
  try {
    app = await launchApp(space, { env: { ...claude.env, ...env } });
    await waitForLibrary(app.browser);
    await openSection(app.browser, 'Conexiones', 'Conectar un iPhone o iPad');
    await run(app.browser);
  } finally {
    await app?.close();
    claude.close();
    removeSpace(space);
  }
}

const panel = (browser) => browser.execute(() => {
  const host = document.querySelector('vv-devices-settings');
  return {
    text: host.textContent.replace(/\s+/g, ' ').trim(),
    rows: [...host.querySelectorAll('[data-device]')].map((row) => ({
      text: row.textContent.replace(/\s+/g, ' ').trim(),
      buttons: [...row.querySelectorAll('ki-button')].map((button) => button.textContent.trim()),
    })),
    dialog: document.querySelector('vv-devices-settings ki-dialog') !== null,
  };
});

const code = (browser) => browser.execute(() => document.querySelector('vv-devices-settings ki-qr')?.value ?? null);

const listening = (port) => new Promise((resolve) => {
  const socket = createConnection({ port, host: '127.0.0.1' });
  socket.once('connect', () => { socket.destroy(); resolve(true); });
  socket.once('error', () => resolve(false));
});

const openWindow = async (browser) => {
  await browser.execute(() => document.querySelector('vv-devices-settings [data-pair]').click());
  const text = await eventually(() => code(browser), Boolean, { message: 'the QR code' });
  return JSON.parse(text);
};

test('hub-1 · «Conectar un iPhone o iPad» opens a window of ten minutes with a QR code that names this Mac, and the Mac listens only while it is open', () => withConnections(async (browser) => {
  const before = await panel(browser);
  assert.ok(before.text.includes('Conectar un iPhone o iPad') && before.text.includes('Ningún iPhone ni iPad conectado.'));
  assert.equal(before.dialog, false);
  const payload = await openWindow(browser);
  assert.equal(payload.app, 'vivarium');
  assert.equal(payload.v, 1);
  assert.ok(payload.name.trim().length > 0, 'the Mac\'s name');
  assert.match(payload.fingerprint, /^[0-9a-f]{64}$/);
  assert.match(payload.token, /^[0-9a-f]{32,}$/, 'a token of 128 bits at the least');
  assert.ok(payload.port > 0 && payload.addresses.length + payload.tailscale.length > 0, 'a port and where to find the Mac');
  const left = payload.expires - Date.now() / 1000;
  assert.ok(left > 540 && left <= 601, `the window lasts ten minutes (${left} s left)`);
  const open = await panel(browser);
  assert.ok(open.dialog && open.text.includes('apunta la cámara a este código') && open.text.includes('diez minutos'));
  assert.equal(await listening(payload.port), true, 'the Mac listens while the window is open');

  await browser.execute(() => document.querySelector('vv-devices-settings ki-dialog ki-button[slot="footer"]').click());
  await eventually(() => panel(browser), (now) => !now.dialog, { message: 'the window closed' });
  await eventually(() => listening(payload.port), (up) => up === false, { message: 'the Mac stopped listening' });
}));

/** The six digits the Mac and the phone derive from the two certificates and the token (crates/engine/src/phone/link/code.rs). */
function digits(mac, phone, token) {
  const hash = createHash('sha256');
  for (const part of ['vivarium-pairing-v1', mac, phone, token]) {
    const head = Buffer.alloc(8);
    head.writeBigUInt64BE(BigInt(Buffer.byteLength(part)));
    hash.update(head).update(part);
  }
  return String(hash.digest().readUInt32BE(0) % 1_000_000).padStart(6, '0');
}

const fingerprintOf = (phone) => createHash('sha256').update(new X509Certificate(phone.cert).raw).digest('hex');

const dialog = (browser) => browser.execute(() => {
  const asked = document.querySelector('vv-devices-settings [data-confirm]');
  return asked ? { text: asked.textContent.replace(/\s+/g, ' ').trim(), code: asked.querySelector('[data-code]').textContent.trim() } : null;
});

const shot = (browser, name) => (process.env.VIVARIUM_SHOTS_DIR ? browser.saveScreenshot(path.join(process.env.VIVARIUM_SHOTS_DIR, name)) : undefined);

/** A phone presents the token and waits: its answer is a promise that settles when the Mac decides. */
async function presents(browser, payload, name) {
  const phone = makePhone(name);
  const socket = await connect(phone, { port: payload.port, fingerprint: payload.fingerprint });
  const answer = ask(socket, { type: 'pair', token: payload.token, name });
  const asked = await eventually(() => dialog(browser), Boolean, { message: 'the Mac asking the author' });
  return { phone, socket, answer, asked };
}

test('hub-2 · a phone with the token is only recorded when the author says «Conectar», and then shows in the list; «Quitar» closes the door', () => withConnections(async (browser) => {
  const payload = await openWindow(browser);
  const where = { port: payload.port, fingerprint: payload.fingerprint };
  assert.deepEqual(await exchange(makePhone('Sin pedir'), where, { type: 'hello' }), { type: 'unpaired' }, 'unpaired, the phone is told only that');
  assert.deepEqual(await exchange(makePhone('Sin pedir'), where, { type: 'ai', call: { type: 'conversations', workId: 'tidewater' } }), { type: 'unpaired' }, 'unpaired, the Mac\'s team does not answer it either');
  assert.deepEqual(await exchange(makePhone('Intruso'), where, { type: 'pair', token: '0'.repeat(64), name: 'Intruso' }), { type: 'refused' }, 'a wrong token');

  const { phone, socket, answer, asked } = await presents(browser, payload, 'iPhone de prueba');
  assert.ok(asked.text.includes('«iPhone de prueba» quiere conectarse'), asked.text);
  assert.equal(asked.code, digits(payload.fingerprint, fingerprintOf(phone), payload.token), 'the same six digits on both sides');
  assert.equal((await panel(browser)).rows.length, 0, 'nothing is recorded before «Conectar»');
  await shot(browser, 'mac-5-confirmacion.png');
  await browser.execute(() => document.querySelector('vv-devices-settings [data-accept]').click());
  const paired = await answer;
  socket.destroy();
  assert.equal(paired.type, 'paired');
  assert.equal(paired.name, payload.name);
  const listed = await eventually(() => panel(browser), (now) => now.rows.length === 1 && !now.dialog, { message: 'the device listed and the window closed' });
  assert.ok(listed.rows[0].text.startsWith('iPhone de prueba') && listed.rows[0].text.includes('Conectado el'));
  assert.deepEqual(listed.rows[0].buttons, ['Quitar']);

  const hello = await exchange(phone, where, { type: 'hello' });
  assert.deepEqual([hello.type, hello.protocol, hello.name], ['hello', PROTOCOL, payload.name]);
  assert.equal(typeof hello.claude, 'boolean');
  assert.equal(await exchange(makePhone('Tarde'), where, { type: 'pair', token: payload.token, name: 'Tarde' }), null, 'the token was spent');

  await browser.execute(() => document.querySelector('vv-devices-settings [data-device] ki-button').click());
  await eventually(() => panel(browser), (now) => now.rows.length === 0 && now.text.includes('Ningún iPhone ni iPad conectado.'), { message: 'the device removed' });
  await eventually(() => listening(payload.port), (up) => up === false, { message: 'the last device left: the door closed' });
  assert.equal(await exchange(phone, where, { type: 'hello' }), null, 'the removed phone is refused');
  assert.equal(await exchange(phone, where, { type: 'ai', call: { type: 'conversations', workId: 'tidewater' } }), null, 'and so is its request for the team');
}));

test('hub-3 · «Rechazar» refuses the phone, records nothing and spends the token', () => withConnections(async (browser) => {
  const payload = await openWindow(browser);
  const { socket, answer } = await presents(browser, payload, 'iPhone ajeno');
  await browser.execute(() => document.querySelector('vv-devices-settings [data-reject]').click());
  assert.deepEqual(await answer, { type: 'refused' });
  socket.destroy();
  const after = await eventually(() => panel(browser), (now) => !now.dialog, { message: 'the question closed' });
  assert.equal(after.rows.length, 0);
  const where = { port: payload.port, fingerprint: payload.fingerprint };
  assert.equal(await exchange(makePhone('Otra vez'), where, { type: 'pair', token: payload.token, name: 'Otra vez' }), null, 'the token is spent');
}));

test('the app opens when the identity its devices know it by cannot be kept, Conexiones says that no device can be connected, and trying again connects one once it can', async () => {
  const home = mkdtempSync(path.join(tmpdir(), 'vivarium-home-'));
  const data = path.join(home, 'Library', 'Application Support', 'app.vivarium.desktop');
  mkdirSync(data, { recursive: true });
  writeFileSync(path.join(data, 'hub'), 'a file where the folder goes');
  try {
    await withConnections(async (browser) => {
      await browser.execute(() => document.querySelector('vv-devices-settings [data-pair]').click());
      await eventually(() => panel(browser), (now) => now.text.includes('No se ha podido abrir la conexión.'), { message: 'the reason in Conexiones' });
      rmSync(path.join(data, 'hub'));
      await openWindow(browser);
    }, { HOME: home });
  } finally {
    rmSync(home, { recursive: true, force: true });
  }
});
