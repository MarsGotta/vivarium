// The material of Tidewater in the built app: the canon space, a small web server of the test's own on this Mac that only
// a debug build may read, and what the author presses and reads in the view.
import { mkdtempSync, rmSync } from 'node:fs';
import { createServer } from 'node:http';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { launchApp } from './app.mjs';
import { canonSpace, documents, press } from './canon.mjs';
import { removeSpace } from './space.mjs';
import { eventually, openBranch, openView, openWork } from './ui.mjs';

export const INTERVIEW = '[00:12] Iris: La marea sube antes de la feria.\n[03:21] Nora: Dejé la llave bajo la red.\n[03:40] Iris: No la busques de noche.\n';
export const PAGE = '<!doctype html><html><head><title>Mareas vivas</title><script>document.title="x"</script></head><body><nav>Menú</nav><h1>Mareas vivas</h1><p>La marea viva llega con la luna nueva.</p></body></html>';

/** Serves `PAGE` on 127.0.0.1 while `run` lasts. */
async function withPage(run) {
  const server = createServer((_, response) => {
    response.writeHead(200, { 'content-type': 'text/html; charset=utf-8' });
    response.end(PAGE);
  });
  await new Promise((done) => server.listen(0, '127.0.0.1', done));
  try {
    return await run(`127.0.0.1:${server.address().port}`);
  } finally {
    server.closeAllConnections();
    server.close();
  }
}

/** The app on the canon space with a part open; `run` gets the browser, the space, the server's address and the outputs folder. */
export function inMaterial(run, options = {}) {
  return withPage(async (host) => {
    const space = canonSpace();
    // A work with no canon calls the view «Material».
    if (options.withoutCanon) rmSync(path.join(space, 'tidewater', 'canon'), { recursive: true });
    const out = mkdtempSync(path.join(tmpdir(), 'vivarium-book-'));
    let app;
    try {
      app = await launchApp(space, { ...options, env: { VIVARIUM_DEBUG_MATERIAL_HOST: host, VIVARIUM_DEBUG_PICK_OUTPUTS: out } });
      await openWork(app.browser);
      await openBranch(app.browser, 'Parte (II)');
      return await run(app.browser, space, host, out);
    } finally {
      try {
        await app?.close();
      } finally {
        removeSpace(space);
        removeSpace(out);
      }
    }
  });
}

export async function openMaterial(browser) {
  await openView(browser, 'Canon');
  await eventually(() => documents(browser), (names) => names.length > 0, { message: 'the material' });
}

/** Pastes a link into the box and adds it. */
export async function addLink(browser, link) {
  await press(browser, 'Añadir material');
  await eventually(() => browser.execute((text) => {
    const box = document.querySelector('vv-material-add .content');
    if (!box) return false;
    const clipboardData = new DataTransfer();
    clipboardData.setData('text/plain', text);
    box.dispatchEvent(new ClipboardEvent('paste', { clipboardData, bubbles: true, cancelable: true }));
    return true;
  }, link), Boolean, { message: 'pasting the link' });
  await press(browser, 'Añadir', 'vv-material-add');
  await eventually(() => browser.execute(() => !document.querySelector('vv-material-add')), Boolean, { message: 'the box closing' });
}

/** Chooses a thing of the list by its title. */
export async function choose(browser, title) {
  await eventually(() => browser.execute((name) => {
    const row = [...document.querySelectorAll('vv-canon-list .document')].find((item) => item.querySelector('.title').textContent.trim() === name);
    row?.click();
    return Boolean(row);
  }, title), Boolean, { message: `choosing «${title}»` });
}

/** What the view says of the open thing: its names, its lines and where it is used. */
export const shown = (browser) => browser.execute(() => {
  const text = (selector) => document.querySelector(selector)?.textContent.replace(/\s+/g, ' ').trim() ?? '';
  return {
    head: text('vv-canon-head .vv-meta'),
    title: text('vv-canon-head h1'),
    lines: [...document.querySelectorAll('vv-canon-reader .said')].map((item) => item.textContent.trim()),
    used: [...document.querySelectorAll('vv-material-used .use')].map((item) => item.textContent.replace(/\s+/g, ' ').trim()),
    speakers: [...document.querySelectorAll('vv-material-used .vv-chip')].map((item) => item.textContent.trim()),
    pages: [...document.querySelectorAll('vv-pdf-page img')].length,
  };
});

/** Presses a line, so that what can be done with it shows. */
export async function chooseLine(browser, words) {
  await eventually(() => browser.execute((said) => {
    const line = [...document.querySelectorAll('vv-canon-reader .line')].find((item) => item.textContent.includes(said));
    line?.click();
    return Boolean(line);
  }, words), Boolean, { message: `the line «${words}»` });
}
