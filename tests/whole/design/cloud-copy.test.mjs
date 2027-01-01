// gdd:E120, E121, E124, E126, E129 — «Copia en la nube» and the detail of a change read as Copia.dc.html draws them, and what the copy
// says at its side, in the bar and over the text as their cells of CopiaEstados.dc.html, in light and dark.
import { mkdirSync, readFileSync, truncateSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { launchApp } from '../support/app.mjs';
import { bareCopy, bring, cleanups, connect, folderFor, openPage, PART, says, send, twoDevices } from '../support/cloud.mjs';
import { click } from '../support/new-tree.mjs';
import { boards } from '../support/same-words.mjs';
import { git, makeSpace, removeSpace } from '../support/space.mjs';
import { eventually, openBranch, openWork } from '../support/ui.mjs';
import { slow } from '../support/waits.mjs';

const FIRST = 'El muelle olía a sal y a gasóleo frío de la noche.';
const change = (space, from, to, file = PART) => writeFileSync(path.join(space, file), readFileSync(path.join(space, file), 'utf8').replace(from, to));
const put = (space, file, text) => {
  mkdirSync(path.dirname(path.join(space, file)), { recursive: true });
  writeFileSync(path.join(space, file), text);
};

const ROOT = 'tidewater/roots/characters/nora.md';
const PIER = 'tidewater/notebook/notes/el-muelle.md';
const BOAT = 'relatos/branches/la-barca.md';

/** What the changes of the board are made on: a root with a datum of its own, a note, and a tree whose texts have no other name. */
function beforeTheChanges(space) {
  change(space, /$/, '\n—Aún no ha llegado.\n');
  put(space, ROOT, '---\ntype: Character\ntitle: Nora\nx-vivarium-properties:\n  - name: Barca\n    holds: text\n    values:\n      - value: roja\n---\n\nLa nieta de la farera.\n');
  put(space, PIER, '---\ntype: Note\ntitle: El muelle, de noche\n---\n\nEl faro se apaga de que llegue la barca.\n');
  put(space, 'relatos/index.md', '---\nokf_version: "0.3"\ntitle: Relatos\nx-vivarium-kit: free\nx-vivarium-form: together\n---\n');
  put(space, BOAT, '---\ntype: Branch\nx-vivarium-level: texto\ntitle: La barca\nstatus: draft\nx-vivarium-order: 1\n---\n\nLa barca siguió amarrada toda la mañana.\n');
  put(space, 'tidewater/media/harbour.mp4', '');
  truncateSync(path.join(space, 'tidewater/media/harbour.mp4'), 101 * 1024 * 1024);
}

/** The changes Copia.dc.html opens one by one. */
function theChanges(space) {
  change(space, /$/, '\nSe quedaron mirando el faro, *que volvía a girar* sobre el puerto.\n\n—Cuando baje la marea.\n');
  change(space, 'roja', 'verde', ROOT);
  change(space, 'apaga de', 'apaga antes de', PIER);
  change(space, ' toda la mañana', '', BOAT);
  put(space, 'tidewater/notebook/notes/la-puerta.md', '---\ntype: Note\ntitle: Que Nora no abra la puerta\n---\n\nQue llamen dos veces y ella siga sentada.\n');
  put(space, 'tidewater/notebook/decisions/el-faro.md', '---\ntype: Decision\ntitle: El faro sigue apagado hasta que Iris vuelve.\nx-vivarium-decided-on: "2026-12-12"\nx-vivarium-decision: El faro sigue apagado hasta que Iris vuelve.\n---\n');
}

const connected = async (appearance, work) => {
  const { t, run } = cleanups();
  try {
    const copy = bareCopy(t);
    const space = makeSpace();
    t.after(() => removeSpace(space));
    beforeTheChanges(space);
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

/** Presses the change whose row says all these words, once the list has it. */
const opens = (...said) => async ({ browser }) => {
  await eventually(() => browser.execute((said) => {
    const row = [...document.querySelectorAll('vv-cloud-changes .row')].find((one) => said.every((words) => one.textContent.includes(words)));
    row?.click();
    return row?.getAttribute('aria-current') === 'true';
  }, said), Boolean, { message: `the change «${said.join(' · ')}» open` });
};

/** A change the board draws open: what it says and the button that goes to it. */
const detail = (k, go, least, ...must) => ({ go, board: 'Copia', state: { k }, within: 'vv-cloud-detail aside', drawnWithin: '.cn-d', least, must });

/** What the words of the page say nothing about: what stands how far from what. */
const page = {
  app: { space: '.crumb-home', slash: '.crumb-separator', here: '.crumb-here', card: 'vv-cloud-state .state', catchUp: 'vv-cloud-state .state > ki-button', more: '#cloud-more' },
  drawn: { space: 'header > span:nth-of-type(1)', slash: 'header > span:nth-of-type(2)', here: 'header > span:nth-of-type(3)', card: '.cn-s', catchUp: '.cn-s > ki-button', more: '.cn-s ki-icon-button' },
  read: ({ space, slash, here, card, catchUp, more }, { box, words }) => ({
    'from the space to the «/»': words(slash).left - words(space).right,
    'from the «/» to the page': words(here).left - words(slash).right,
    'from «Poner al día» to «⋯»': box(more).left - box(catchUp).right,
    'from «⋯» to the edge of the card': box(card).right - box(more).right,
  }),
};

/** «Mostrar en el Finder» in a row of its own, under the words of its file. */
const leftOut = {
  app: { card: 'vv-cloud-state .state:has(> ki-icon[name="file-x"])', said: '.state:has(> ki-icon[name="file-x"]) > .said', show: '.state:has(> ki-icon[name="file-x"]) ki-button' },
  drawn: { card: '.cn-s', said: '.cn-s > div', show: '.cn-s ki-button' },
  read: ({ card, said, show }, { box }) => ({
    'the button starts where the words do': box(show).left - box(said).left,
    'under them': box(show).top - box(said).bottom,
    'to the foot of the card': box(card).bottom - box(show).bottom,
  }),
};

boards('E120, E124, E126, E129 · Copia en la nube', connected, [
  { board: 'Copia', within: 'vv-cloud-page', least: 5, measures: page },
  { board: 'CopiaEstados', cell: 'Un archivo que no cabe', within: 'vv-cloud-state', ignoring: CELL, least: 2, must: ['Mostrar en el Finder'], measures: leftOut },
  { go: async ({ browser, copy, space }) => { theChanges(space); await send({ browser, space }, copy); } },
  detail('a', opens('Tidewater · 2 párrafos nuevos'), 6, '—Aún no ha llegado.', 'Se quedaron mirando el faro, que volvía a girar sobre el puerto.', 'Abrir la parte'),
  detail('b', opens('Nora', 'cambia un dato'), 5, 'Barca:', 'Abrir la raíz'),
  detail('c', opens('Que Nora no abra la puerta'), 4, 'Abrir la nota'),
  detail('d', opens('El muelle, de noche'), 5, 'El faro se apaga', 'Abrir la nota'),
  detail('e', opens('La barca'), 4, 'La barca siguió amarrada', 'Abrir el texto'),
  detail('f', opens('Decisiones'), 4, 'Abrir Decisiones'),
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

/** With a part open, which is where what comes from another device is told over the text and the bar says how the copy is. */
const writing = async (appearance, work) => {
  const { t, run } = cleanups();
  try {
    const { copy, mac, phone } = await twoDevices(t, { appearance });
    await click(mac.browser, path.basename(mac.space));
    await openWork(mac.browser);
    await openBranch(mac.browser, 'Parte (II)');
    await work({ copy, browser: mac.browser, phone });
  } finally {
    await run();
  }
};

const catchUp = (browser) => browser.execute(() => window.__TAURI_INTERNALS__.invoke('catch_up_cloud'));

const arrives = async ({ copy, browser, phone }) => {
  change(phone.space, FIRST, 'El muelle olía a brea.');
  await send(phone, copy);
  // The notice goes by itself in eight seconds, which drawing its board can take: here it stays for a minute.
  await browser.execute(() => {
    const wait = window.setTimeout;
    window.setTimeout = (run, ms, ...more) => wait(run, ms === 8000 ? 60_000 : ms, ...more);
  });
  await catchUp(browser);
  await says(browser, 'Esta parte ha cambiado en tu iPhone');
};

const notice = {
  app: { card: 'section', words: '.said', close: 'ki-icon-button' },
  drawn: { card: '.cf', words: '.cf > div > div', close: '.cf ki-icon-button' },
  read: ({ card, words, close }, { box }) => ({
    'from the edge to the words': box(words).left - box(card).left,
    'over the words': box(words).top - box(card).top,
    'from the words to the ×': box(close).left - box(words).right,
    'from the × to the edge': box(card).right - box(close).right,
  }),
};

const gone = async ({ copy, browser }) => {
  git(copy, 'update-ref', '-d', 'refs/heads/main');
  await catchUp(browser);
  await says(browser, 'Copia: revisar');
};

const barItem = {
  app: { dot: 'ki-status', icon: 'ki-icon', item: 'ki-button' },
  drawn: { dot: 'span:has(> ki-icon[name="cloud-alert"]) > span', icon: 'ki-icon[name="cloud-alert"]', item: 'span:has(> ki-icon[name="cloud-alert"])' },
  read: ({ dot, icon, item }, { box, words }) => ({
    'the icon': box(icon).width,
    'from the dot to the icon': box(icon).left - box(dot).right,
    'from the icon to the words': words(item).left - box(icon).right,
  }),
};

boards('E120, E121 · what the copy says while she writes', writing, [
  { go: arrives, board: 'CopiaEstados', cell: 'Cambió la parte que tienes abierta', within: 'vv-cloud-arrived', ignoring: CELL, least: 2, measures: notice },
  { go: gone, board: 'CopiaEstados', cell: 'Abajo, junto a «Guardado»', within: 'vv-cloud-bar-button', ignoring: [...CELL, 'weight'], least: 1, measures: barItem },
]);

/** A space where nothing has been written: its only version holds the file that makes it one. */
const nothingYet = async (appearance, work) => {
  const { t, run } = cleanups();
  try {
    const space = folderFor(t, 'nothing');
    put(space, 'vivarium.yml', 'vivarium: 1\nkind: author-space\n');
    git(space, 'init', '-q', '-b', 'main');
    git(space, 'add', '-A');
    git(space, 'commit', '-q', '-m', 'Prepared space');
    const app = await launchApp(space, { appearance, env: { VIVARIUM_DEBUG_DEVICE: 'Mac' } });
    t.after(() => app.close());
    await slow(app.browser, 'cloud_changes', 12_000);
    await openPage(app.browser);
    await work({ browser: app.browser });
  } finally {
    await run();
  }
};

/** The gaps in the place of the list: how wide each is in its column, how high, and how far from the one over it. */
const waiting = {
  app: { list: 'vv-skeleton' },
  drawn: { list: '.gi-f' },
  read: ({ list }, { box }) => {
    const gaps = [...list.querySelectorAll('.vv-sk')];
    const wide = box(gaps[0].parentElement).width;
    return {
      gaps: gaps.map((gap) => `${Math.round((100 * box(gap).width) / wide)} % by ${Math.round(box(gap).height)}`).join(', '),
      apart: gaps.slice(1).map((gap, at) => Math.round(box(gap).top - box(gaps[at]).bottom)).join(', '),
    };
  },
};

const none = {
  app: { list: 'vv-cloud-changes', icon: '.none > ki-icon', title: '.none > b', why: '.none > p' },
  drawn: { list: '.gi-f', icon: 'ki-icon[name="history"]', title: 'b', why: 'b + span' },
  read: ({ list, icon, title, why }, { box, css }) => ({
    'the icon': box(icon).width, 'its ink': css(icon, 'color'),
    'in the middle': (box(why).left + box(why).right) / 2 - (box(list).left + box(list).right) / 2,
    'from the icon to the title': box(title).top - box(icon).bottom,
    'from the title to the words': box(why).top - box(title).bottom,
    'the size of the title': css(title, 'fontSize'),
  }),
};

boards('E126 · the list of the changes, on its way and with nothing yet', nothingYet, [
  { board: 'CopiaEstados', cell: 'Cargando', within: 'vv-cloud-page', least: 0, measures: waiting },
  { go: ({ browser }) => says(browser, 'Todavía no hay cambios'), board: 'CopiaEstados', cell: 'Sin cambios todavía', within: 'vv-cloud-page', least: 2, measures: none },
]);
