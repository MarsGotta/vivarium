// Two devices and their copy, always a bare repository in a temporary folder: never a server, never the network.
import { mkdtempSync, readdirSync, realpathSync, rmSync } from 'node:fs';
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

/** A second device, which brings the space from the copy as the author does: from the Welcome. */
export async function bring(t, address, name = 'iPhone') {
  const folder = folderFor(t, 'brought');
  const app = await launchApp(undefined, { env: { VIVARIUM_DEBUG_DEVICE: name, VIVARIUM_DEBUG_PICK_FOLDER: folder } });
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
  await click(browser, 'Ir a la Biblioteca');
  await eventually(() => readdirSync(folder), (names) => names.includes('tidewater'), { message: 'the trees in the new folder' });
  return { ...app, space: folder };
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
  return { copy, mac, phone };
}

/** «Poner al día» on a device with something new, and until the copy holds it: «Al día» is already said before the upload. */
export async function send(device, copy) {
  const before = git(copy, 'rev-parse', 'main');
  await click(device.browser, 'Poner al día');
  await eventually(() => git(copy, 'rev-parse', 'main'), (now) => now !== before, { message: 'the copy taking it' });
}

/** «Poner al día», and until it is done. */
export async function catchUp({ browser }, then = 'Al día') {
  await click(browser, 'Poner al día');
  await says(browser, then);
}

export const shownRows = (browser) => page(browser, 'rows');
