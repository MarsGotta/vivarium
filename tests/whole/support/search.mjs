// What the search checks share: Tidewater with «barca» said once in each place the search looks in (two parts, a root, the
// outline, a decision, a revision, a note and a conversation), and the page as the author reads and drives it.
import { mkdirSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { launchApp } from './app.mjs';
import { git, makeSpace, removeSpace } from './space.mjs';
import { eventually, openWork } from './ui.mjs';

export const WORK = 'tidewater';
export const CHAPTER = `${WORK}/branches/ep3-harvest-festival/ch-05-iris`;
export const PART_1 = `${CHAPTER}/part-1.md`;
export const PART_2 = `${CHAPTER}/part-2.md`;
export const TALK = '0f9a0000-0000-4000-8000-000000000001';

const part = (order, status, body) => `---\ntype: Branch\nx-vivarium-level: part\nstatus: ${status}\nx-vivarium-order: ${order}\n---\n\n${body}\n`;
const front = (lines, body) => `---\n${lines.join('\n')}\n---\n\n${body}\n`;

const FILES = {
  [PART_1]: part(1, 'stable', 'Iris dejó el farol junto a la verja y no lo apagó.\n\nNora la esperaba en la cocina. La barca de Theo seguía fuera. Nadie había salido a por ella.\n\n—Llegas tarde —dijo sin volverse.'),
  [PART_2]: part(2, 'draft', 'El muelle olía a sal y a gasóleo frío de la noche.\n\nIris caminaba delante, sin mirar atrás. Nora contaba cada barca amarrada como quien cuenta deudas. Al final del muelle se paró.\n\n—Falta una —dijo Iris.'),
  [`${WORK}/roots/objects/amarre.md`]: front(['type: Object', 'title: Amarre de Nora', 'status: stable', 'description: Un noray viejo donde nadie deja la barca.'], 'La barca de Lena hace agua desde el invierno.'),
  [`${WORK}/outline.md`]: front(['type: Outline'], '# Escaleta\n\n## Episodio 3 · La fiesta\n\n**5 (I).** Junto al faro, la barca espera.'),
  [`${WORK}/notebook/decisions/barca.md`]: front(['type: Decision', 'title: La barca cambia de dueña', 'x-vivarium-date: "2026-12-13"', 'x-vivarium-decision: La barca cambia de dueña.'], 'Afecta al capítulo 5.'),
  [`${WORK}/notebook/revisions/orden.md`]: front(['type: Revision', 'title: El orden de la mañana', 'x-vivarium-date: "2026-12-10"', 'x-vivarium-before: La barca salía primero.', 'x-vivarium-after: Nora sale primero.'], 'Se entiende mejor así.'),
  [`${WORK}/notebook/notes/nombres.md`]: front(['type: Note', 'title: Nombres posibles de la barca', 'x-vivarium-date: "2026-12-12"'], 'Que no suenen a santo.'),
  [`${WORK}/.vivarium/conversations/${TALK}.json`]: JSON.stringify({
    version: 1, id: TALK, title: 'Dudas sobre Theo', updatedAt: '2026-12-25T09:00:00+01:00',
    turns: [{ id: 't1', quote: null, question: '¿Qué puede callar Theo?', model: 'claude', reading: [], answer: 'Que mire la barca sin hablar. Eso basta.', stage: 'done', resetAt: null, proposals: [], branchProposals: [] }],
  }),
};

function put(space, name, text) {
  const file = path.join(space, name);
  mkdirSync(path.dirname(file), { recursive: true });
  writeFileSync(file, text);
}

/** `extra` are more files, or the same ones written otherwise: `[path in the space]: text`. `additions` are more trees. */
export function searchSpace(extra = {}, additions = []) {
  const space = makeSpace({ additions });
  for (const [name, text] of Object.entries({ ...FILES, ...extra })) put(space, name, text);
  git(space, 'add', '-A');
  git(space, 'commit', '-q', '-m', 'Search space');
  return space;
}

/** Enough paragraphs with «faro» for its place to fold: 62 in the parts of two chapters. */
export function manyParts() {
  const lines = (count, chapter) => Array.from({ length: count }, (_, at) => `El faro de la noche ${at + 1} del capítulo ${chapter} siguió encendido.`).join('\n\n');
  return {
    [PART_1]: part(1, 'stable', lines(55, 'cinco')),
    [PART_2]: part(2, 'draft', lines(7, 'cinco, otra vez')),
  };
}

/** Runs `run` with `tree` of the space open in the app. */
export async function inSearch(run, { files, additions, tree, ...options } = {}) {
  const space = searchSpace(files, additions);
  let app;
  try {
    app = await launchApp(space, options);
    await openWork(app.browser, tree);
    return await run({ app, browser: app.browser, space });
  } finally {
    try {
      await app?.close();
    } finally {
      removeSpace(space);
    }
  }
}

/** Run in the page: from now on the engine's answer to a search comes `ms` later, as with a long work. */
export function slowSearch(ms) {
  const real = window.fetch.bind(window);
  window.fetch = (url, ...rest) => (String(url).endsWith('search_work')
    ? new Promise((resolve) => setTimeout(resolve, ms)).then(() => real(url, ...rest))
    : real(url, ...rest));
}

/** A key pressed where the keyboard is, as the window hears it. */
export const key = (browser, name, more = {}) => browser.execute((name, more) => {
  const target = document.activeElement ?? document.body;
  target.dispatchEvent(new KeyboardEvent('keydown', { key: name, bubbles: true, cancelable: true, ...more }));
}, name, more);

export const searchKey = (browser) => key(browser, 'f', { metaKey: true, shiftKey: true });

/** Writes in the field, as typing leaves it. */
export async function write(browser, words) {
  await eventually(() => browser.execute((words) => {
    const field = document.querySelector('vv-search-page .vv-find input');
    if (!field) return false;
    field.focus();
    field.value = words;
    field.dispatchEvent(new Event('input', { bubbles: true }));
    return true;
  }, words), Boolean, { message: 'the field of the search' });
}

/** What the page shows now. */
export const shown = (browser) => browser.execute(() => {
  const page = document.querySelector('vv-search-page');
  if (!page) return null;
  const clean = (element) => element?.innerText.replace(/\s+/g, ' ').trim() ?? '';
  const field = page.querySelector('.vv-find input');
  return {
    field: field.value,
    selected: field.value.slice(field.selectionStart, field.selectionEnd),
    focused: document.activeElement === field,
    chips: [...page.querySelectorAll('.chips .vv-chip')].map((chip) => clean(chip)),
    filter: clean(page.querySelector('.chips .vv-chip[aria-pressed="true"]')),
    rows: [...page.querySelectorAll('[data-result]')].map((row) => clean(row)),
    chosen: clean(page.querySelector('[data-result][data-on]')),
    groups: [...page.querySelectorAll('[data-group]')].map((group) => `${group.getAttribute('aria-expanded') === 'true' ? '-' : '+'} ${clean(group)}`),
    detail: clean(page.querySelector('vv-search-detail .vv-side')),
    text: clean(page.querySelector('main')),
  };
});

export const until = (browser, ok, message) => eventually(() => shown(browser), (now) => now !== null && ok(now), { message, timeout: 10_000 });

/** Opens the page with ⇧⌘F and searches `words`. */
export async function searchFor(browser, words) {
  await searchKey(browser);
  await write(browser, words);
  await key(browser, 'Enter');
  return until(browser, (now) => now.field === words && (now.rows.length > 0 || now.groups.length > 0), `the results of «${words}»`);
}

/** Presses the first element matching `selector` whose words are `text`; «» takes the first. */
export const press = (browser, selector, text = '', times = 'click') => eventually(() => browser.execute((selector, text, times) => {
  const found = [...document.querySelectorAll(selector)].find((element) => element.textContent.replace(/\s+/g, ' ').includes(text) && element.getClientRects().length);
  if (!found) return false;
  found.dispatchEvent(new MouseEvent(times, { bubbles: true, cancelable: true, composed: true }));
  return true;
}, selector, text, times), Boolean, { message: `«${text}» at ${selector}`, timeout: 8000 });

export const row = (browser, text, times) => press(browser, 'vv-search-page [data-result]', text, times);

/** The words marked over the place and on screen, as the browser highlights them or as a field has them painted. */
export const marked = (browser) => browser.execute(() => [
  ...[...(CSS.highlights.get('vv-search') ?? [])].filter((range) => range.getClientRects().length > 0).map((range) => range.toString()),
  ...[...document.querySelectorAll('[data-search-mark] mark')].map((mark) => mark.textContent),
]);

export const strip = (browser) => browser.execute(() => document.querySelector('vv-search-strip .vv-back')?.innerText.replace(/\s+/g, ' ').trim() ?? '');

export const crumbs = (browser) => browser.execute(() => document.querySelector('header .trail')?.innerText.replace(/\s+/g, ' ').trim() ?? '');
