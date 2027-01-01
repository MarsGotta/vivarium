import { mkdirSync, readFileSync, utimesSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { launchApp } from './app.mjs';
import { git, makeSpace, removeSpace } from './space.mjs';
import { eventually, openWork, page, openView } from './ui.mjs';
import { pointOver } from './views.mjs';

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

/** Makes the root `name` tell chapter 5, the one the work opens in. */
export function tellChapter(space, name) {
  const file = path.join(space, episode, 'ch-05-iris/branch.md');
  writeFileSync(file, readFileSync(file, 'utf8').replace(/\n---\n/, `\nx-vivarium-point-of-view: "/roots/characters/${name}.md"\n---\n`));
}

export function write(space, relative, header, body = '') {
  const file = path.join(space, relative);
  mkdirSync(path.dirname(file), { recursive: true });
  writeFileSync(file, `---\n${header}\n---\n\n${body}\n`);
}

/** Opens the map and draws everything («Todo»): the views that look around one root or one chapter have their own helpers. */
export async function openMap(browser) {
  await openAroundMap(browser);
  await page(browser, 'click', 'Todo', 'editor');
  await eventually(() => browser.execute(() => document.querySelector('vv-map-controls .vv-seg .chosen')?.textContent.trim()), (pressed) => pressed === 'Todo', { message: 'the whole map' });
  await eventually(() => nodes(browser), (names) => names.includes('Nora Vance'), { message: 'the general map nodes' });
}

/** Opens the map as it opens by itself: around a root. */
export async function openAroundMap(browser) {
  await openView(browser, 'Mapa');
  await eventually(() => nodes(browser), (names) => names.includes('Nora Vance'), { message: 'the nodes around a root' });
}

/** Rests the pointer on a root until the panel shows its detail. */
export async function showDetail(browser, name) {
  await pointOver(browser, 'vv-map .vv-node button', name);
  await eventually(() => browser.execute(() => document.querySelector('vv-map-detail .root-title')?.textContent.trim() ?? null), (shown) => shown === name, { message: `the detail of ${name}` });
}

/** The map of the chapter the author is in («Un capítulo»). */
export async function openChapterMap(browser) {
  await page(browser, 'click', 'Un capítulo', 'editor');
  await eventually(() => browser.execute(() => Boolean(document.querySelector('vv-map-picker'))), Boolean, { message: 'the chapter picker' });
}

/** Presses the chip of a type of root; one the toolbar keeps in «N más» is chosen in that menu. */
export async function toggleType(browser, name) {
  const pressed = await browser.execute((name) => {
    const chip = [...document.querySelectorAll('vv-map-controls .chips button.vv-chip')].find((item) => item.textContent.trim() === name);
    chip?.click();
    return Boolean(chip);
  }, name);
  if (pressed) return;
  await browser.execute(() => document.querySelector('#map-more-types').click());
  await eventually(() => browser.execute((name) => {
    const menu = document.querySelector('vv-map-controls ki-menu');
    const item = [...(menu?.querySelectorAll('ki-menu-item') ?? [])].find((row) => row.textContent.trim() === name);
    item?.shadowRoot.querySelector('[part~=item]').click();
    return Boolean(item);
  }, name), Boolean, { message: `the type ${name} in the menu of more types` });
}

/** The chapter the map draws, as its chip in the toolbar says it: «Episodio 3 · Capítulo 2». */
export function chosenChapter(browser) {
  return browser.execute(() => document.querySelector('vv-map vv-map-picker button')?.textContent.trim() ?? '');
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
  // The chapter drawn is read where PropMapa shows it, in the toolbar's chapter chip (the trail stays «Raíces / Mapa»).
  await eventually(() => chosenChapter(browser), (shown) => shown.includes(chapter), { message: `the ${chapter} map` });
  await eventually(() => browser.execute(() => Boolean(document.querySelector('vv-map .graph'))), Boolean, { message: 'the chapter graph to render' });
}
