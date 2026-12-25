// What the notice of changes made outside Vivarium (E16, CambiosFuera) is checked with: a work with an outline, roots and several
// chapters, what another program does to its files, and what the author sees of it.
import { mkdirSync, readFileSync, renameSync, rmSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { launchApp } from './app.mjs';
import { PART_2 } from './paths.mjs';
import { git, makeSpace, removeSpace } from './space.mjs';
import { eventually, expandAll, openBranch, openWork, page } from './ui.mjs';

export { PART_2 };
export const PART_3 = 'tidewater/branches/ep3-harvest-festival/ch-05-iris/part-3.md';
export const CHAPTER_6 = 'tidewater/branches/ep3-harvest-festival/ch-06-nora/part-1.md';
export const OUTLINE = 'tidewater/outline.md';
export const root = (name) => `tidewater/roots/characters/${name}.md`;

/** Tidewater with its Escaleta and roots, kept in versions. */
export function outsideSpace() {
  const space = makeSpace({ additions: [['outline-views/tidewater', 'tidewater']] });
  git(space, 'config', 'user.name', 'Lía Montero');
  git(space, 'config', 'user.email', 'lia@example.invalid');
  return space;
}

/** Another program's way of working on a file: a new one put in the place of the old. */
export const outside = {
  write(space, at, text) {
    const file = path.join(space, at);
    mkdirSync(path.dirname(file), { recursive: true });
    writeFileSync(`${file}.other`, text);
    renameSync(`${file}.other`, file);
  },
  replace(space, at, from, to) {
    const text = readFileSync(path.join(space, at), 'utf8');
    if (!text.includes(from)) throw new Error(`${at} does not say «${from}»`);
    outside.write(space, at, text.replace(from, to));
  },
  remove: (space, at) => rmSync(path.join(space, at)),
  move: (space, from, to) => renameSync(path.join(space, from), path.join(space, to)),
};

/** Runs `check` with the work open at part 2 of chapter 5, and `after` once the app is closed: what it is given opens it again. */
export async function withOpenPart(check, { env, before, after, appearance } = {}) {
  const space = outsideSpace();
  let app;
  try {
    before?.(space);
    app = await launchApp(space, { env, appearance });
    const { browser } = app;
    await openWork(browser);
    await expandAll(browser);
    await openBranch(browser, 'Parte (II)', 1);
    await eventually(() => page(browser, 'editor'), (editor) => editor.exists && editor.text.includes('El muelle olía'), { message: 'part 2 of chapter 5' });
    // The first look at the folder is the one every later one is compared with.
    await new Promise((resolve) => setTimeout(resolve, 1500));
    await check({ browser, space, app });
    if (!after) return;
    await app.close();
    app = null;
    await after(async () => {
      app = await launchApp(space, { env });
      await openWork(app.browser);
      return app.browser;
    }, space);
  } finally {
    await app?.close();
    removeSpace(space);
  }
}

/** The notice as the author sees it: its title, the line under it, its rows and its buttons. Null when there is none. */
export const card = (browser) => browser.execute(() => {
  const at = document.querySelector('vv-outside-card .vv-cf');
  if (!at) return null;
  const words = (node) => node.textContent.replace(/\s+/g, ' ').trim();
  return {
    title: words(at.querySelector('.vv-cf-h b')),
    body: words(at.querySelector('.vv-cf-h small')),
    rows: [...at.querySelectorAll('.vv-cf-r')].map((row) => [words(row.querySelector('.name')), words(row.querySelector('ki-button'))]),
    actions: [...at.querySelectorAll('.foot ki-button')].map(words),
  };
});

export const waitForCard = (browser, ok = () => true) => eventually(() => card(browser), (seen) => seen !== null && ok(seen), { timeout: 15_000, message: 'the notice of what changed outside' });

export const press = (browser, label, within = 'vv-outside-card') => browser.execute((wanted, at) => {
  const named = (button) => [button.textContent.replace(/\s+/g, ' ').trim(), button.getAttribute('aria-label'), button.label];
  const button = [...document.querySelectorAll(`${at} ki-button, ${at} ki-icon-button`)].find((one) => named(one).includes(wanted));
  if (!button) throw new Error(`no button «${wanted}» in ${at}`);
  button.click();
}, label, within);

/** The words of the open line: what went, and what came. */
export const passages = (browser, within = 'vv-outside-card') => browser.execute((at) => [...document.querySelectorAll(`${at} vv-outside-passages .vv-cf-d`)].map((passage) => ({
  text: passage.textContent.replace(/\s+/g, ' ').trim(),
  removed: [...passage.querySelectorAll('.vv-del')].map((piece) => piece.textContent),
  added: [...passage.querySelectorAll('.vv-add')].map((piece) => piece.textContent),
})), within);

export const line = (browser) => browser.execute(() => document.querySelector('vv-outside-card .line')?.textContent.trim() ?? null);
