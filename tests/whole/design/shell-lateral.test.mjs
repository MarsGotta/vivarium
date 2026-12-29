// gdd:shell-6 — The modes Raíces and Cuaderno of the sidebar match PropLateral, light and dark, as the boards that open in
// those modes draw it (Raiz and Decisiones). The mode Ramas is compared with the rest of the shell in shell.test.mjs.
import { writeFileSync } from 'node:fs';
import path from 'node:path';
import { launchApp } from '../support/app.mjs';
import { ROOTS } from '../support/roots.mjs';
import { boards } from '../support/same-words.mjs';
import { makeSpace, removeSpace } from '../support/space.mjs';
import { eventually, openWork, page } from '../support/ui.mjs';
import { FILES, WORK } from '../support/work-documents.mjs';

const NAV = 'nav[aria-label="Navegador del árbol"]';
const DRAWN = 'nav[aria-label="Lateral del árbol"]';

/** A tree with its documents and its roots, as the boards draw the sidebar. */
const withRoots = async (appearance, work) => {
  const space = makeSpace({ additions: [['roots', ROOTS]] });
  for (const [file, text] of Object.entries(FILES)) writeFileSync(path.join(space, WORK, file), text);
  const app = await launchApp(space, { appearance });
  try {
    await openWork(app.browser);
    await work({ browser: app.browser });
  } finally {
    await app.close();
    removeSpace(space);
  }
};

/** The mode, and in it the page the board has open, as the author opens it. */
const mode = (name, entry) => async ({ browser }) => {
  await page(browser, 'click', name, 'navigator');
  await eventually(() => page(browser, 'find', entry, 'navigator'), (hits) => hits.length > 0, { message: `the mode ${name}` });
  await page(browser, 'click', entry, 'navigator');
  await eventually(() => browser.execute((at, wanted) => [...document.querySelectorAll(`${at} [aria-current="page"]`)].some((item) => item.textContent.trim().startsWith(wanted)), NAV, entry), Boolean, { message: `${entry} marked` });
};

/** The boards copied here are from before E167: they draw «Vistas» as a heading of Raíces; it is now a line of the Árbol that folds. */
const but = { Vistas: 'a line that folds since E167' };

boards('shell-6 · the modes Raíces and Cuaderno of the sidebar', withRoots, [
  { go: mode('Raíces', 'Nora Vance'), board: 'Raiz', within: NAV, drawnWithin: DRAWN, least: 20, but },
  { go: mode('Cuaderno', 'Decisiones'), board: 'Decisiones', within: NAV, drawnWithin: DRAWN, least: 12, but },
]);
