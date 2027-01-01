// gdd:maps-1 maps-2 maps-3 maps-4 maps-5 maps-13 maps-14
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { inMaps, nodes, openChapterMap, openMap, selectChapter, showDetail, tellChapter, toggleType, write } from '../support/maps.mjs';
import { openRootView } from '../support/roots.mjs';
import { snapshot, snapshotDiff } from '../support/space.mjs';
import { press, pointAt, pointAway, pointOver } from '../support/views.mjs';
import { eventually, page } from '../support/ui.mjs';

const edges = (browser) => browser.execute(() => [...document.querySelectorAll('vv-map .vv-edge-label')].map((label) => label.textContent.trim()));
const lineKind = (browser, name) => browser.execute((name) => {
  const label = [...document.querySelectorAll('vv-map .vv-edge-label')].find((label) => label.textContent.trim() === name);
  return (label && document.getElementById(label.dataset.edge)?.getAttribute('class')) ?? '';
}, name);
const knownBy = (browser, name) => browser.execute((name) => {
  const node = [...document.querySelectorAll('vv-map .vv-node')].find((node) => node.querySelector('button').textContent.trim() === name);
  return node?.querySelector('.vv-knows')?.textContent.trim() ?? '';
}, name);

test('maps-1 · the general map connects the declared members and labels the line', () => inMaps(async (browser) => {
  await openMap(browser);
  const line = await browser.execute(() => {
    const label = [...document.querySelectorAll('.vv-edge-label')].find((item) => item.textContent.trim() === 'allies');
    const edge = document.getElementById(label.dataset.edge);
    return [edge.dataset.from, edge.dataset.to];
  });
  assert.deepEqual(line.sort(), ['Nora Vance', 'Theo']);
  assert.ok((await nodes(browser)).includes('El trato'));
  await toggleType(browser, 'Relaciones');
  assert.ok(!(await edges(browser)).includes('allies'));
  await toggleType(browser, 'Relaciones');
  assert.ok((await edges(browser)).includes('allies'));
  await page(browser, 'click', 'Acercar', 'editor');
  const scale = () => browser.execute(() => document.querySelector('vv-map .graph').style.transform);
  assert.match(await scale(), /scale\(1.25\)/);
  await page(browser, 'click', 'Centrar el mapa', 'editor');
  assert.match(await scale(), /scale\(1\)/);
}));

test('maps-1 · the card of a root lists its lines, and each one opens the panel of the line from the keyboard', () => inMaps(async (browser) => {
  await openMap(browser);
  await showDetail(browser, 'Nora Vance');
  const listed = await eventually(() => browser.execute(() => [...document.querySelectorAll('vv-map-detail .lines button')].map((line) => [line.querySelector('.with').textContent.trim(), line.querySelector('.kind').textContent.trim(), line.getAttribute('aria-label')])), (lines) => lines.length >= 2, { message: 'the lines in the card' });
  const found = Object.fromEntries(listed.map(([name, kind]) => [name, kind]));
  assert.equal(found.Theo, 'allies');
  assert.equal(found.Iris, 'la marea entre ellas');
  assert.ok(listed.every(([, , name]) => /^Línea con /.test(name)), 'each line has a name a screen reader can say');
  assert.ok(await browser.execute(() => [...document.querySelectorAll('vv-map-detail .lines button')].every((line) => line.querySelector('ki-icon.go') && line.tabIndex >= 0)), 'each row is a focusable button with its chevron');
  await browser.execute(() => [...document.querySelectorAll('vv-map-detail .lines button')].find((line) => line.querySelector('.with').textContent.trim() === 'Theo').click());
  await eventually(() => browser.execute(() => document.querySelector('vv-map-edge .root-title')?.textContent.trim() ?? ''), (title) => title.length > 0, { message: 'the panel of that line' });
}));

test('maps-2 · a chapter contains only the roots mentioned there and what joins them, around who tells it', () => inMaps(async (browser) => {
  const linked = () => browser.execute(() => {
    const box = (name) => [...document.querySelectorAll('vv-map .vv-node')].find((node) => node.querySelector('.name').textContent === name).getBoundingClientRect();
    return [...document.querySelectorAll('vv-map svg path.look-link')].map(({ dataset: { from, to } }) => {
      const [one, other] = [box(from), box(to)];
      return { ends: `${from} > ${to}`, apart: Math.max(one.left - other.right, other.left - one.right, one.top - other.bottom, other.top - one.bottom) };
    }).sort((a, b) => (a.ends < b.ends ? -1 : 1));
  });
  await openMap(browser);
  await openChapterMap(browser);
  await eventually(() => nodes(browser), (names) => names.length === 5, { message: 'only the roots from chapter 5' });
  assert.deepEqual(await nodes(browser), ['Iris', 'La campana', 'Las cartas', 'Nora Vance', 'Theo']);
  assert.ok((await edges(browser)).includes('allies'));
  const links = await linked();
  assert.deepEqual(links.map(({ ends }) => ends), ['Iris > La campana', 'Iris > Las cartas', 'Nora Vance > Las cartas', 'Theo > Las cartas'], 'the links of its places and secrets, with nothing pointed at');
  assert.ok(links.every(({ apart }) => apart >= 50), `with room for their line to be seen: ${JSON.stringify(links)}`);
  assert.equal((await chosen(browser)).centre, 'Iris', 'who tells the chapter, in the middle');
  await selectChapter(browser, 'Capítulo 2');
  await eventually(() => nodes(browser), (names) => names.length === 3, { message: 'only the roots from chapter 2' });
  assert.deepEqual(await nodes(browser), ['Iris', 'Las cartas', 'Nora Vance']);
  assert.ok(!(await edges(browser)).includes('allies'));
  assert.equal((await chosen(browser)).centre, null, 'nobody tells this one');
}, undefined, (space) => tellChapter(space, 'iris')));

test('maps-1 · the open map updates a relationship label and its branch provenance', () => inMaps(async (browser, space) => {
  await openMap(browser);
  const part = 'branches/ep3-harvest-festival/ch-05-iris/part-2.md';
  const relationship = path.join(space, 'tidewater/roots/relationships/allies.md');
  const previous = readFileSync(relationship, 'utf8');
  writeFileSync(relationship, previous.replace(
    'x-vivarium-label: allies',
    `x-vivarium-label: allies at the pier\nsources:\n  - {id: pier, resource: ../../${part}}`,
  ));
  await eventually(() => lineKind(browser, 'allies at the pier'), (kind) => kind.split(' ').includes('draft'), { message: 'the new label has draft provenance' });
  assert.ok(!(await edges(browser)).includes('allies'));
  const branch = path.join(space, 'tidewater', part);
  writeFileSync(branch, readFileSync(branch, 'utf8').replace('status: draft', 'status: stable'));
  await eventually(() => lineKind(browser, 'allies at the pier'), (kind) => kind.split(' ').includes('relationship'), { message: 'the relationship is firm once its source is published' });
}));

test('maps-3 · a root learns a fact only at the declared point in branch order', () => inMaps(async (browser, space) => {
  const branch = path.join(space, 'tidewater/branches/ep3-harvest-festival/ch-02/part-1.md');
  writeFileSync(branch, readFileSync(branch, 'utf8').replace('guardaron Las cartas', 'lo guardaron'));
  await openMap(browser);
  await openChapterMap(browser);
  await selectChapter(browser, 'Capítulo 2');
  await eventually(() => knownBy(browser, 'Iris'), (text) => text === 'sabe: Las cartas', { message: 'Iris already knows' });
  assert.deepEqual(await nodes(browser), ['Iris', 'Nora Vance']);
  assert.equal(await knownBy(browser, 'Nora Vance'), 'no sabe: Las cartas');
  await selectChapter(browser, 'Capítulo 3');
  await eventually(() => knownBy(browser, 'Nora Vance'), (text) => text === 'sabe: Las cartas', { message: 'Nora learns in part (3 I)' });
}));

test('maps-4 and maps-5 · «Abrir la raíz» opens it and browsing leaves author bytes alone', () => inMaps(async (browser, space) => {
  const authorFiles = () => Object.fromEntries(Object.entries(snapshot(space)).filter(([file]) => !file.includes('/.vivarium/index.sqlite')));
  const before = authorFiles();
  await openMap(browser);
  await openChapterMap(browser);
  await selectChapter(browser, 'Capítulo 2');
  await showDetail(browser, 'Nora Vance');
  await eventually(() => page(browser, 'find', 'Abrir la raíz', 'panel'), (hits) => hits.length > 0, { message: 'the detail of the root' });
  await page(browser, 'click', 'Abrir la raíz', 'panel');
  await openRootView(browser, 'Nora Vance');
  assert.equal(snapshotDiff(before, authorFiles()), '');
}));

// Mars, 24-12: «debería seguir navegando en el mapa y en la parte de al lado es donde aparece abrir raíz» (ComoSeUsa, E72); and
// 27-12: pointing shows the detail beside the map, and a click draws the map again around what is pressed.
const chosen = (browser) => browser.execute(() => ({
  root: document.querySelector('vv-map .vv-node button.selected .name')?.textContent.trim() ?? null,
  centre: document.querySelector('vv-map .vv-node button.centre .name')?.textContent.trim() ?? null,
  detail: document.querySelector('vv-map-detail .root-title')?.textContent.trim() ?? null,
  camera: document.querySelector('vv-map .graph')?.style.transform ?? null,
  places: [...document.querySelectorAll('vv-map .vv-node')].map((node) => `${Math.round(node.getBoundingClientRect().left)},${Math.round(node.getBoundingClientRect().top)}`).join(' '),
}));
const mode = (browser) => browser.execute(() => document.querySelector('vv-map-controls .vv-seg .chosen')?.textContent.trim());
const foldPanel = async (browser) => {
  await page(browser, 'click', 'Ocultar el panel (⌥⌘0)', 'titleBar');
  await eventually(() => browser.execute(() => document.querySelector('vv-panel aside.panel').getBoundingClientRect().width === 0), Boolean, { message: 'the panel folded' });
};
const panelOpen = (browser) => eventually(() => browser.execute(() => document.querySelector('vv-panel aside.panel').getBoundingClientRect().width > 200), Boolean, { message: 'the panel open' });

test('maps-13 · pointing at a root shows its detail beside a map that stays, and it stays there on the way to the panel', () => inMaps(async (browser) => {
  await openMap(browser);
  await pointOver(browser, 'vv-map .vv-node button', 'Nora Vance');
  const before = await eventually(() => chosen(browser), (now) => now.detail === 'Nora Vance', { message: 'the detail of Nora' });
  await pointOver(browser, 'vv-map .vv-node button', 'Theo');
  const after = await eventually(() => chosen(browser), (now) => now.detail === 'Theo', { message: 'the detail of Theo' });
  assert.equal(after.root, 'Theo');
  assert.equal(after.places, before.places, 'the map stays where it was');
  assert.equal(await mode(browser), 'Todo');
  assert.equal(await browser.execute(() => document.querySelector('.vv-tip-card')), null, 'the panel says it: no card over the map repeats it');
  await pointAway(browser);
  await page(browser, 'click', 'Abrir la raíz', 'panel');
  await openRootView(browser, 'Theo');
}));

test('maps-13 · crossing a root on the way to another, or a line the author opened, leaves the panel as it is', () => inMaps(async (browser) => {
  await openMap(browser);
  await pointOver(browser, 'vv-map .vv-node button', 'Theo');
  await eventually(() => chosen(browser), (now) => now.detail === 'Theo', { message: 'the detail of Theo' });
  // Over Iris and away in the same moment, then resting on Nora.
  await browser.execute(() => {
    const iris = [...document.querySelectorAll('vv-map .vv-node button')].find((node) => node.textContent.trim() === 'Iris');
    iris.dispatchEvent(new PointerEvent('pointerenter', { pointerType: 'mouse' }));
    iris.dispatchEvent(new PointerEvent('pointerleave', { pointerType: 'mouse' }));
    globalThis.seenOnTheWay = [];
    new MutationObserver(() => globalThis.seenOnTheWay.push(document.querySelector('vv-map-detail .root-title')?.textContent.trim())).observe(document.querySelector('vv-panel'), { subtree: true, childList: true, characterData: true });
  });
  await pointOver(browser, 'vv-map .vv-node button', 'Nora Vance');
  await eventually(() => chosen(browser), (now) => now.detail === 'Nora Vance', { message: 'the detail of Nora' });
  assert.ok(!(await browser.execute(() => globalThis.seenOnTheWay)).includes('Iris'), 'Iris was only crossed');
  await browser.execute(() => [...document.querySelectorAll('vv-map .vv-edge-label')].find((label) => label.textContent.trim() === 'allies').click());
  await eventually(() => browser.execute(() => Boolean(document.querySelector('vv-map-edge'))), Boolean, { message: 'the panel of the line' });
  const card = await pointAt(browser, 'vv-map .vv-node button', 'Iris');
  assert.equal(card.title, 'Iris', 'the card over the map says it instead');
  assert.equal(await browser.execute(() => Boolean(document.querySelector('vv-map-edge'))), true, 'the line is still open');
}));

test('maps-13 · with the panel folded, pointing at a root says it in a card and does not open the panel', () => inMaps(async (browser) => {
  await openMap(browser);
  await foldPanel(browser);
  const card = await pointAt(browser, 'vv-map .vv-node button', 'Theo');
  assert.equal(card.title, 'Theo');
  assert.match(card.foot, /^Menciones: \d+/, 'the figure, in words');
  assert.equal(await browser.execute(() => document.querySelector('vv-panel aside.panel').getBoundingClientRect().width), 0, 'the panel is still folded');
}));

test('maps-14 · a click draws the map again around the root, in every view, and a double click opens it', () => inMaps(async (browser) => {
  await openMap(browser);
  await press(browser, 'vv-map .vv-node button', 'Theo');
  const around = await eventually(() => chosen(browser), (now) => now.centre === 'Theo' && now.detail === 'Theo', { message: 'the map around Theo' });
  assert.equal(await mode(browser), 'Alrededor de');
  assert.match(await browser.execute(() => document.querySelector('.around-note')?.textContent.trim() ?? ''), /^Alrededor de Theo: .+\. «Todo» dibuja todas\.$/);
  assert.equal(await browser.execute(() => Boolean(document.querySelector('vv-root-pane'))), false, 'no root opened');
  await press(browser, 'vv-map .vv-node button', 'Nora Vance');
  await eventually(() => chosen(browser), (now) => now.centre === 'Nora Vance' && now.detail === 'Nora Vance', { message: 'the map around Nora' });
  await openChapterMap(browser);
  await eventually(() => nodes(browser), (names) => names.includes('Theo') && names.includes('La campana'), { message: 'the map of the chapter' });
  await press(browser, 'vv-map .vv-node button', 'Theo');
  await eventually(() => chosen(browser), (now) => now.centre === 'Theo', { message: 'around Theo, from a chapter' });
  await press(browser, 'vv-map .vv-node button', 'Theo', 2);
  await openRootView(browser, 'Theo');
  await page(browser, 'click', 'Atrás', 'titleBar');
  const back = await eventually(() => chosen(browser), (now) => now.detail === 'Theo' && now.centre === 'Theo', { message: 'the map, still around Theo' });
  assert.equal(back.camera, around.camera, 'in the same place');
}));

// From a chapter the click loads another map: the drawing it was made on goes away between the two clicks.
for (const [from, open] of [['the general map', async () => undefined], ['a chapter', openChapterMap]]) {
  test(`maps-14 · what the new drawing puts under the pointer is neither what is opened nor what the panel shows, from ${from}`, () => inMaps(async (browser) => {
    await openMap(browser);
    await open(browser);
    await eventually(() => nodes(browser), (names) => names.includes('Theo'), { message: 'Theo on the map' });
    await press(browser, 'vv-map .vv-node button', 'Theo');
    await eventually(() => chosen(browser), (now) => now.centre === 'Theo', { message: 'the map around Theo' });
    // The pointer has not moved, and Nora is now under it: the browser says it entered her.
    await browser.execute(() => [...document.querySelectorAll('vv-map .vv-node button')].find((node) => node.textContent.trim() === 'Nora Vance').dispatchEvent(new PointerEvent('pointerenter', { pointerType: 'mouse' })));
    await browser.executeAsync((done) => setTimeout(done, 400));
    assert.equal((await chosen(browser)).detail, 'Theo', 'the panel shows the root pressed');
    // The second click of a double click lands on Nora too: Theo is what was pressed twice.
    await browser.execute(() => {
      const nora = [...document.querySelectorAll('vv-map .vv-node button')].find((node) => node.textContent.trim() === 'Nora Vance');
      for (const type of ['click', 'dblclick']) nora.dispatchEvent(new MouseEvent(type, { bubbles: true, cancelable: true, detail: 2 }));
    });
    await openRootView(browser, 'Theo');
  }));
}

test('maps-14 · with the panel folded, a click on a root opens it, and a click on a line opens it and leaves the map in its place', () => inMaps(async (browser) => {
  await openMap(browser);
  await foldPanel(browser);
  await press(browser, 'vv-map .vv-node button', 'Theo');
  await eventually(() => chosen(browser), (now) => now.detail === 'Theo' && now.centre === 'Theo', { timeout: 8000, message: 'the detail of Theo, in the middle' });
  await panelOpen(browser);
  await page(browser, 'click', 'Todo', 'editor');
  await foldPanel(browser);
  // The map is fitted again to the room the panel left, a frame or two later: at rest is the same place some frames apart.
  const before = await eventually(async () => {
    const first = await chosen(browser);
    await browser.executeAsync((done) => {
      let frames = 6;
      const next = () => { frames -= 1; if (frames) requestAnimationFrame(next); else done(); };
      requestAnimationFrame(next);
    });
    const second = await chosen(browser);
    return first.places === second.places ? second : null;
  }, Boolean, { message: 'the map at rest' });
  await browser.execute(() => [...document.querySelectorAll('vv-map .vv-edge-label')].find((label) => label.textContent.trim() === 'allies').click());
  // The drawing is put back in the very frame the panel takes its room, after the scripts of that frame have run.
  await eventually(() => chosen(browser), (now) => now.places === before.places, { timeout: 8000, message: 'the map where it was' });
  await panelOpen(browser);
  assert.equal((await chosen(browser)).places, before.places, 'and still there with the panel open');
}));

test('maps-7 · the legend always names the three kinds of line, and the card of a root says where it is named as its own page does', () => inMaps(async (browser) => {
  await openMap(browser);
  const kinds = await browser.execute(() => [...document.querySelectorAll('vv-map-legend .kinds span')].map((item) => item.textContent.trim()));
  assert.deepEqual(kinds, ['Relación', 'Sugerida por las escenas', 'Enlace a un lugar o secreto'], 'the three kinds, with «Sugerencias» off and none drawn');
  await showDetail(browser, 'Nora Vance');
  const named = await eventually(() => browser.execute(() => [...document.querySelectorAll('vv-map-detail dt')].find((term) => term.textContent.trim() === 'Menciones')?.nextElementSibling?.textContent.trim() ?? ''),
    (text) => text.length > 0, { message: 'the mentions in the card' });
  assert.match(named, /^\d+ en 3 capítulos y 1 víspera$/, 'chapters and eves apart, as the root page says it');
}, undefined, (space) => write(space, 'tidewater/branches/ep3-harvest-festival/eve-pier.md', 'type: Branch\nx-vivarium-level: eve\nx-vivarium-order: 0\nstatus: draft', 'Nora esperaba en el muelle.')));

/** A chapter whose characters are nearly all related to one another and to the one who tells it, each with a note of what it knows. */
function crowdChapter(space) {
  tellChapter(space, 'nora');
  const names = ['Ana', 'Beto', 'Carla', 'Dani', 'Edu', 'Flor', 'Gus', 'Hugo'];
  names.forEach((name) => write(space, `tidewater/roots/characters/${name.toLowerCase()}.md`, `type: Character\ntitle: ${name}`));
  const all = ['nora', 'iris', 'theo', ...names.map((name) => name.toLowerCase())];
  const pairs = all.slice(1).map((other) => ['nora', other]);
  all.slice(1).forEach((first, at) => { for (const other of all.slice(at + 2, at + 5)) pairs.push([first, other]); });
  pairs.forEach(([a, b], at) => write(space, `tidewater/roots/relationships/r${at}.md`, `type: Relationship\ntitle: Relación ${at}\nx-vivarium-between: [../characters/${a}.md, ../characters/${b}.md]\nx-vivarium-label: r${at}`));
  names.slice(0, 5).forEach((name, at) => write(space, `tidewater/roots/secrets/s${at}.md`, `type: Secret\ntitle: El secreto de ${name}\nx-vivarium-known-by:\n  - {who: ../characters/${name.toLowerCase()}.md, since: always}`));
  write(space, 'tidewater/branches/ep3-harvest-festival/ch-05-iris/part-3.md', 'type: Branch\nx-vivarium-level: part\nx-vivarium-order: 3\nstatus: stable', `Nora, Iris, Theo, ${names.join(', ')} estaban en la plaza.`);
}

// backlog map-hub-curves and the chapter map clipped by the caption: a line never runs through a chip or a note that is not at its ends,
// and the last row of the drawing can be brought whole above the band with the legend and the zoom.
test('maps-8 · in a crowded chapter no line runs through a chip or a note, and the last row of the drawing is reached whole above the legend', () => inMaps(async (browser) => {
  await openMap(browser);
  await openChapterMap(browser);
  await eventually(() => nodes(browser), (names) => names.includes('Hugo'), { message: 'the whole chapter' });
  await eventually(() => browser.execute(() => document.querySelectorAll('vv-map svg path[data-from]').length), (count) => count >= 10, { message: 'the lines' });
  const through = () => browser.execute(() => {
    // What a line must keep clear of: the chip of each root and the note that hangs under it (the node's own box also holds the empty corners beside the narrower of them).
    const boxes = [...document.querySelectorAll('vv-map .vv-node')].flatMap((node) => [node.querySelector('button'), node.querySelector('.vv-knows')].filter(Boolean)
      .map((part) => ({ name: node.querySelector('button').textContent.trim(), box: part.getBoundingClientRect() })));
    return [...document.querySelectorAll('vv-map svg path[data-from]')].flatMap((line) => {
      const matrix = line.getScreenCTM();
      const length = line.getTotalLength();
      const crossed = new Set();
      for (let step = 1; step < 80; step += 1) {
        const point = line.getPointAtLength((length * step) / 80);
        const [x, y] = [matrix.a * point.x + matrix.c * point.y + matrix.e, matrix.b * point.x + matrix.d * point.y + matrix.f];
        for (const { name, box } of boxes) {
          if (name.startsWith(line.dataset.from) || name.startsWith(line.dataset.to)) continue;
          if (x > box.left + 2 && x < box.right - 2 && y > box.top + 2 && y < box.bottom - 2) crossed.add(name);
        }
      }
      return crossed.size ? [`${line.dataset.from} > ${line.dataset.to} through ${[...crossed].join(', ')}`] : [];
    });
  });
  assert.deepEqual(await through(), [], 'no line crosses a chip or a note that is not at its ends');
  // The drawing is taller than the room: it is moved with the wheel until its last row stands above the band under the map.
  await browser.execute(() => {
    const map = document.querySelector('vv-map .map');
    for (let step = 0; step < 40; step += 1) map.dispatchEvent(new WheelEvent('wheel', { deltaY: 400, bubbles: true, cancelable: true }));
  });
  const reach = await eventually(() => browser.execute(() => {
    const frame = document.querySelector('vv-map .map').getBoundingClientRect();
    const band = document.querySelector('vv-map .foot').getBoundingClientRect();
    const lowest = Math.max(...[...document.querySelectorAll('vv-map .vv-node')].map((node) => node.getBoundingClientRect().bottom));
    return { lowest, frame: frame.bottom, band: band.top };
  }), (found) => found.lowest <= found.frame + 1, { message: 'the last row in view' });
  assert.ok(reach.lowest <= reach.band, `the last row is above the band: ${JSON.stringify(reach)}`);
}, undefined, crowdChapter));

// backlog map-crowded-width: in a crowded chapter in a narrow window no chip or note reaches past the sides of the map at its legible scale.
test('maps-9 · in a crowded chapter no chip or note is cut at the sides, in a narrow window', () => inMaps(async (browser) => {
  const { sizeViewport } = await import('../support/design-page.mjs');
  await sizeViewport(browser, 1100, 720);
  await openMap(browser);
  await openChapterMap(browser);
  await eventually(() => nodes(browser), (names) => names.includes('Hugo'), { message: 'the whole chapter' });
  await eventually(() => browser.execute(() => document.querySelectorAll('vv-map svg path[data-from]').length), (count) => count >= 10, { message: 'the lines' });
  const cut = await browser.execute(() => {
    const frame = document.querySelector('vv-map .map').getBoundingClientRect();
    return [...document.querySelectorAll('vv-map .vv-node button, vv-map .vv-knows')]
      .filter((part) => { const box = part.getBoundingClientRect(); return box.left < frame.left - 1 || box.right > frame.right + 1; })
      .map((part) => part.textContent.trim().slice(0, 30));
  });
  assert.deepEqual(cut, [], 'every chip and note stands inside the sides of the map');
}, undefined, crowdChapter));

// bug review ui 2: the card of a root in «Todo» lists its links to places and secrets, and pressing one opens the panel of that line.
test('maps-10 · a link of the card in «Todo» opens its panel though the view draws no line for it', () => inMaps(async (browser) => {
  await openMap(browser);
  await showDetail(browser, 'Nora Vance');
  const links = await eventually(() => browser.execute(() => [...document.querySelectorAll('vv-map-detail .lines button')].map((line) => line.querySelector('.kind').textContent.trim())), (kinds) => kinds.length >= 2, { message: 'the lines of the card' });
  assert.ok(links.some((kind) => /enlace/i.test(kind)), `the card lists a link to a place or a secret: ${links.join(', ')}`);
  await browser.execute(() => [...document.querySelectorAll('vv-map-detail .lines button')].find((line) => /enlace/i.test(line.querySelector('.kind').textContent)).click());
  await eventually(() => browser.execute(() => document.querySelector('vv-map-edge .root-title')?.textContent.trim() ?? ''), (title) => title.length > 0, { message: 'the panel of the link' });
  // The panel says what belongs to a link: no scenes in common with a place or a secret, each end marked by its own type, one short button.
  const panel = await eventually(() => browser.execute(() => {
    const edge = document.querySelector('vv-map-edge');
    const open = [...edge.querySelectorAll('ki-button')].find((button) => /^Abrir/.test(button.textContent.trim()));
    return { text: edge.textContent, marks: [...edge.querySelectorAll('.ends .vv-ini')].map((mark) => Boolean(mark.querySelector('ki-icon'))), open: open?.textContent.trim(), height: open?.getBoundingClientRect().height };
  }), (found) => found.open !== null, { message: 'the button of the panel' });
  assert.ok(!panel.text.includes('Escenas juntas'));
  assert.ok(panel.marks.includes(true), 'the place or secret is drawn by its icon');
  assert.equal(panel.open, 'Abrir raíz');
  assert.ok(panel.height < 40, `the button stays on one line (${panel.height})`);
}));

/** What the panel beside the map of a chapter says of each one: the name and its sentences. */
const chapterPanel = (browser) => browser.execute(() => {
  const panel = document.querySelector('vv-map-chapter-knows aside');
  return panel && {
    title: panel.querySelector('h2').textContent.trim(),
    until: panel.querySelector('.until').textContent.trim(),
    people: Object.fromEntries([...panel.querySelectorAll('li')].map((row) => [row.querySelector('b').textContent.trim(), [...row.querySelectorAll('p')].map((said) => said.textContent.trim())])),
  };
});
const panelSays = (browser, holds, message) => eventually(() => chapterPanel(browser), (panel) => Boolean(panel) && holds(panel), { message });

// MapaCapitulo: beside the chapter, what each one drawn knows when it ends, until something on the map is chosen or it is closed.
test('maps-12 · the map of a chapter says beside it what each one knows when it ends, and a type can be put away there too', () => inMaps(async (browser, space) => {
  const secret = path.join(space, 'tidewater/roots/secrets/letters.md');
  writeFileSync(secret, readFileSync(secret, 'utf8').replace('ch-05-iris/part-2.md}', 'ch-05-iris/part-2.md, certainty: suspects}'));
  await openMap(browser);
  await showDetail(browser, 'Nora Vance');
  await openChapterMap(browser);
  const five = await panelSays(browser, (panel) => panel.people.Theo?.length > 0, 'who knows what in chapter 5');
  assert.equal(five.title, 'Qué sabe cada personaje');
  assert.equal(five.until, 'Al acabar Capítulo 5, con lo publicado y tu borrador');
  assert.deepEqual(five.people, {
    Nora: ['Sabe lo de «Las cartas» desde Capítulo 3 (I).'],
    Iris: ['Sabe lo de «Las cartas» desde siempre.'],
    Theo: ['Sospecha lo de «Las cartas» desde Capítulo 5 (II). Es borrador hasta que la publiques.'],
  });
  assert.equal(await knownBy(browser, 'Theo').then((text) => /sospecha: Las cartas/.test(text)), true, 'the note under Theo says the same');
  await selectChapter(browser, 'Capítulo 2');
  const two = await panelSays(browser, (panel) => panel.until.includes('Capítulo 2') && Object.keys(panel.people).length === 2, 'who knows what in chapter 2');
  assert.deepEqual(two.people.Nora, ['No sabe lo de «Las cartas».']);
  await toggleType(browser, 'Personajes');
  await eventually(() => nodes(browser), (names) => names.length > 0 && !names.includes('Nora Vance'), { message: 'the chapter without its people' });
  await toggleType(browser, 'Personajes');
  await eventually(() => nodes(browser), (names) => names.includes('Nora Vance'), { message: 'the people again' });
  await showDetail(browser, 'Nora Vance');
  await eventually(() => browser.execute(() => Boolean(document.querySelector('vv-map-detail')) && !document.querySelector('vv-map-chapter-knows')), Boolean, { message: 'the detail of the root in its place' });
  await browser.execute(() => document.querySelector('vv-map-detail ki-icon-button').shadowRoot.querySelector('button').click());
  await panelSays(browser, () => true, 'the chapter again once the detail is closed');
  await browser.execute(() => document.querySelector('vv-map-chapter-knows ki-icon-button').shadowRoot.querySelector('button').click());
  await eventually(() => chapterPanel(browser), (panel) => panel === null, { message: 'the panel put away' });
}));

test('maps-1 · with every type of root switched off, «Todo» does not say that the map is empty', () => inMaps(async (browser) => {
  await openMap(browser);
  await eventually(() => browser.execute(() => {
    const chip = document.querySelector('vv-map-controls .chips button.vv-chip[aria-pressed="true"]');
    chip?.click();
    const item = [...document.querySelectorAll('vv-map-controls ki-menu-item')].find((row) => row.checked);
    item?.click();
    return !chip && !item;
  }), Boolean, { message: 'every type switched off' });
  const heading = () => browser.execute(() => document.querySelector('vv-map ki-empty-state.message')?.heading ?? '');
  await eventually(heading, (words) => words === 'Aquí no sale ninguna raíz', { message: 'what the empty drawing says' });
}));

const character = (space, name) => path.join(space, `tidewater/roots/characters/${name}.md`);

/** Writes in the file of a character a link to Theo with words of her own. */
function owesTheo(space, name, words = 'deben dinero') {
  const file = character(space, name);
  writeFileSync(file, readFileSync(file, 'utf8').replace(/\n---\n/, '\nx-vivarium-links: [{to: /roots/characters/theo.md, label: ' + words + '}]\n---\n'));
}

/** Presses the line with these words that has `end` at one of its ends. */
const openLine = (browser, words, end) => browser.execute((words, end) => {
  const label = [...document.querySelectorAll('vv-map .vv-edge-label')].find((label) => {
    const line = document.getElementById(label.dataset.edge);
    return label.textContent.trim() === words && [line.dataset.from, line.dataset.to].includes(end);
  });
  label.click();
}, words, end);

const pressInLine = (browser, words) => eventually(() => browser.execute((words) => {
  const button = [...document.querySelectorAll('vv-map-edge ki-button')].find((one) => one.textContent.trim() === words);
  // «Guardar extremo» is off until the page has drawn what was just chosen, and the button inside it a frame later still.
  const inner = button?.shadowRoot?.querySelector('button');
  if (!inner || button.disabled || inner.disabled) return false;
  inner.click();
  return true;
}, words), Boolean, { message: `«${words}» in the panel of the line` });

const lineSays = (browser) => browser.execute(() => document.querySelector('vv-map-edge')?.textContent.replace(/\s+/g, ' ') ?? '');
const chosenEnds = (browser) => browser.execute(() => [...document.querySelectorAll('vv-map-edge .end ki-select')].map((select) => select.value));

/** Opens «Cambiar un extremo» on the line and chooses which end goes and what takes its place. */
async function chooseEnds(browser, old, next) {
  await pressInLine(browser, 'Cambiar un extremo');
  await eventually(() => chosenEnds(browser), (ends) => ends.length === 2, { message: 'the two ends to choose' });
  await browser.execute((ids) => {
    document.querySelectorAll('vv-map-edge .end ki-select').forEach((select, at) => {
      select.value = `roots/characters/${ids[at]}.md`;
      select.dispatchEvent(new Event('change', { bubbles: true }));
    });
  }, [old, next]);
}

test('maps-1 · a link moved to another root that cannot be taken from the first one is said to have stayed in both', () => inMaps(async (browser, space) => {
  await openMap(browser);
  await eventually(() => edges(browser), (labels) => labels.includes('deben dinero'), { message: 'the labelled link' });
  await openLine(browser, 'deben dinero', 'Nora Vance');
  await chooseEnds(browser, 'nora', 'iris');
  // Nothing can take the place of this file, as when the disk refuses the second write.
  execFileSync('chflags', ['uchg', character(space, 'nora')]);
  try {
    await pressInLine(browser, 'Guardar extremo');
    await eventually(() => lineSays(browser),
      (words) => words.includes('El enlace se ha quedado en las dos raíces: no se ha podido quitar de «Nora Vance».'), { message: 'she is told' });
    assert.ok(readFileSync(character(space, 'iris'), 'utf8').includes('deben dinero'));
    assert.ok(readFileSync(character(space, 'nora'), 'utf8').includes('deben dinero'));
  } finally {
    execFileSync('chflags', ['nouchg', character(space, 'nora')]);
  }
}, {}, (space) => owesTheo(space, 'nora')));

test('maps-1 · the ends being chosen for a line stay while the map reads it again', () => inMaps(async (browser, space) => {
  await openMap(browser);
  await eventually(() => edges(browser), (labels) => labels.includes('deben dinero'), { message: 'the labelled link' });
  await openLine(browser, 'deben dinero', 'Nora Vance');
  await chooseEnds(browser, 'theo', 'iris');
  // Another program renames the root that keeps the link: the panel says the new name once it has read its line again.
  const nora = character(space, 'nora');
  writeFileSync(nora, readFileSync(nora, 'utf8').replace('title: Nora Vance', 'title: Nora Valle'));
  await eventually(() => lineSays(browser), (words) => words.includes('guardado en «Nora Valle»'), { message: 'the line read again' });
  assert.deepEqual(await chosenEnds(browser), ['roots/characters/theo.md', 'roots/characters/iris.md']);
  await pressInLine(browser, 'Guardar extremo');
  await eventually(() => readFileSync(nora, 'utf8'), (source) => source.includes('iris.md') && !source.includes('theo.md'), { message: 'the link where it was asked' });
}, {}, (space) => owesTheo(space, 'nora')));

// Two links with the same words: what was read of one would pass for the other's.
test('maps-1 · another line chosen says nothing of the one before it, and has nothing chosen', () => inMaps(async (browser) => {
  await openMap(browser);
  await eventually(() => edges(browser), (labels) => labels.filter((label) => label === 'deben dinero').length === 2, { message: 'the two links' });
  await openLine(browser, 'deben dinero', 'Nora Vance');
  await chooseEnds(browser, 'theo', 'iris');
  await browser.execute(() => {
    const panel = document.querySelector('vv-map-edge');
    globalThis.saidSince = [];
    new MutationObserver(() => globalThis.saidSince.push(panel.textContent)).observe(panel, { subtree: true, childList: true, characterData: true });
  });
  await openLine(browser, 'deben dinero', 'Iris');
  await eventually(() => lineSays(browser), (words) => words.includes('guardado en «Iris»'), { message: 'the other line' });
  assert.deepEqual(await browser.execute(() => globalThis.saidSince.filter((words) => words.includes('Nora Vance'))), []);
  assert.deepEqual(await chosenEnds(browser), []);
}, {}, (space) => {
  owesTheo(space, 'nora');
  owesTheo(space, 'iris');
}));

const fieldWords = (browser) => browser.execute(() => document.querySelector('vv-map-edge ki-input')?.value ?? null);

/** Two lines with different words, from Nora and from Iris to Theo, with the panel of Nora's open. */
async function openFirstOfTwo(browser) {
  await openMap(browser);
  await eventually(() => edges(browser), (labels) => labels.includes('deben dinero') && labels.includes('le teme'), { message: 'the two links' });
  await openLine(browser, 'deben dinero', 'Nora Vance');
  await eventually(() => fieldWords(browser), (words) => words === 'deben dinero', { message: 'the words of the first line' });
}
const twoDebts = (space) => {
  owesTheo(space, 'nora');
  owesTheo(space, 'iris', 'le teme');
};

test('maps-1 · words typed for one line and not saved are not in the field of another', () => inMaps(async (browser, space) => {
  await openFirstOfTwo(browser);
  await browser.execute(() => {
    const input = document.querySelector('vv-map-edge ki-input').shadowRoot.querySelector('input');
    input.value = 'se deben un barco';
    input.dispatchEvent(new InputEvent('input', { bubbles: true, composed: true }));
  });
  await openLine(browser, 'le teme', 'Iris');
  await eventually(() => lineSays(browser), (words) => words.includes('guardado en «Iris»'), { message: 'the other line' });
  const field = await fieldWords(browser);
  await browser.execute(() => document.querySelector('vv-map-edge ki-input').dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', bubbles: true })));
  // Nothing says that nothing was written: a moment for a write that should not happen.
  await browser.executeAsync((done) => setTimeout(done, 500));
  const kept = readFileSync(character(space, 'iris'), 'utf8').includes('label: le teme');
  assert.deepEqual({ field, kept }, { field: 'le teme', kept: true });
}, {}, twoDebts));

test('maps-1 · a label saved by pressing another line is written in its own file, and that other line stays open', () => inMaps(async (browser, space) => {
  await openFirstOfTwo(browser);
  await browser.execute(() => {
    const input = document.querySelector('vv-map-edge ki-input').shadowRoot.querySelector('input');
    input.focus();
    input.select();
  });
  await browser.keys([...'se deben un barco']);
  const other = await browser.execute(() => [...document.querySelectorAll('vv-map .vv-edge-label')].find((label) => label.textContent.trim() === 'le teme').dataset.edge);
  await (await browser.$(`vv-map .vv-edge-label[data-edge="${other}"]`)).click();
  await eventually(() => readFileSync(character(space, 'nora'), 'utf8'), (source) => source.includes('se deben un barco'), { message: 'the words in the first file' });
  await eventually(() => browser.execute(() => !document.querySelector('vv-map-edge aside[aria-busy="true"]')), Boolean, { message: 'the saving ended' });
  await eventually(() => fieldWords(browser), (words) => words === 'le teme', { message: 'the second line still open, with its own words' });
}, {}, twoDebts));
