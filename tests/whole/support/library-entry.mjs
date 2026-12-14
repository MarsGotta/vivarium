// What the library's own cards and lists say, read inside the app's page, and the spaces the library scenarios start from.
import { mkdirSync, mkdtempSync, realpathSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { git, makeSpace } from './space.mjs';
import { eventually, page } from './ui.mjs';

export const VERSIONS_BODY = 'Esta carpeta aún no guarda versiones. Vivarium creará un repositorio git dentro para poder volver atrás. No sube nada a internet.';
export const GUIDE = 'practice/narrative-guide.md';

/** A prepared space with no repository, so the library has something to ask. */
export function unversionedSpace() {
  return makeSpace({ gitRepo: false });
}

/** A space with no repository inside a folder that is one, so a repository cannot be made in it. */
export function spaceInsideRepository() {
  const outer = realpathSync(mkdtempSync(path.join(tmpdir(), 'vivarium-outer-')));
  git(outer, 'init', '-q', '-b', 'main');
  const space = makeSpace({ gitRepo: false, root: outer });
  return { outer, space };
}

export function writeGuide(space, text) {
  mkdirSync(path.join(space, 'practice'), { recursive: true });
  writeFileSync(path.join(space, GUIDE), text);
}

export const NOW_GUIDE = '---\ntype: Reference\ntitle: "Guía de práctica"\n---\n\n# Guía de práctica\n\nEl oficio, poco a poco.\n\n## Ahora\n\nsubtexto en el diálogo\n\n## Después\n\nEl ritmo de las escenas largas.\n';

export function removeAll(...folders) {
  for (const folder of folders) rmSync(folder, { recursive: true, force: true });
}

/** The question about versions as the author reads it: its title, body and buttons, or null when the library asks nothing. */
export function versionsCard(browser) {
  return browser.execute(() => {
    const card = document.querySelector('vv-library .versions');
    if (!card) return null;
    const text = (node) => node.textContent.replace(/\s+/g, ' ').trim();
    return {
      title: text(card.querySelector('.versions-title')),
      body: [...card.querySelectorAll('.versions-body')].map(text).join(' '),
      buttons: [...card.querySelectorAll('ki-button')].map((button) => text(button)),
    };
  });
}

/** The «Próxima entrega prevista» line of the card of the tree in progress: what it says and how it looks, or null when it has none. */
export function deliveryLine(browser) {
  return browser.execute(() => {
    const line = document.querySelector('vv-library vv-tree-card .featured .vv-work-foot .delivery');
    if (!line) return null;
    const css = getComputedStyle(line);
    return { text: line.textContent.replace(/\s+/g, ' ').trim(), look: [css.color, css.fontSize, css.fontWeight, css.fontFamily].join('|') };
  });
}

export async function waitForVersionsCard(browser) {
  return eventually(() => versionsCard(browser), Boolean, { timeout: 30_000, message: 'the question about versions' });
}

export const absent = (browser, text, scope = 'library') => page(browser, 'find', text, scope);
