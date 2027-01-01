// What the Cuaderno checks share: Tidewater with a decision in the notebook and another kept as a root, a revision
// linked to part 1, a note of who knows what and a secret that declares it.
import { launchApp } from './app.mjs';
import { snapshot, makeSpace, removeSpace } from './space.mjs';
import { eventually, openWork, page } from './ui.mjs';

export const WORK = 'tidewater';
export const PART_1 = `${WORK}/branches/ep3-harvest-festival/ch-05-iris/part-1.md`;
export const DECISION = `${WORK}/notebook/decisions/nora-ya-no-cuenta-barcas.md`;
export const LEGACY = `${WORK}/roots/decisions/el-faro-se-apaga.md`;

/** `more` are other trees of the fixtures, such as a second work. */
export const notebookSpace = (more = []) => makeSpace({ additions: [['notebook/tidewater', WORK], ...more] });

/** The author's files: everything but what the app keeps in `.vivarium/`. */
export const authorFiles = (space) => Object.fromEntries(Object.entries(snapshot(space)).filter(([name]) => !name.includes('.vivarium/')));

/** Runs `run` with the space open in the app. */
export async function inNotebook(run, { additions, ...options } = {}) {
  const space = notebookSpace(additions);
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

/** Opens a page of the Cuaderno from the lateral, as the author does («Decisiones», «Revisiones» or «Notas»), and waits for it. */
export async function openNotebook(browser, section = 'Decisiones') {
  await page(browser, 'click', 'Cuaderno', 'navigator');
  await page(browser, 'click', section, 'navigator');
  await eventually(() => pageTitle(browser), (title) => title === section, { message: `the page ${section}` });
  // The page is read once the notebook has loaded: its section is drawn, with its intro. «Notas» draws its page before, over the wait.
  await eventually(() => browser.execute(() => Boolean(document.querySelector('main vv-decisions-page, main vv-revisions-page, main vv-notes-page, main vv-notebook-section'))
    && !document.querySelector('main vv-wait, main vv-notebook-wait')), Boolean, { message: `the entries of ${section}` });
  return mainText(browser);
}

/** The rows of Decisiones or Revisiones, each as the page says it (P16). */
export const rows = (browser) => browser.execute(() => [...document.querySelectorAll('main .rows > .row')].map((row) => row.innerText.replace(/\s+/g, ' ').trim()));

/** What the detail at the right of Decisiones or Revisiones says (E114), or «» while there is none. */
export const detail = (browser) => browser.execute(() => document.querySelector('main .vv-side')?.innerText.replace(/\s+/g, ' ').trim() ?? '');

/** Presses a row, so that its detail comes out at the right (E114: it used to open where it was). */
export function openRow(browser, title) {
  return eventually(() => browser.execute((title) => {
    const head = [...document.querySelectorAll('main .row .head')].find((item) => item.querySelector('b').textContent.trim() === title);
    if (head && head.getAttribute('aria-current') !== 'true') head.click();
    return head?.getAttribute('aria-current') === 'true';
  }, title), Boolean, { message: `the row ${title} open` });
}

/** Opens the form of one entry by its title: the row, then «Editar» in its detail. The form stays where it was when it is already open. */
export async function openEntry(browser, title) {
  const form = () => browser.execute((title) => [...document.querySelectorAll('vv-notebook-entry .entry-title-field')].some((field) => field.value === title), title);
  await eventually(async () => {
    if (await form()) return true;
    await openRow(browser, title);
    await browser.execute(() => [...document.querySelectorAll('main .vv-side ki-button')].find((button) => button.textContent.trim() === 'Editar')?.click());
    return form();
  }, Boolean, { message: `the entry ${title}` });
}

/** Writes a decision in the box at the top of Decisiones; `save` presses «Guardar». */
export async function writeDecision(browser, words, save = true) {
  // Pressed until it opens: the page may still be loading when it is asked for.
  await eventually(() => browser.execute(() => {
    document.querySelector('vv-decision-new .closed')?.click();
    return Boolean(document.querySelector('vv-decision-new textarea'));
  }), Boolean, { message: 'the box of a new decision' });
  await browser.execute((words) => {
    const box = document.querySelector('vv-decision-new textarea');
    box.value = words;
    box.dispatchEvent(new Event('input', { bubbles: true }));
  }, words);
  if (save) await pressWhenReady(browser, 'Guardar');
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
  // The form of an entry can be taller than the window: the author scrolls to its buttons.
  const scroll = () => browser.execute((label) => [...document.querySelectorAll('main ki-button')].find((button) => button.textContent.trim() === label)?.scrollIntoView({ block: 'center' }), label);
  await eventually(async () => {
    await scroll();
    return page(browser, 'isDisabled', label, 'editor');
  }, (disabled) => disabled === false, { message: `${label} to be enabled` });
  await page(browser, 'click', label, 'editor');
}
