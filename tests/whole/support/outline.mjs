// What the Escaleta's view checks (docs-7 to docs-14) share: Tidewater with a published first episode and the outline
// of the fixture "fixtures/outline", the clock, and what the author sees under «La obra, rama a rama» and in the
// links of the outline's text.
import { mkdirSync, rmSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { FIXTURES } from './paths.mjs';
import { at, branchesChangedAt, chooseWork, commitAt, launchAt, NOW } from './resume.mjs';
import { git, makeSpace, snapshot } from './space.mjs';
import { eventually, openWork, page } from './ui.mjs';
import { showText } from './document-views.mjs';

export { NOW };
export const WORK = 'tidewater';
export const OUTLINE = `${WORK}/outline.md`;
export const PART_2 = `${WORK}/branches/ep3-harvest-festival/ch-05-iris/part-2.md`;
export const FIXTURE_OUTLINE = path.join(FIXTURES, 'outline', 'tidewater', 'outline.md');
export const EPISODE_3 = `${WORK}/branches/ep3-harvest-festival/branch.md`;

/** Tidewater with the outline and the first episode of the fixture, committed, whose part 2 was written last. */
export function outlineSpace({ branches = true, extra = {} } = {}) {
  const space = makeSpace({ additions: [['outline/tidewater', WORK]] });
  git(space, 'config', 'user.name', 'Lía Montero');
  git(space, 'config', 'user.email', 'lia@example.invalid');
  if (!branches) rmSync(path.join(space, WORK, 'branches'), { recursive: true, force: true });
  for (const [file, source] of Object.entries(extra)) {
    mkdirSync(path.dirname(path.join(space, WORK, file)), { recursive: true });
    writeFileSync(path.join(space, WORK, file), source);
  }
  if (branches) branchesChangedAt(space, { part1: at(8, 18, 0), part2: at(9, 19, 40) });
  commitAt(space, 'La Escaleta', at(9, 20, 0));
  return space;
}

/** Opens the work, and the Escaleta from the navigator, and waits for the editor to show it. */
export async function openEscaleta(browser) {
  await openWork(browser);
  return chooseEscaleta(browser);
}

/** Opens a work that has no branch, which has no row to wait for, and waits for its navigator. */
export async function openEmptyWork(browser) {
  await chooseWork(browser);
  await eventually(() => page(browser, 'regionExists', 'navigator'), Boolean, { message: 'the navigator of the work' });
}

/** Puts the caret at the end of the last block of the editor, whatever marks and links split its text. */
export const caretAtEnd = (browser) => browser.execute(() => {
  const editor = document.querySelector('main .vv-prose');
  editor.focus();
  const walker = document.createTreeWalker(editor.lastElementChild, NodeFilter.SHOW_TEXT);
  let last = null;
  for (let node = walker.nextNode(); node; node = walker.nextNode()) last = node;
  const range = document.createRange();
  range.setStart(last, last.data.length);
  range.collapse(true);
  getSelection().removeAllRanges();
  getSelection().addRange(range);
});

/** Chooses «Escaleta» in the navigator of the open work. */
export async function chooseEscaleta(browser) {
  await page(browser, 'click', 'Escaleta', 'navigator');
  // P19: the Escaleta opens in its Vista; these checks read its text and its links, which «Texto» shows.
  await showText(browser);
  return eventually(() => page(browser, 'editor'), (editor) => editor.exists && editor.title === 'Escaleta', { message: 'the editor showing «Escaleta»' });
}

/** What the view shows, as plain data: its heading, its sections with their rows, and the empty state. */
export const readOutline = (browser) => browser.execute(() => {
  const root = document.querySelector('vv-outline-structure');
  if (!root || root.hidden || !root.querySelector('.outline')) return null;
  const words = (el, selector) => el.querySelector(selector)?.textContent.replace(/\s+/g, ' ').trim() ?? null;
  const sections = [...root.querySelectorAll('vv-outline-section')].map((el) => ({
    id: el.querySelector('.section')?.getAttribute('data-section') ?? null,
    title: words(el, '.title'),
    kind: words(el, '.head .kind'),
    status: words(el, '.head .state'),
    plan: words(el, '.plan'),
    expanded: el.querySelector('.toggle')?.getAttribute('aria-expanded') ?? null,
    headResume: Boolean(el.querySelector('.head .resume')),
    rows: [...el.querySelectorAll('vv-outline-row')].map((row) => ({
      id: row.querySelector('button')?.getAttribute('data-branch') ?? null,
      label: words(row, '.label'),
      kind: words(row, '.kind'),
      status: words(row, '.state'),
      pointOfView: words(row, '.pov'),
      words: words(row, '.words'),
      resume: row.querySelector('.resume') !== null,
      indent: Number.parseFloat(row.querySelector('.name')?.style.paddingLeft ?? '0'),
    })),
  }));
  return {
    heading: words(root, 'h2'),
    empty: words(root, '.empty'),
    loading: words(root, '[role="status"]:not(.empty)'),
    sections,
    after: Boolean(document.querySelector('main .vv-prose')?.compareDocumentPosition(root) & Node.DOCUMENT_POSITION_FOLLOWING),
  };
});

/** Waits for the view to hold sections (or, with `none`, its empty state). */
export const waitForOutline = (browser, { none = false } = {}) =>
  eventually(() => readOutline(browser), (view) => view && (none ? view.empty : view.sections.length > 0), { timeout: 15_000, message: none ? 'the empty view' : 'the view with its sections' });

/** The links drawn over the outline's text: what each one says and the branch it names. */
export const readLinks = (browser) => browser.execute(() => [...document.querySelectorAll('main .vv-prose a.vv-outline-link')].map((link) => ({
  text: link.textContent,
  target: link.getAttribute('data-outline-target'),
  label: link.getAttribute('data-outline-label'),
  title: link.getAttribute('title'),
  kind: link.getAttribute('data-outline-kind'),
})));

/** Runs `run` with the app on the space, whatever the outcome. */
export async function inOutline(space, run, options = {}) {
  const app = await launchAt(space, NOW, options);
  try {
    return await run(app);
  } finally {
    await app.close();
  }
}

/** The author's files: everything but what the app keeps in `.vivarium/`. */
export const authorFiles = (space) => Object.fromEntries(Object.entries(snapshot(space)).filter(([name]) => !name.includes('.vivarium/')));
