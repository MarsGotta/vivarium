// gdd:shell-lateral-1 … shell-lateral-5 — The five fixed zones of the workspace (E59 «El lateral no se va», E60 «Escribir sin IA
// en calma»): the lateral stays beside every view and follows where the author goes, the bar carries only the actions of what
// is open, the panel has Chat and Comentarios and gives itself to the versions for a while, the author goes back and forward,
// and with no AI the shell is calm. Each test opens the prepared work and does what the author does.
import assert from 'node:assert/strict';
import { mkdirSync, rmSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { setTimeout as sleep } from 'node:timers/promises';
import { sizeViewport } from '../support/design-page.mjs';
import { openPart2 as openPart } from '../support/norm.mjs';
import { launchApp } from '../support/app.mjs';
import { storyApp, storySpace } from '../support/scene-story.mjs';
import { makeSpace, removeSpace, giveViews } from '../support/space.mjs';
import { ROOTS, choosePlace, inRoots, openRoot } from '../support/roots.mjs';
import { inSearch, row, searchFor } from '../support/search.mjs';
import { eventually, openBranch, openView, openWork, page, typeAtEnd } from '../support/ui.mjs';
import { chooseVersionsTab } from '../support/versions.mjs';
import { answersHeld, slow } from '../support/waits.mjs';

async function inPart(run, prepare = () => undefined) {
  const space = makeSpace();
  prepare(space);
  const app = await launchApp(space);
  try {
    await sizeViewport(app.browser, 1440, 900);
    await openPart(app.browser);
    await run(app.browser);
  } finally {
    await app.close();
    removeSpace(space);
  }
}

const mode = (browser) => browser.execute(() => document.querySelector('nav[aria-label="Navegador del árbol"] .vv-seg .chosen')?.textContent.trim() ?? null);
const lateralShown = (browser) => page(browser, 'regionExists', 'navigator');
const bar = (browser) => browser.execute(() => ({
  trail: [...document.querySelectorAll('header .trail .level')].map((level) => level.textContent.trim()),
  buttons: [...document.querySelectorAll('header ki-button, header button')].filter((button) => button.getClientRects().length).map((button) => button.textContent.trim()).filter(Boolean),
}));

test('shell-lateral-1 · E59: the map opens in the centre from the bar, the lateral stays on the tab it was on, and a part or Atrás bring the part back', () => inPart(async (browser) => {
  assert.equal(await mode(browser), 'Ramas', 'writing a part, the lateral is in Ramas mode');
  await page(browser, 'click', 'Raíces', 'navigator');
  await openView(browser, 'Mapa');
  await eventually(() => browser.execute(() => Boolean(document.querySelector('vv-map main'))), Boolean, { message: 'the map in the centre' });
  assert.ok(await lateralShown(browser), 'the lateral is still on screen beside the map');
  assert.equal(await mode(browser), 'Raíces', 'and on the tab it was on');
  assert.deepEqual((await bar(browser)).trail, ['Tidewater', 'Mapa']);
  await page(browser, 'click', 'Ramas', 'navigator');
  await page(browser, 'click', 'Parte (II)', 'navigator');
  await eventually(() => page(browser, 'editor'), (editor) => editor.exists && editor.title === 'Parte (II)', { message: 'the part again, with Ramas' });
  await openView(browser, 'Mapa');
  await eventually(() => browser.execute(() => Boolean(document.querySelector('vv-map main'))), Boolean, { message: 'the map again' });
  await page(browser, 'click', 'Atrás', 'titleBar');
  await eventually(() => page(browser, 'editor'), (editor) => editor.exists && editor.title === 'Parte (II)', { message: 'the part again, with Atrás' });
  assert.equal(await mode(browser), 'Ramas', 'and the lateral goes back to Ramas');
}));

test('shell-lateral-2 · every view opens in the centre with the lateral beside it, and the bar keeps «Mapa» and «Métricas» and no other destination', () => inPart(async (browser) => {
  for (const [view, within] of [['Mapa', 'vv-map'], ['Cronología', 'vv-timeline'], ['Canon', 'vv-canon'], ['Calendario', 'vv-calendar'], ['Métricas', 'vv-metrics-pane']]) {
    await openView(browser, view);
    await eventually(() => browser.execute((tag) => Boolean(document.querySelector(tag)?.getClientRects().length), within), Boolean, { message: `${view} in the centre` });
    assert.ok(await lateralShown(browser), `the lateral is beside ${view}`);
    const { buttons } = await bar(browser);
    for (const destination of ['Mapa', 'Métricas']) assert.ok(buttons.includes(destination), `the bar keeps «${destination}» on ${view}`);
    for (const destination of ['Cronología', 'Canon', 'Calendario']) assert.ok(!buttons.includes(destination), `the bar has no «${destination}» on ${view}`);
    for (const action of ['Revisar', 'Borrador', 'Marcar como publicada']) assert.ok(!buttons.includes(action), `the actions of a part are not on ${view}`);
  }
  // Choosing a part in the lateral gives the centre back to the writing, with the part's actions in the bar.
  await page(browser, 'click', 'Ramas', 'navigator');
  await page(browser, 'click', 'Parte (II)', 'navigator');
  await eventually(() => bar(browser), (shown) => shown.buttons.includes('Revisar') && shown.buttons.includes('Marcar como publicada'), { message: 'the actions of the part' });
}, giveViews));

test('shell-lateral-3 · the panel has Chat and Comentarios only, and the versions take it for a while with a way back', () => inPart(async (browser) => {
  const tabs = () => browser.execute(() => [...document.querySelectorAll('aside[aria-label="Panel"] [role="tab"]')].map((tab) => tab.textContent.trim()));
  assert.deepEqual(await tabs(), ['Chat', 'Comentarios']);
  await page(browser, 'click', 'Más acciones del ciclo', 'titleBar');
  await eventually(() => page(browser, 'find', 'Ver versiones de esta rama', null), (hits) => hits.length > 0, { message: 'the entry of the versions in the menu of the cycle' });
  await page(browser, 'click', 'Ver versiones de esta rama', null);
  await eventually(() => page(browser, 'find', 'Versiones de esta rama', 'panel'), (hits) => hits.length > 0, { message: 'the versions in the panel' });
  assert.deepEqual(await tabs(), [], 'no tabs over the versions');
  await page(browser, 'click', 'Cerrar y volver al chat', 'panel');
  await eventually(tabs, (found) => found.length === 2, { message: 'the tabs of the panel again' });
  const menu = await browser.execute(() => document.querySelector('vv-cycle-actions')?.textContent ?? '');
  assert.ok(!menu.includes('Preparar'), 'Preparar is not an entry of the cycle');
  // A panel that is folded, by her or by a narrow window, opens for them.
  await page(browser, 'click', 'Ocultar el panel (⌥⌘0)', 'titleBar');
  await eventually(() => browser.execute(() => document.querySelector('vv-panel .panel').checkVisibility()), (shown) => !shown, { message: 'the panel folded' });
  await chooseVersionsTab(browser);
}));

/** A walk ends a frame after the place it leads to is on screen: another press before that is not taken, and what is opened belongs to it. */
const arrived = (browser) => browser.execute(() => new Promise((done) => { requestAnimationFrame(() => requestAnimationFrame(() => done())); }));

test('shell-lateral-4 · «Atrás» and «Adelante» walk through the places, ⌘[ and ⌘] do the same, and going somewhere new forgets what was ahead', () => inPart(async (browser) => {
  const forward = () => browser.execute(() => document.querySelector('header ki-icon-button[label="Adelante"]')?.disabled === true);
  assert.equal(await forward(), true, 'with nothing ahead, «Adelante» is unavailable');
  await openView(browser, 'Mapa');
  await eventually(() => browser.execute(() => Boolean(document.querySelector('vv-map main'))), Boolean);
  await page(browser, 'click', 'Atrás', 'titleBar');
  await eventually(() => page(browser, 'editor'), (editor) => editor.exists && editor.title === 'Parte (II)', { message: 'the part, going back' });
  await eventually(forward, (disabled) => disabled === false, { message: '«Adelante» available after going back' });
  await arrived(browser);
  await page(browser, 'click', 'Adelante', 'titleBar');
  await eventually(() => browser.execute(() => Boolean(document.querySelector('vv-map main'))), Boolean, { message: 'the map again, going forward' });
  await arrived(browser);
  await browser.execute(() => document.dispatchEvent(new KeyboardEvent('keydown', { key: '[', metaKey: true, bubbles: true, cancelable: true })));
  await eventually(() => page(browser, 'editor'), (editor) => editor.exists && editor.title === 'Parte (II)', { message: '⌘[ back to the part' });
  await arrived(browser);
  await browser.execute(() => document.dispatchEvent(new KeyboardEvent('keydown', { key: ']', metaKey: true, bubbles: true, cancelable: true })));
  await eventually(() => browser.execute(() => Boolean(document.querySelector('vv-map main'))), Boolean, { message: '⌘] forward to the map' });
  await arrived(browser);
  // Going somewhere new (another view) forgets what was ahead.
  await page(browser, 'click', 'Atrás', 'titleBar');
  await eventually(() => page(browser, 'editor'), (editor) => editor.exists, { message: 'the part' });
  await arrived(browser);
  await openView(browser, 'Métricas');
  await eventually(() => browser.execute(() => Boolean(document.querySelector('vv-metrics-pane main'))), Boolean);
  assert.equal(await forward(), true, 'after going somewhere new nothing is ahead');
}));

test('shell-lateral-5 · E60: with no AI the panel says «Escribes sin IA» in calm, the bar shows no counters, and «Revisar» still does all that needs no AI', () => inPart(async (browser) => {
  await eventually(() => page(browser, 'find', 'Escribes sin IA', 'panel'), (hits) => hits.length > 0, { message: 'the panel saying «Escribes sin IA»' });
  const red = await browser.execute(() => [...document.querySelectorAll('aside[aria-label="Panel"] ki-alert')].filter((alert) => alert.getAttribute('tone') === 'danger').length);
  assert.equal(red, 0, 'no red notice in the panel');
  const status = await page(browser, 'shownText', 'statusBar');
  assert.ok(status.includes('Sin IA'), `the bar says there is no AI: ${status}`);
  assert.ok(!/\d+ (falta|aviso)/.test(status), `the bar shows no counters: ${status}`);
  // On 24 December 2026 «Revisar» and «Comprobar» became one (documento.md, P8).
  await page(browser, 'click', 'Revisar', 'titleBar');
  await eventually(() => page(browser, 'shownText', 'sidePanel'), (text) => Boolean(text) && text.includes('Al momento') && text.includes('Lo de arriba funciona siempre.'), { message: 'what «Revisar» does without AI' });
}));

test('shell-lateral-6 · the «/» menu opens under the line where the author types, and above it when the window has no room below', async () => {
  // A part's «/» menu is five rows since 13 December (PropEstados, S6): a window of 520 leaves it no room under the last line.
  for (const [height, above] of [[1100, false], [520, true]]) {
    const space = makeSpace();
    const app = await launchApp(space);
    try {
      const { browser } = app;
      await sizeViewport(browser, 1440, height);
      await openPart(browser);
      await typeAtEnd(browser, -1, ' /', { gap: 0 });
      const menu = await eventually(() => browser.execute(() => {
        const box = document.querySelector('.slash-menu');
        const selection = getSelection();
        if (!box || box.hidden || !selection.rangeCount) return null;
        const caret = selection.getRangeAt(0).getBoundingClientRect();
        const rect = box.getBoundingClientRect();
        const area = box.parentElement.getBoundingClientRect();
        return { top: rect.top, bottom: rect.bottom, caretTop: caret.top, caretBottom: caret.bottom, window: innerHeight, areaTop: area.top, areaBottom: area.bottom,
          inEditor: Boolean(box.closest('main')), scrolled: document.scrollingElement.scrollTop + document.body.scrollTop, bar: document.querySelector('header').getBoundingClientRect().top };
      }), Boolean, { message: `the menu at ${height} high` });
      if (above) assert.ok(menu.bottom <= menu.caretTop + 1, `with no room below the menu goes above the line: ${JSON.stringify(menu)}`);
      else assert.ok(menu.top >= menu.caretBottom - 1, `with room the menu opens under the line: ${JSON.stringify(menu)}`);
      assert.ok(menu.top >= 0 && menu.bottom <= menu.window, `the menu is inside the window: ${JSON.stringify(menu)}`);
      // R7 and R12 of the design review: the menu lives in the text's own scroll area, and the window never moves.
      assert.ok(menu.inEditor && menu.top >= menu.areaTop && menu.bottom <= menu.areaBottom, `the menu is inside the text's area: ${JSON.stringify(menu)}`);
      assert.equal(menu.scrolled, 0, 'the window has not scrolled');
      assert.equal(menu.bar, 0, 'the bar is still at the top of the window');
    } finally {
      await app.close();
      removeSpace(space);
    }
  }
});

test('shell-lateral-7 · the headings of the lateral stay at the top while the rows scroll, and the modes do not scroll away', () => inPart(async (browser) => {
  await sizeViewport(browser, 1440, 420);
  await sleep(300);
  const sticky = await browser.execute(() => {
    const nav = document.querySelector('nav[aria-label="Navegador del árbol"]');
    const scroll = nav.querySelector('.scroll');
    const seg = nav.querySelector('.vv-seg').getBoundingClientRect();
    scroll.scrollTop = scroll.scrollHeight;
    const top = [...scroll.querySelectorAll('.vv-row.top')].map((row) => getComputedStyle(row).position);
    const head = getComputedStyle(scroll.querySelector('.vv-side-h')).position;
    return { top, head, segAfter: nav.querySelector('.vv-seg').getBoundingClientRect().top === seg.top, overflowed: getComputedStyle(scroll).overflowY };
  });
  assert.ok(sticky.top.every((position) => position === 'sticky'), `the levels of the top stay: ${sticky.top}`);
  assert.equal(sticky.head, 'sticky');
  assert.equal(sticky.segAfter, true, 'the control of the modes does not move');
  assert.equal(sticky.overflowed, 'auto', 'only what is between the control and the foot scrolls');
}));

test('shell-lateral-7 · S37: Raíces opens with the people and their ties open and the other types folded, and keeps what the author changes', async () => {
  const space = makeSpace({ additions: [['roots', ROOTS]] });
  const app = await launchApp(space);
  try {
    await runFolds(app.browser);
  } finally {
    await app.close();
    removeSpace(space);
  }
});

async function runFolds(browser) {
  await openWork(browser);
  const types = () => browser.execute(() => [...document.querySelectorAll('nav .group-toggle')].map((toggle) => [toggle.querySelector('.group-name').textContent.trim(), toggle.getAttribute('aria-expanded')]));
  await page(browser, 'click', 'Raíces', 'navigator');
  const opened = await eventually(types, (found) => found.length >= 5, { message: 'the types of roots in the lateral' });
  assert.deepEqual(opened.filter(([, open]) => open === 'true').map(([name]) => name), ['Personajes', 'Relaciones']);
  assert.ok(opened.some(([name, open]) => name === 'Secretos' && open === 'false'), `the other types start folded: ${JSON.stringify(opened)}`);
  await browser.execute(() => [...document.querySelectorAll('nav .group-toggle')].find((toggle) => toggle.textContent.includes('Lugares')).click());
  await page(browser, 'click', 'Ramas', 'navigator');
  await page(browser, 'click', 'Raíces', 'navigator');
  const kept = await eventually(types, (found) => found.length >= 5, { message: 'the types again' });
  assert.ok(kept.some(([name, open]) => name === 'Lugares' && open === 'true'), `the type the author opened stays open: ${JSON.stringify(kept)}`);
}

test('shell-lateral-9 · S37: the types of Raíces stand on the board\'s 29 px pitch, «Hilos y arcos» gathers the threads and the arcs with each row its own icon, and every type is in sight on a 900 px window', async () => {
  const space = makeSpace({ additions: [['roots', ROOTS]] });
  mkdirSync(path.join(space, 'tidewater/roots/threads'), { recursive: true });
  mkdirSync(path.join(space, 'tidewater/roots/arcs'), { recursive: true });
  writeFileSync(path.join(space, 'tidewater/roots/threads/carta.md'), '---\ntype: Thread\ntitle: La carta\n---\n\nLa carta que Nora guarda.\n');
  writeFileSync(path.join(space, 'tidewater/roots/arcs/regreso.md'), '---\ntype: Arc\ntitle: El regreso\n---\n\nNora vuelve al puerto.\n');
  const app = await launchApp(space);
  try {
    const { browser } = app;
    await sizeViewport(browser, 1440, 900);
    await openWork(browser);
    await page(browser, 'click', 'Raíces', 'navigator');
    const types = () => browser.execute(() => {
      const frame = document.querySelector('nav[aria-label="Navegador del árbol"] .scroll').getBoundingClientRect();
      return [...document.querySelectorAll('nav .group-toggle')].map((toggle) => {
        const box = toggle.getBoundingClientRect();
        return { name: toggle.querySelector('.group-name').textContent.trim(), open: toggle.getAttribute('aria-expanded') === 'true', top: box.top, inSight: box.top >= frame.top && box.bottom <= frame.bottom };
      });
    });
    const found = await eventually(types, (list) => list.some(({ name }) => name === 'Hilos y arcos'), { message: 'the gathered type «Hilos y arcos»' });
    assert.ok(!found.some(({ name }) => name === 'Hilos' || name === 'Arcos'), `threads and arcs share one heading: ${JSON.stringify(found.map(({ name }) => name))}`);
    found.slice(0, -1).forEach((type, at) => {
      if (!type.open) assert.equal(found[at + 1].top - type.top, 29, `«${type.name}» and the next type stand 29 px apart`);
    });
    assert.ok(found.every(({ inSight }) => inSight), `every type is in sight: ${JSON.stringify(found.filter(({ inSight }) => !inSight).map(({ name }) => name))}`);
    // A «+» adds a root of one type: the heading that gathers two has none, not even under the pointer.
    const adds = await browser.execute(() => [...document.querySelectorAll('nav .group-row')].filter((row) => row.querySelector('.group-name').textContent.trim() === 'Hilos y arcos')
      .map((row) => getComputedStyle(row.querySelector('.vv-row-add')).display));
    assert.deepEqual(adds, ['none'], 'no «+» on «Hilos y arcos»');
    await browser.execute(() => [...document.querySelectorAll('nav .group-toggle')].find((toggle) => toggle.textContent.includes('Hilos y arcos')).click());
    const rows = await eventually(() => browser.execute(() => [...document.querySelectorAll('nav [role="group"][aria-label="Hilos y arcos"] .root-row')]
      .map((row) => [row.textContent.trim(), [...row.querySelectorAll('ki-icon')].find((icon) => !icon.closest('.vv-grip'))?.name])), (list) => list.length === 2, { message: 'the thread and the arc under one heading' });
    assert.deepEqual(rows.map(([, icon]) => icon).sort(), ['git-branch', 'route'], `each row keeps its own type's icon: ${JSON.stringify(rows)}`);
  } finally {
    await app.close();
    removeSpace(space);
  }
});

test('shell-lateral-8 · S8: in a narrow window the bar folds the middle levels whole into «…» and still names the work and the open part', () => inPart(async (browser) => {
  await sizeViewport(browser, 960, 800);
  const trail = await eventually(() => browser.execute(() => {
    const box = document.querySelector('header .trail');
    return {
      levels: [...box.querySelectorAll('.level')].map((level) => ({ text: level.textContent.trim(), cut: level.scrollWidth > level.clientWidth + 1 })),
      fold: box.querySelector('.fold')?.getAttribute('aria-label') ?? null,
      fits: box.scrollWidth <= box.clientWidth + 1,
    };
  }), (found) => found.fold !== null && found.fits, { message: 'the middle levels folded' });
  assert.equal(trail.levels[0].text, 'Tidewater');
  assert.equal(trail.levels.at(-1).text, 'Parte (II)');
  assert.deepEqual(trail.levels.slice(1).filter((level) => level.cut), [], 'no level under the work is cut: they fold whole or stay whole');
  assert.match(trail.fold, /Episodio 3/, 'the folded levels are named in its tooltip');
}));

// backlog lateral-views-snap and review X1: the list does not snap, and a row scrolled into view
// (even the last) ends where it was put: whole, below the headings and above the foot of the lateral.
test('shell-lateral-11 · the last rows of Raíces, scrolled into view, end fully visible above the foot of the lateral', async () => {
  const space = makeSpace({ additions: [['roots', ROOTS]] });
  const app = await launchApp(space);
  try {
    const { browser } = app;
    await sizeViewport(browser, 1440, 520);
    await openWork(browser);
    await page(browser, 'click', 'Raíces', 'navigator');
    await eventually(() => browser.execute(() => document.querySelectorAll('nav .group-toggle').length), (count) => count >= 5, { message: 'the types of roots' });
    await browser.execute(() => { for (const toggle of document.querySelectorAll('nav .group-toggle[aria-expanded="false"]')) toggle.click(); });
    await sleep(500);
    const rows = await browser.execute(() => document.querySelectorAll('nav .root-row').length);
    assert.ok(rows >= 4, `roots to scroll to: ${rows}`);
    for (const from of [rows - 1, rows - 2, rows - 3, 1, rows - 1, 3]) {
      await browser.execute((at) => document.querySelectorAll('nav .root-row')[at].scrollIntoView({ block: 'nearest' }), from);
      await sleep(500);
      const seen = await browser.execute((at) => {
        const scroll = document.querySelector('nav[aria-label="Navegador del árbol"] .scroll').getBoundingClientRect();
        const box = document.querySelectorAll('nav .root-row')[at].getBoundingClientRect();
        const list = document.querySelector('nav[aria-label="Navegador del árbol"] .scroll');
        return { top: box.top - scroll.top, bottom: scroll.bottom - box.bottom, at: list.scrollTop, max: list.scrollHeight - list.clientHeight, row: document.querySelectorAll('nav .root-row')[at].textContent.trim().slice(0, 20) };
      }, from);
      assert.ok(seen.top >= -1 && seen.bottom >= -1, `row ${from} is whole inside the list: ${JSON.stringify(seen)}`);
    }
  } finally {
    await app.close();
    removeSpace(space);
  }
});

// Bug review (lateral rows read twice): the words of a row are drawn from a pseudo-element and the whole label is kept as hidden text;
// the drawn ones carry an empty alternative text, so a screen reader hears the name once.
test('shell-lateral-12 · a row of the lateral has one accessible name, not its label twice', () => inPart(async (browser) => {
  const row = await browser.$('nav[aria-label="Navegador del árbol"] .vv-row-open');
  const shown = await browser.execute(() => {
    const open = document.querySelector('nav[aria-label="Navegador del árbol"] .vv-row-open vv-fit-label');
    return { text: open.textContent.trim(), content: getComputedStyle(open, '::before').content };
  });
  assert.match(shown.content, /\/\s*""\s*$/, `the drawn words have an empty alternative text: ${shown.content}`);
  const name = await row.getComputedLabel();
  assert.equal(name, shown.text, `one name, not twice: ${name}`);
}));

// Design review Z5: the chevron at the end of a part's row opens its scenes, and says so in its name and its tooltip.
test('shell-lateral-13 · the chevron at the end of a part with scenes has a name and a tooltip that say what it opens', async (t) => {
  const space = storySpace(t);
  const { browser } = await storyApp(t, space);
  const found = await eventually(() => browser.execute(() => [...document.querySelectorAll('nav .vv-row-scenes')].map((button) => [button.getAttribute('aria-label'), button.getAttribute('title')])),
    (list) => list.length > 0, { message: 'a part with scenes' });
  for (const [label, title] of found) {
    assert.match(label, /^(Mostrar|Ocultar) las escenas de /);
    assert.equal(title, label);
  }
});

/** Runs `ask`, which makes her wait for `command`, chooses the tab `chosen` while it is held, and waits for what she asked for. */
async function chooseMeanwhile(browser, command, ask, chosen) {
  await slow(browser, command, 3000);
  await ask();
  await eventually(() => answersHeld(browser), (held) => held > 0, { message: `the answer of ${command} on its way` });
  await page(browser, 'click', chosen, 'navigator');
  await eventually(() => answersHeld(browser), (held) => held === 0, { message: `the answer of ${command}` });
  await sleep(500);
  assert.equal(await mode(browser), chosen, 'the tab she chose meanwhile stays when what she asked for arrives');
}

const NAME = 'input[aria-label="Nombre de la raíz"]';
const titled = (browser, title) => eventually(() => page(browser, 'editor'), (editor) => editor.exists && editor.title === title, { message: `«${title}» in the centre` });
const escape = (browser) => browser.execute((css) => {
  document.querySelector(css).dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true, cancelable: true }));
}, NAME);

test('shell-lateral-14 · the tab she chooses after Escape on a new root stays when the text arrives, and with nothing pressed the tab follows the text', () => inRoots(async (browser) => {
  await choosePlace(browser);
  await escape(browser);
  await titled(browser, 'Parte (II)');
  await eventually(() => mode(browser), (now) => now === 'Ramas', { message: 'the lateral with the text' });
  await page(browser, 'click', 'Raíces', 'navigator');
  await choosePlace(browser);
  await chooseMeanwhile(browser, 'open_branch', () => escape(browser), 'Raíces');
  await titled(browser, 'Parte (II)');
}));

test('shell-lateral-15 · the tab she chooses while a root is read stays when the root arrives', () => inRoots(async (browser) => {
  await chooseMeanwhile(browser, 'open_root', () => page(browser, 'click', 'Nora Vance', 'navigator'), 'Ramas');
  await titled(browser, 'Nora Vance');
}));

test('shell-lateral-16 · the tab she chooses while a note of the Cuaderno is on its way stays when it arrives', () => inSearch(async ({ browser }) => {
  await searchFor(browser, 'barca');
  await chooseMeanwhile(browser, 'knowledge_view', () => row(browser, 'Notas', 'dblclick'), 'Raíces');
  await eventually(() => browser.execute(() => Boolean(document.querySelector('vv-notes-page'))), Boolean, { message: 'the page of the note' });
}));

test('shell-lateral-4 · «Adelante» after «Atrás» passed over a root that is gone goes to the view she left, with no step through the text under it', async () => {
  const space = makeSpace({ additions: [['roots', ROOTS]] });
  const app = await launchApp(space);
  try {
    const { browser } = app;
    const map = () => browser.execute(() => Boolean(document.querySelector('vv-map main')));
    const part = (title) => eventually(() => page(browser, 'editor'), (editor) => editor.exists && editor.title === title, { message: title });
    await sizeViewport(browser, 1440, 900);
    await openPart(browser);
    await page(browser, 'click', 'Raíces', 'navigator');
    await openRoot(browser, 'Nora Vance');
    await openView(browser, 'Mapa');
    await eventually(map, Boolean, { message: 'the map' });
    await page(browser, 'click', 'Ramas', 'navigator');
    await openBranch(browser, 'Parte (I)');
    await page(browser, 'click', 'Atrás', 'titleBar');
    await eventually(map, Boolean, { message: 'the map again' });
    rmSync(path.join(space, 'tidewater/roots/characters/nora-vance.md'));
    await page(browser, 'click', 'Atrás', 'titleBar');
    await part('Parte (II)');
    await page(browser, 'click', 'Adelante', 'titleBar');
    await eventually(map, Boolean, { message: 'the view she left, at once' });
  } finally {
    await app.close();
    removeSpace(space);
  }
});


test('shell-lateral-17 · in dark, of the headings that stay on top only the lowest draws its edge, however far the list has gone', async () => {
  const space = makeSpace({ additions: [['roots', ROOTS]] });
  const app = await launchApp(space, { appearance: 'dark' });
  try {
    const { browser } = app;
    await sizeViewport(browser, 1440, 520);
    await openWork(browser);
    await page(browser, 'click', 'Raíces', 'navigator');
    await eventually(() => browser.execute(() => document.querySelectorAll('nav .group-toggle').length), (count) => count >= 5, { message: 'the types of roots' });
    await browser.execute(() => { for (const toggle of document.querySelectorAll('nav .group-toggle[aria-expanded="false"]')) toggle.click(); });
    await sleep(500);
    const stuck = () => browser.execute(() => [...document.querySelectorAll('nav [data-stuck]')].map((head) => head.getAttribute('data-stuck')));
    const scrollTo = (at) => browser.execute((at) => { document.querySelector('nav[aria-label="Navegador del árbol"] .scroll').scrollTop = at; }, at);
    await scrollTo(2);
    await eventually(stuck, (marks) => marks.includes('last'), { message: 'the lowest heading on top' });
    await scrollTo(30);
    await sleep(500);
    const marks = await stuck();
    assert.ok(marks.length >= 2, `two headings on top: ${JSON.stringify(marks)}`);
    assert.deepEqual(marks.filter((mark) => mark === 'last'), ['last'], `one edge: ${JSON.stringify(marks)}`);
  } finally {
    await app.close();
    removeSpace(space);
  }
});
