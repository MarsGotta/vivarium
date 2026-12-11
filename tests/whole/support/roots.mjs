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
    return await run(browser, space);
  } finally {
    try {
      await app?.close();
    } finally {
      removeSpace(space);
    }
  }
}

export async function openRoot(browser, name) {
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
    const input = host?.shadowRoot?.querySelector('input') ?? host;
    if (!(input instanceof HTMLInputElement || input instanceof HTMLTextAreaElement)) throw new Error(`No input for ${selector}`);
    input.focus();
    input.value = value;
    input.dispatchEvent(new InputEvent('input', { bubbles: true, composed: true, data: value }));
    if (submit) input.form.requestSubmit();
  }, selector, value, submit);
}
