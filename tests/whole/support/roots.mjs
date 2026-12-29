import { launchApp } from './app.mjs';
import { makeSpace, removeSpace } from './space.mjs';
import { eventually, openWork, page } from './ui.mjs';

export const ROOTS = 'tidewater/roots';
export const NORA = `${ROOTS}/characters/nora-vance.md`;
export const MALFORMED = `${ROOTS}/objects/unreadable.md`;

export async function inRoots(run, options) {
  const space = makeSpace({ additions: [['roots', ROOTS]] });
  let app;
  try {
    app = await launchApp(space, options);
    const { browser } = app;
    await openWork(browser);
    await page(browser, 'click', 'Raíces', 'navigator');
    await eventually(() => page(browser, 'find', 'Nora Vance', 'navigator'), (hits) => hits.length > 0, {
      message: 'roots appearing in the navigator',
    });
    // The lateral opens with the people and their ties only (S37): the checks here reach roots of every type.
    await unfoldRootTypes(browser);
    return await run(browser, space);
  } finally {
    try {
      await app?.close();
    } finally {
      removeSpace(space);
    }
  }
}

/**
 * Opens every type of roots the lateral shows folded, and every «N más» it keeps: it opens with the people and their ties only,
 * and two roots in each open type (PropLateral, S37).
 */
export async function unfoldRootTypes(browser) {
  await browser.execute(() => document.querySelectorAll('nav .group-toggle[aria-expanded="false"]').forEach((toggle) => toggle.click()));
  await eventually(() => browser.execute(() => document.querySelectorAll('nav .group-toggle[aria-expanded="false"]').length), (folded) => folded === 0, {
    message: 'every type of roots open',
  });
  await browser.execute(() => document.querySelectorAll('nav .root-more:not([hidden])').forEach((more) => more.click()));
  await eventually(() => browser.execute(() => document.querySelectorAll('nav .root-more:not([hidden])').length), (kept) => kept === 0, {
    message: 'every root of every type listed',
  });
}

export async function openRoot(browser, name) {
  if (!(await page(browser, 'find', name, 'navigator')).length) await unfoldRootTypes(browser);
  await page(browser, 'click', name, 'navigator');
  await openRootView(browser, name);
}

export async function openRootView(browser, name) {
  await eventually(() => page(browser, 'editor'), (value) => value.title === name, { message: `root ${name} to open` });
}

export async function choosePlace(browser) {
  await page(browser, 'click', 'Añadir raíz o grupo', 'navigator');
  await page(browser, 'click', 'Lugar', 'navigator');
  await eventually(() => page(browser, 'find', 'Nombre de la raíz', 'editor'), (hits) => hits.length > 0, {
    message: 'the new root name field to appear',
  });
}

/** Edits the native field in the offscreen web view, including the input event Kimen listens for. */
export function editInput(browser, selector, value, submit = false) {
  return browser.execute((selector, value, submit) => {
    const host = document.querySelector(selector);
    const input = host?.shadowRoot?.querySelector('input, textarea') ?? host;
    if (!(input instanceof HTMLInputElement || input instanceof HTMLTextAreaElement)) throw new Error(`No input for ${selector}`);
    input.focus();
    input.value = value;
    input.dispatchEvent(new InputEvent('input', { bubbles: true, composed: true, data: value }));
    if (submit) input.form.requestSubmit();
  }, selector, value, submit);
}

/** Opens the detail of a property of the root on screen, where it is written (P6). */
export async function openProperty(browser, name) {
  await eventually(() => browser.execute((name) => {
    const found = [...document.querySelectorAll('vv-property-list button.name')].find((one) => one.textContent.trim() === name);
    found?.click();
    return Boolean(found) && document.querySelector('vv-property-panel h2')?.textContent.trim() === name;
  }, name), Boolean, { message: `the detail of ${name}` });
}

/** Opens the whole list of scenes of a relation's page («Ver las N escenas») and waits for it to be drawn. */
export async function showAllScenes(browser) {
  await eventually(() => browser.execute(() => {
    const more = document.querySelector('vv-root-together .all-link');
    if (!more) return false;
    if (more.getAttribute('aria-expanded') !== 'true') more.click();
    return Boolean(document.querySelector('vv-root-together .together-scene'));
  }), Boolean, { message: 'the whole list of scenes' });
}

/** The text of a root, below its header: the first change of a root also turns the header into the new format. */
export const belowHeader = (source) => source.slice(source.indexOf('\n---\n', 3) + 5);
