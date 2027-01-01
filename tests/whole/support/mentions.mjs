import { launchApp } from './app.mjs';
import { PART_2 } from './paths.mjs';
import { openRoot, ROOTS } from './roots.mjs';
import { makeSpace } from './space.mjs';
import { eventually, expandAll, openWork, page } from './ui.mjs';

export const INDEX = 'tidewater/.vivarium/index.sqlite';
export const CHAPTER_6 = 'tidewater/branches/ep3-harvest-festival/ch-06-barca';
export const DISMISSALS = 'tidewater/.vivarium/mention-dismissals.json';

export function mentionSpace() {
  return makeSpace({ additions: [
    ['roots', ROOTS],
    ['mentions/part-2.md', PART_2],
    ['mentions/ch-06-barca', CHAPTER_6],
    ['space-additions/ch-04-low-tide', 'tidewater/branches/ep3-harvest-festival/ch-04-low-tide'],
  ] });
}

export async function openMentionApp(space, options) {
  const app = await launchApp(space, options);
  try {
    await openWork(app.browser);
    await openMentionBranch(app.browser);
    return app;
  } catch (error) {
    await app.close();
    throw error;
  }
}

async function selectTab(browser, value, label) {
  await browser.execute((value) => {
    document.querySelector(`vv-navigator ki-tab[value="${value}"]`)?.scrollIntoView({ block: 'nearest' });
  }, value);
  await page(browser, 'click', label, 'navigator');
}

export async function openMentionBranch(browser, label = 'Parte (II)', chapter = 'Capítulo 5') {
  await selectTab(browser, 'ramas', 'Ramas');
  await eventually(async () => {
    await expandAll(browser);
    return page(browser, 'clickRowInside', chapter, label);
  }, Boolean, { message: `«${label}» in ${chapter}` });
  return eventually(() => page(browser, 'editor'), (editor) => editor.exists && editor.title === label, { message: `the editor showing «${label}»` });
}

export function marks(browser) {
  return browser.execute(() => [...document.querySelectorAll('.tiptap .vv-mention')].map((element) => element.textContent));
}

export function useMark(browser, text, action) {
  return browser.execute((expected, action) => {
    const mark = [...document.querySelectorAll('.tiptap .vv-mention')].find((item) => item.textContent === expected);
    if (!mark) throw new Error(`No mention for ${expected}`);
    const box = mark.getBoundingClientRect();
    mark.dispatchEvent(new MouseEvent(action, { bubbles: true, cancelable: true, clientX: box.left + 1, clientY: box.top + 1 }));
  }, text, action);
}

export async function showMentions(browser, root) {
  await selectTab(browser, 'raices', 'Raíces');
  await openRoot(browser, root);
  return eventually(() => browser.execute(() => {
    const section = document.querySelector('.root-mentions');
    return section && {
      summary: section.querySelector('.mention-summary')?.textContent.trim(),
      rows: [...section.querySelectorAll('a')].map((row) => row.textContent.trim()),
    };
  }), (section) => Boolean(section?.summary), { message: 'the root mentions section' });
}
