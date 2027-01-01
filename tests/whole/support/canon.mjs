// The prepared space of the canon: Tidewater with two characters and one canon document made of a synthetic HTML
// transcript (fixtures/canon-space, fixtures/canon-transcripts). Nothing here reads the author's real folder.
import { readFileSync } from 'node:fs';
import path from 'node:path';
import { launchApp } from './app.mjs';
import { fakeClaude } from './claude-review.mjs';
import { FIXTURES } from './paths.mjs';
import { makeSpace, removeSpace } from './space.mjs';
import { eventually, openWork, page, openView } from './ui.mjs';

export const DOCUMENT = 'tidewater/canon/noche-de-las-luces.md';
export const TRANSCRIPT = path.join(FIXTURES, 'canon-transcripts', 'noche-de-las-luces.html');

export const canonSpace = () => makeSpace({ additions: [['canon-space/tidewater', 'tidewater']] });

/** Runs `run` with the canon space open in the app; `options.review` installs the fake agent that attributes lines. */
export async function inCanon(run, options = {}) {
  const space = canonSpace();
  const claude = options.review ? fakeClaude({ state: 'connected', review: options.review }) : null;
  let app;
  try {
    app = await launchApp(space, { ...options, ...(claude ? { env: claude.env } : {}) });
    await openWork(app.browser);
    return await run(app.browser, space, claude);
  } finally {
    try {
      await app?.close();
    } finally {
      claude?.close();
      removeSpace(space);
    }
  }
}

export const transcript = () => readFileSync(TRANSCRIPT);

/** Presses the visible Kimen button with exactly this text, inside `scope`. */
export function press(browser, label, scope = 'vv-canon') {
  return eventually(() => browser.execute((selector, text) => {
    const root = document.querySelector(selector);
    const button = [...(root?.querySelectorAll('ki-button') ?? [])].find((item) => item.textContent.replace(/\s+/g, ' ').trim() === text && item.getClientRects().length);
    const inner = button?.shadowRoot?.querySelector('button');
    if (!inner || inner.disabled) return false;
    inner.click();
    return true;
  }, scope, label), Boolean, { message: `pressing "${label}"` });
}

/** Writes in the Kimen field whose label is `label`, as typing does. */
export function fillField(browser, label, value, scope = 'vv-canon') {
  return eventually(() => browser.execute((selector, name, text) => {
    const field = [...document.querySelectorAll(`${selector} ki-input`)].find((item) => item.getAttribute('label') === name && item.getClientRects().length);
    if (!field) return false;
    field.value = text;
    field.dispatchEvent(new Event('input', { bubbles: true, composed: true }));
    return true;
  }, scope, label, value), Boolean, { message: `filling "${label}"` });
}

export async function openCanon(browser) {
  await openView(browser, 'Canon');
  await eventually(() => documents(browser), (names) => names.length > 0, { message: 'the canon documents' });
}

export const documents = (browser) => browser.execute(() => [...document.querySelectorAll('vv-canon-list .document .title')].map((item) => item.textContent.trim()));

/** The lines of the open document: who, what and the anchor. */
export const lines = (browser) => browser.execute(() => [...document.querySelectorAll('vv-canon-reader .row')].map((row) => ({
  who: row.querySelector('.who')?.textContent.trim() ?? '',
  said: row.querySelector('.said').textContent.trim(),
  anchor: row.querySelector('.anchor').textContent.trim(),
  proposal: row.querySelector('.proposal')?.textContent.replace(/\s+/g, ' ').trim() ?? null,
})));

export const hits = (browser) => browser.execute(() => [...document.querySelectorAll('vv-canon-results .hit')].map((hit) => ({
  where: hit.querySelector('.where').textContent.trim(),
  who: hit.querySelector('.who').textContent.trim(),
  said: hit.querySelector('.said').textContent.trim(),
})));

/** Hands the box of «Añadir material» the files the author would choose or drag, as its picker receives them. A number for what
 * a file holds makes it of that many empty megabytes. */
export async function handFiles(browser, files) {
  await eventually(() => browser.execute((made) => {
    const input = document.querySelector('vv-material-add ki-file-upload')?.shadowRoot?.querySelector('input[type=file]');
    if (!input) return false;
    const transfer = new DataTransfer();
    const megabyte = new Blob([new Uint8Array(1024 * 1024)]);
    for (const [name, held, mime] of made) {
      const parts = typeof held === 'number' ? Array(held).fill(megabyte) : [Uint8Array.from(atob(held), (character) => character.charCodeAt(0))];
      transfer.items.add(new File(parts, name, { type: mime }));
    }
    input.files = transfer.files;
    input.dispatchEvent(new Event('change', { bubbles: true }));
    return true;
  }, files.map(([name, held, type]) => [name, typeof held === 'number' ? held : Buffer.from(held).toString('base64'), type])), Boolean, { message: 'the box of added files' });
}

/** Adds one file as the author does: the box, the file and «Añadir». */
export async function chooseFile(browser, name, content, type) {
  await press(browser, 'Añadir material');
  await handFiles(browser, [[name, content, type]]);
  await press(browser, 'Añadir', 'vv-material-add');
  await eventually(() => browser.execute(() => !document.querySelector('vv-material-add')), Boolean, { message: 'the box closing' });
}
