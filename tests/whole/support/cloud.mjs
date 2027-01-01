// Two devices and their copy, always a bare repository in a temporary folder, and a server of this computer that lets nobody in: never the
// network.
import { execFileSync } from 'node:child_process';
import { chmodSync, existsSync, mkdtempSync, readFileSync, readdirSync, realpathSync, rmSync, writeFileSync } from 'node:fs';
import { createServer } from 'node:https';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { launchApp } from './app.mjs';
import { click, typeIn, welcome } from './new-tree.mjs';
import { git, makeSpace, removeSpace } from './space.mjs';
import { eventually, page } from './ui.mjs';

export const PART = 'tidewater/branches/ep3-harvest-festival/ch-05-iris/part-2.md';

/** An empty folder of the test's own, removed with it. */
export function folderFor(t, name) {
  const dir = realpathSync(mkdtempSync(path.join(tmpdir(), `vivarium-${name}-`)));
  // The hooks run in the order they are given, before the apps that may still write here are closed: a failure would leave them running.
  t.after(() => {
    try {
      rmSync(dir, { recursive: true, force: true, maxRetries: 8, retryDelay: 250 });
    } catch {
      // It is a folder of the system's temporary ones.
    }
  });
  return dir;
}

export function bareCopy(t) {
  const dir = folderFor(t, 'copy');
  git(dir, 'init', '-q', '--bare', '-b', 'main');
  return dir;
}

/** A copy that takes the first upload only once `go` is called, or after two minutes. */
export function slowCopy(t) {
  const copy = bareCopy(t);
  const [hold, hook] = [path.join(copy, 'hold'), path.join(copy, 'hooks', 'pre-receive')];
  writeFileSync(hold, '');
  writeFileSync(hook, '#!/bin/sh\nn=0\nwhile [ -e hold ] && [ $n -lt 480 ]; do /bin/sleep 0.25; n=$((n+1)); done\n');
  chmodSync(hook, 0o755);
  return { copy, go: () => rmSync(hold, { force: true }) };
}

/** A copy that speaks https on this computer and lets nobody in, and what it was told to get in with. */
export async function refusing(t) {
  const folder = folderFor(t, 'refusing');
  const [key, cert] = [path.join(folder, 'key.pem'), path.join(folder, 'cert.pem')];
  execFileSync('openssl', ['req', '-x509', '-newkey', 'rsa:2048', '-nodes', '-keyout', key, '-out', cert, '-days', '1', '-subj', '/CN=127.0.0.1', '-addext', 'subjectAltName=IP:127.0.0.1'], { stdio: 'ignore' });
  const told = [];
  const server = createServer({ key: readFileSync(key), cert: readFileSync(cert) }, (request, response) => {
    if (request.headers.authorization) told.push(Buffer.from(request.headers.authorization.split(' ')[1], 'base64').toString());
    response.writeHead(401, { 'www-authenticate': 'Basic realm="copy"' });
    response.end();
  });
  await new Promise((done) => server.listen(0, '127.0.0.1', done));
  t.after(() => server.close());
  return { address: `https://127.0.0.1:${server.address().port}/copy.git`, cert, told };
}

/** The cleanups of one launch of a design test, which runs the app itself: `t` takes them, and `run` does them. */
export function cleanups() {
  const after = [];
  return { t: { after: (run) => after.push(run) }, run: async () => { for (const each of after) await each(); } };
}

/** What the window shows, in one line. */
export const words = async (browser) => (await page(browser, 'shownWords', null)).join(' ').replace(/\s+/g, ' ');

export const says = (browser, text) => eventually(() => words(browser), (all) => all.includes(text), { message: `the screen saying «${text}»` });

/** The library's «Copia en la nube», which is where a test reaches the page from. */
export async function openPage(browser) {
  await click(browser, 'Copia en la nube');
  await says(browser, 'Últimos cambios');
}

export async function typeAddress(browser, address) {
  await typeIn(browser, 'ki-input[placeholder="https://"], ki-dialog ki-input, vv-cloud-bring ki-input', address);
}

/** The dialog's «Conectar», once what was typed has reached it: a press on a button still disabled does nothing. */
export async function submit(browser) {
  await eventually(() => browser.execute(() => {
    const button = [...document.querySelectorAll('ki-dialog ki-button')].find((one) => one.textContent.trim() === 'Conectar');
    return Boolean(button && !button.disabled && !button.loading && button.shadowRoot?.querySelector('button:not([disabled])'));
  }), Boolean, { message: 'the button of the dialog ready' });
  await page(browser, 'click', 'Conectar', 'dialog');
}

/** «En otro sitio», in the first step: the button holds its name and why. */
export async function otherPlace(browser) {
  const pressed = () => browser.execute(() => {
    const place = document.querySelector('ki-dialog [data-place="other"]');
    place?.click();
    return place?.textContent.includes('En otro sitio') ?? false;
  });
  await eventually(pressed, Boolean, { message: 'the other place' });
  await eventually(() => browser.execute(() => document.querySelector('ki-dialog [data-place="other"]')?.getAttribute('aria-pressed')), (now) => now === 'true', { message: 'the other place chosen' });
}

/** The first step of the board, for a copy that is not at GitHub. */
export async function chooseAnotherPlace(browser) {
  await click(browser, 'Conectar');
  await otherPlace(browser);
  await click(browser, 'Seguir');
}

/** Connects from the page, through the steps of the board. */
export async function connect(browser, address) {
  await chooseAnotherPlace(browser);
  await typeAddress(browser, address);
  await submit(browser);
}

/** A device with its own copy of the fixture, on the library. */
export async function device(t, { name = 'Mac', space, env = {}, appearance } = {}) {
  const folder = space ?? makeSpace();
  const app = await launchApp(folder, { appearance, env: { VIVARIUM_DEBUG_DEVICE: name, ...env } });
  t.after(() => app.close());
  t.after(() => removeSpace(folder));
  return { ...app, space: folder };
}

/** A second device, which asks the copy for the space as the author does: from the Welcome. */
export async function askFor(t, address, { name = 'iPhone', env = {} } = {}) {
  const folder = folderFor(t, 'brought');
  const app = await launchApp(undefined, { env: { VIVARIUM_DEBUG_DEVICE: name, VIVARIUM_DEBUG_PICK_FOLDER: folder, ...env } });
  t.after(() => app.close());
  const { browser } = app;
  await welcome(browser);
  await click(browser, 'Traer mi espacio');
  await click(browser, 'En otro sitio');
  await typeAddress(browser, address);
  await click(browser, 'Seguir');
  await says(browser, 'Tu copia');
  await click(browser, 'Cambiar…');
  await says(browser, folder.split('/').at(-1));
  await click(browser, 'Traer mi espacio');
  return { ...app, space: folder };
}

/** The same until its tree is there. She goes in as soon as she can, which may be before. */
export async function bring(t, address) {
  const app = await askFor(t, address);
  await click(app.browser, 'Ir a la Biblioteca');
  await eventually(() => existsSync(path.join(app.space, 'tidewater', 'index.md')), Boolean, { message: 'the tree in the new folder' });
  return app;
}

/** The first device connected to a new copy, and a second one that brought it. Both stand on the page. */
export async function twoDevices(t, { appearance } = {}) {
  const copy = bareCopy(t);
  const mac = await device(t, { appearance });
  await openPage(mac.browser);
  await connect(mac.browser, copy);
  await says(mac.browser, 'Al día');
  const phone = await bring(t, copy);
  await openPage(phone.browser);
  await says(phone.browser, 'Al día');
  return { copy, mac, phone };
}

/**
 * «Poner al día» on a device with something new, and until the copy holds its version: «Al día» is already said before the upload,
 * and the other device may send one of its own meanwhile.
 */
export async function send(device, copy) {
  const versions = () => git(copy, 'rev-list', 'main');
  const before = versions();
  await click(device.browser, 'Poner al día');
  const own = () => git(device.space, 'rev-parse', 'HEAD').trim();
  await eventually(own, (version) => !before.includes(version) && versions().includes(version), { message: 'the copy taking it' });
}

/** «Poner al día», and until it is done. */
export async function catchUp({ browser }, then = 'Al día') {
  await click(browser, 'Poner al día');
  await says(browser, then);
}

export const shownRows = (browser) => page(browser, 'rows');
