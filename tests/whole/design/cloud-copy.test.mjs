// gdd:E120, E124 — «Copia en la nube» reads as Copia.dc.html draws it, and the question of two versions as its cell of
// CopiaEstados.dc.html, in light and dark.
import { readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { launchApp } from '../support/app.mjs';
import { bareCopy, bring, connect, openPage, PART, says, send } from '../support/cloud.mjs';
import { click } from '../support/new-tree.mjs';
import { boards } from '../support/same-words.mjs';
import { makeSpace, removeSpace } from '../support/space.mjs';

const FIRST = 'El muelle olía a sal y a gasóleo frío de la noche.';
const change = (space, from, to) => writeFileSync(path.join(space, PART), readFileSync(path.join(space, PART), 'utf8').replace(from, to));

/** The cleanups a test registers, run when its appearance is done. */
function cleanups() {
  const after = [];
  return { t: { after: (run) => after.push(run) }, run: async () => { for (const each of after) await each(); } };
}

const connected = async (appearance, work) => {
  const { t, run } = cleanups();
  try {
    const copy = bareCopy(t);
    const space = makeSpace();
    t.after(() => removeSpace(space));
    const mac = await launchApp(space, { appearance, env: { VIVARIUM_DEBUG_DEVICE: 'Mac' } });
    t.after(() => mac.close());
    await openPage(mac.browser);
    await connect(mac.browser, copy);
    await says(mac.browser, 'Al día');
    await work({ t, copy, browser: mac.browser, space, appearance });
  } finally {
    await run();
  }
};

/** The cells draw their words a size smaller than the window does, and say nothing of the surface. */
const CELL = ['size', 'surface'];

boards('E120, E124 · Copia en la nube', connected, [
  { board: 'Copia', within: 'vv-cloud-page', least: 5 },
  { go: async ({ t, copy, browser, space }) => {
    const phone = await bring(t, copy);
    await openPage(phone.browser);
    // The phone's goes up first, and then the Mac changes it: the Mac is the one that finds both.
    change(phone.space, FIRST, 'El muelle olía a brea.');
    await send(phone, copy);
    change(space, FIRST, 'El muelle olía a lluvia.');
    await click(browser, 'Poner al día');
    await says(browser, 'Hay dos versiones de un pasaje');
  }, board: 'CopiaEstados', cell: 'Dos versiones del mismo pasaje', within: 'vv-cloud-questions', ignoring: CELL, least: 3 },
]);
