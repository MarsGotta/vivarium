// What the Cuaderno checks share: Tidewater with a decision in the notebook and another kept as a root, a revision
// linked to part 1, a note of who knows what and a secret that declares it.
import { launchApp } from './app.mjs';
import { snapshot, makeSpace, removeSpace } from './space.mjs';
import { eventually, openWork, page } from './ui.mjs';

export const WORK = 'tidewater';
export const PART_1 = `${WORK}/branches/ep3-harvest-festival/ch-05-iris/part-1.md`;
export const DECISION = `${WORK}/notebook/decisions/nora-ya-no-cuenta-barcas.md`;
export const LEGACY = `${WORK}/roots/decisions/el-faro-se-apaga.md`;

export const notebookSpace = () => makeSpace({ additions: [['notebook/tidewater', WORK]] });

/** The author's files: everything but what the app keeps in `.vivarium/`. */
export const authorFiles = (space) => Object.fromEntries(Object.entries(snapshot(space)).filter(([name]) => !name.includes('.vivarium/')));

/** Runs `run` with the space open in the app. */
export async function inNotebook(run, options) {
  const space = notebookSpace();
  let app;
  try {
    app = await launchApp(space, options);
    await openWork(app.browser);
    return await run({ app, browser: app.browser, space });
  } finally {
    try {
      await app?.close();
    } finally {
      removeSpace(space);
    }
  }
}

/** Everything the main region says, also below the fold of its scroll. */
export const mainText = (browser) => browser.execute(() => document.querySelector('main')?.innerText ?? '');

/** The title of the page in the main region. */
export const pageTitle = (browser) => browser.execute(() => document.querySelector('main h1')?.textContent.trim() ?? '');

/** Opens a page of the Cuaderno from the lateral, as the author does («Decisiones» or «Revisiones»), and waits for it. */
export async function openNotebook(browser, section = 'Decisiones') {
  await page(browser, 'click', 'Cuaderno', 'navigator');
  await page(browser, 'click', section, 'navigator');
  await eventually(() => pageTitle(browser), (title) => title === section, { message: `the page ${section}` });
  // The page is read once the notebook has loaded: its section is drawn, with its intro.
  await eventually(() => browser.execute(() => Boolean(document.querySelector('main vv-notebook-section'))), Boolean, { message: `the entries of ${section}` });
  return mainText(browser);
}

/** Opens one entry by its title. */
export async function openEntry(browser, title) {
  await page(browser, 'click', title, 'editor');
  return eventually(() => page(browser, 'find', 'Título', 'editor'), (hits) => hits.length > 0, { message: `the entry ${title}` });
}

/** Sets a Kimen select by its label, as choosing from its list does. */
export function choose(browser, label, value) {
  return browser.execute((label, value) => {
    const select = [...document.querySelectorAll('ki-select')].find((item) => item.getAttribute('label') === label);
    if (!select) throw new Error(`No select ${label}`);
    select.value = value;
    select.dispatchEvent(new Event('change', { bubbles: true }));
  }, label, value);
}

/** Presses «Nueva entrada» in the bar of the page that is open. */
export function startEntry(browser) {
  return page(browser, 'click', 'Nueva entrada', 'titleBar');
}

/** Presses a button once the page has enabled it, as the author does after typing. */
export async function pressWhenReady(browser, label) {
  await eventually(() => page(browser, 'isDisabled', label, 'editor'), (disabled) => disabled === false, { message: `${label} to be enabled` });
  await page(browser, 'click', label, 'editor');
}
