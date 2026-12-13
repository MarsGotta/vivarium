import { mkdirSync, utimesSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { launchApp } from './app.mjs';
import { git, makeSpace, removeSpace } from './space.mjs';
import { eventually, openWork, page } from './ui.mjs';

const episode = 'tidewater/branches/ep3-harvest-festival';

export async function inMaps(run, options, extra = () => {}) {
  const space = makeSpace();
  let app;
  try {
    seedMaps(space);
    extra(space);
    git(space, 'add', '-A');
    git(space, 'commit', '-q', '-m', 'Seed map roots and appearances');
    app = await launchApp(space, options);
    await openWork(app.browser);
    return await run(app.browser, space);
  } finally {
    try {
      await app?.close();
    } finally {
      removeSpace(space);
    }
  }
}

function seedMaps(space) {
  const files = {
    'roots/characters/nora.md': 'type: Character\ntitle: Nora Vance\nx-vivarium-alias: [Nora]',
    'roots/characters/iris.md': 'type: Character\ntitle: Iris',
    'roots/characters/theo.md': 'type: Character\ntitle: Theo',
    'roots/secrets/letters.md': 'type: Secret\ntitle: Las cartas\nx-vivarium-known-by:\n  - {who: ../characters/iris.md, since: always}\n  - {who: ../characters/nora.md, since: ../../branches/ep3-harvest-festival/ch-03/part-1.md}\n  - {who: ../characters/theo.md, since: ../../branches/ep3-harvest-festival/ch-05-iris/part-2.md}',
    'roots/secrets/deal.md': 'type: Secret\ntitle: El trato\nx-vivarium-known-by: [{who: ../characters/theo.md, since: always}]',
    'roots/objects/bell.md': 'type: Object\ntitle: La campana\nx-vivarium-owner: ../characters/iris.md',
    'roots/places/house.md': 'type: Place\ntitle: Casa de Nora\nx-vivarium-visitors: ../characters/nora.md',
    'roots/relationships/allies.md': 'type: Relationship\ntitle: Alianza\nx-vivarium-between: [../characters/nora.md, ../characters/theo.md]\nx-vivarium-label: allies',
    'roots/relationships/tide.md': 'type: Relationship\ntitle: La marea\nx-vivarium-between: [../characters/nora.md, ../characters/iris.md]\nx-vivarium-label: la marea entre ellas',
  };
  for (const [file, header] of Object.entries(files)) write(space, `tidewater/${file}`, header);
  write(space, `${episode}/branch.md`, 'type: Branch\nx-vivarium-level: episode\nx-vivarium-order: 3\nx-vivarium-number: 3', 'El pueblo prepara la fiesta de la cosecha.');
  for (const order of [2, 3]) {
    const folder = `${episode}/ch-0${order}`;
    write(space, `${folder}/branch.md`, `type: Branch\nx-vivarium-level: chapter\nx-vivarium-order: ${order}\nx-vivarium-number: ${order}`);
    write(space, `${folder}/part-1.md`, 'type: Branch\nx-vivarium-level: part\nx-vivarium-order: 1\nstatus: stable', 'Nora e Iris guardaron Las cartas.');
  }
  write(space, `${episode}/ch-05-iris/branch.md`, 'type: Branch\nx-vivarium-level: chapter\nx-vivarium-order: 5\nx-vivarium-number: 5', 'Nora, Iris y Theo oyeron La campana. Después encontraron Las cartas.');
  // The work opens where the author left off: the last part she wrote, in chapter 5.
  const later = new Date(Date.now() + 60_000);
  utimesSync(path.join(space, episode, 'ch-05-iris/part-2.md'), later, later);
}

export function write(space, relative, header, body = '') {
  const file = path.join(space, relative);
  mkdirSync(path.dirname(file), { recursive: true });
  writeFileSync(file, `---\n${header}\n---\n\n${body}\n`);
}

export async function openMap(browser) {
  await page(browser, 'click', 'Mapa', 'titleBar');
  await eventually(() => nodes(browser), (names) => names.includes('Nora Vance'), { message: 'the general map nodes' });
}

export function nodes(browser) {
  return browser.execute(() => [...document.querySelectorAll('vv-map .vv-node button')].map((node) => node.textContent.trim()).sort());
}

/** Opens the chapter picker (a press on its trigger) and presses the row called `chapter`. */
export async function selectChapter(browser, chapter, parent = null) {
  await browser.execute(() => document.querySelector('vv-map-picker button').click());
  await eventually(() => browser.execute((chapter, parent) => {
    const menu = document.querySelector('vv-map-picker ki-menu');
    if (!menu?.open) return false;
    const groups = [...menu.querySelectorAll('ki-menu-group')].filter((group) => parent === null || group.label === parent);
    const row = groups.flatMap((group) => [...group.querySelectorAll('ki-menu-item')]).find((item) => item.textContent.trim() === chapter);
    row?.shadowRoot.querySelector('[part~=item]').click();
    return Boolean(row);
  }, chapter, parent), Boolean, { message: `the picker row ${chapter}` });
  await eventually(() => page(browser, 'shownText', 'titleBar'), (title) => title.includes(chapter), { message: `the ${chapter} map` });
  await eventually(() => browser.execute(() => Boolean(document.querySelector('vv-map .graph'))), Boolean, { message: 'the chapter graph to render' });
}
