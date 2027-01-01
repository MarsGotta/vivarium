// gdd:outline-view-design-1 — The Escaleta's Recorrido says what it shares with "DocEscaleta.dc.html" as that board draws it, light
// and dark: the head with how much is published, the card with its legend and threads, the stations, the rows under them and the
// open station's parts.
// gdd:outline-view-design-2 — The Escaleta's Tablero says what it shares with "DocEscaletaTablero.dc.html" as that board draws it:
// its bar, its columns, their captions, their cards and «Añadir parte».
//
// gdd:outline-view-design-3 — What is opened on the Escaleta says what it shares with its cell of "EscaletaEstados.dc.html" as that
// cell draws it: who narrates, a new thread, the card of an episode, and a work with no outline yet.
//
// gdd:outline-view-design-4 — What the boards say with a measure: where the sentences of the strip start, the chosen stop, the
// squares, the pencil, the foot of a card being written, and the room inside what opens; and on the Tablero its open card, what
// is carried while a part is dragged, the head that stays and the shape it waits with.
//
// Each test renders the board in WebKit at 1440×900, opens the fixture's Escaleta in the app (fixture "outline-views", invented
// text; four episodes where the boards draw nine) and compares how the words both say are drawn, or the same measures of both.
import assert from 'node:assert/strict';
import { mkdirSync, readdirSync, rmSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { artboardRenderer } from '../support/artboard.mjs';
import { sizeViewport } from '../support/design-page.mjs';
import { chooseWork, commitAt, launchAt } from '../support/resume.mjs';
import { DATED, EP4, NOW, OUTLINE, RESUMED, WORK, inOutline, openOutline, serialSpace } from '../support/outline-views.mjs';
import { matchesMeasures } from '../support/board-ruler.mjs';
import { boards } from '../support/same-words.mjs';
import { removeSpace } from '../support/space.mjs';
import { eventually, page } from '../support/ui.mjs';
import { slow } from '../support/waits.mjs';

/** The fixture's work with no episodes and an empty outline, committed. */
function newWork() {
  const space = serialSpace();
  const branches = path.join(space, WORK, 'branches');
  for (const entry of readdirSync(branches)) rmSync(path.join(branches, entry), { recursive: true });
  writeFileSync(path.join(space, OUTLINE), '---\ntype: Outline\n---\n');
  commitAt(space, 'Sin episodios', new Date(2026, 11, 18, 21, 0, 0));
  return space;
}

const inSpace = (make) => async (appearance, run) => {
  const space = make();
  const app = await launchAt(space, NOW, { appearance });
  try {
    await run({ browser: app.browser, space, app });
  } finally {
    try {
      await app.close();
    } finally {
      removeSpace(space);
    }
  }
};
const withApp = inSpace(serialSpace);

const press = (browser, selector) => eventually(() => browser.execute('const el = document.querySelector(arguments[0]); el?.click(); return Boolean(el)', selector), Boolean, { message: `press ${selector}` });

const openBoard = async ({ browser }) => {
  await browser.execute("[...document.querySelectorAll('vv-view-toggle ki-segment')].find((el) => el.textContent.trim() === 'Tablero').shadowRoot.querySelector('button').click()");
  await eventually(() => inOutline(browser, 'board'), (view) => view !== null && view.columns.length === 4, { message: 'the Tablero' });
};

// The thread tones follow who narrates first: Iris in the boards, Nora in the fixture.
const TONES = { Iris: 'the fixture gives her the second thread tone', Nora: 'the fixture gives her the first thread tone' };
const unwritten = 'unwritten in the fixture, so drawn on the paper (DocEscaleta, data-st="no")';

/** PropBarra, «escaleta» and «tablero» (:64-73): how it is seen, and one more episode 6 after it. */
const bar = {
  within: 'header', drawnWithin: 'header', least: 6,
  measure: ({ all, words, box }) => ({ actions: all('ki-button').map((button) => button.textContent.trim()).join(' | '), 'after the looks': words('Episodio').left - box('.vv-seg').right }),
};

boards('outline-view-design-1 · the Recorrido', withApp, [
  { go: ({ browser }) => openOutline(browser), board: 'DocEscaleta', within: 'vv-doc-outline-view, vv-view-toggle', drawnWithin: 'main, .vv-seg', least: 29,
    but: { ...TONES, 'Víspera': unwritten } },
  { board: 'DocEscaleta', ...bar },
]);

boards('outline-view-design-2 · the Tablero', withApp, [
  { go: async (context) => { await openOutline(context.browser); await openBoard(context); }, board: 'DocEscaletaTablero', within: 'vv-doc-outline-view, vv-view-toggle', drawnWithin: 'main, .vv-seg', least: 13,
    but: { '6 (I) · Nora': unwritten, '7 (I) · Iris': unwritten } },
  { board: 'DocEscaletaTablero', ...bar },
]);

/** How `.vv-toast` draws a notice with something to take back: its icon, and the room of its action and of the edge after it. */
const notice = ({ toast, icon, said, action, pill }, { box, words, css }) => ({
  'the icon': `${icon.getAttribute('name') ?? icon.name} ${box(icon).width} × ${box(icon).height} ${css(icon, 'color')}`,
  'from the words to the action': words(action).left - words(said).right,
  'from the words of the action to the edge': box(toast).right - words(action).right,
  'from the action to the edge': box(toast).right - box(action).right,
  'the action': `${box(pill).height} high, ${css(pill, 'borderTopLeftRadius')}`,
});

/** The notice of a move: the card is named by its title, as DocEscaletaTablero names it. */
const MOVED = '5 (II) · Iris cambia de sitio';
boards('outline-view-design-2 · the notice of a card moved', withApp, [
  {
    go: async (context) => {
      await openOutline(context.browser);
      await openBoard(context);
      await inOutline(context.browser, 'altArrow', RESUMED.slice(WORK.length + 1), 'ArrowDown');
      await eventually(() => inOutline(context.browser, 'board'), (view) => Boolean(view?.toast), { message: 'the passing notice' });
    },
    board: 'DocEscaletaTablero', state: { aviso: MOVED }, within: 'ki-toaster:has(ki-toast)', drawnWithin: '[role="status"]', least: 1, must: [MOVED],
    measures: {
      app: { toast: 'ki-toast >>> [part~=toast]', icon: 'ki-toast ki-icon', said: 'ki-toast', action: 'ki-toast ki-button', pill: 'ki-toast ki-button >>> [part~=button]' },
      drawn: { toast: '.vv-toast', icon: '.vv-toast ki-icon', said: '.vv-toast span', action: '.vv-toast button', pill: '.vv-toast button' },
      read: notice,
    },
  },
]);

boards('outline-view-design-3 · what opens on the Recorrido', withApp, [
  {
    go: async ({ browser }) => {
      await openOutline(browser);
      await press(browser, '.de-part .de-who[data-h="1"]');
    },
    board: 'EscaletaEstados', cell: 'Cambiar quién narra', within: 'vv-outline-narrator ki-menu', least: 2,
  },
  { go: ({ browser }) => press(browser, '.de-new-thread'), board: 'EscaletaEstados', cell: 'Un hilo nuevo', within: '.de-thread', least: 3 },
  { go: ({ browser }) => press(browser, '.de-edit-station'), board: 'EscaletaEstados', cell: 'Editar un episodio', within: '.de-station', least: 3 },
]);

boards('outline-view-design-3 · a work with no outline', inSpace(newWork), [
  {
    go: async ({ browser }) => {
      await chooseWork(browser);
      await page(browser, 'click', 'Escaleta', 'navigator');
      await eventually(() => browser.execute("return Boolean(document.querySelector('.de-empty-work'))"), Boolean, { message: 'the empty state' });
    },
    board: 'EscaletaEstados', cell: 'Obra nueva', within: '.de-empty-work', least: 4,
  },
]);

const EMPTY = `${WORK}/branches/ep5-untitled/branch.md`;

/** The fixture's work with a fifth episode that has no parts yet, committed. */
function withEmptyEpisode() {
  const space = serialSpace();
  mkdirSync(path.dirname(path.join(space, EMPTY)));
  writeFileSync(path.join(space, EMPTY), '---\ntype: Branch\nx-vivarium-level: episode\nstatus: draft\nx-vivarium-order: 5\nx-vivarium-number: 5\n---\n');
  commitAt(space, 'Un episodio sin partes', new Date(2026, 11, 18, 21, 0, 0));
  return space;
}

/** The chosen stop, the squares of the parts and the cards of the open station. */
function standing({ look, below, beside, words, control, box, round }, selector) {
  const root = document.querySelector(selector);
  const stop = root.querySelector('.de-stop[aria-pressed="true"]');
  const squares = [...root.querySelectorAll('.de-parts button')];
  const cards = [...root.querySelectorAll('.de-part')];
  const pencil = cards[0].querySelector('.de-ed');
  const heading = root.querySelector('.de-sec');
  return {
    'the names marked in the sentence': String(root.querySelectorAll('.de-sum .vv-mention').length),
    'the chosen stop': look(stop, 'backgroundColor', 'borderTopLeftRadius'),
    'its name': look(stop.querySelector('.de-ename'), 'color', 'fontWeight'),
    'under its date': look(stop.querySelector('.de-edate'), 'paddingBottom'),
    'the figures, against the foot of the title': look(root.querySelector('.de-stats'), 'alignItems'),
    'between two squares': beside(squares[0].firstElementChild, squares[1].firstElementChild),
    'around a square': look(squares[0], 'padding'),
    'the strip, under its heading': below(heading, cards[0]),
    '«Editar episodio»': control([...heading.querySelectorAll('ki-button')].find((button) => button.textContent.includes('Editar episodio'))),
    'the sentences, under who tells them': [...new Set(cards.map((card) => below(card.querySelector('.vv-pov'), card.querySelector('p'))))].join(' and '),
    'the pencil': control(pencil.querySelector('ki-icon-button')),
    'where the pencil stands': [box(cards[0]).right - box(pencil).right, box(pencil).top - box(cards[0]).top].map(round).join(' and '),
    'the pencil until the pointer comes': look(pencil, 'opacity'),
    'the state, from the foot of the card': round(box(cards[0]).bottom - box(words(cards[0].querySelector('footer'))).bottom),
  };
}

/** A card while its sentence is being written. */
function writing({ look, below, beside, control }, selector) {
  const card = document.querySelector(`${selector} .de-part[data-ed]`);
  const foot = card.querySelector('footer');
  const ways = [...foot.querySelectorAll('ki-button')];
  return {
    'the card': look(card, 'borderTopColor', 'boxShadow'),
    'its foot': ways.map(control).join(', '),
    'between them': beside(ways[0], ways[1]),
    'pulled back': look(foot, 'marginLeft'),
    'the sentence, under who tells it': below(card.querySelector('.vv-pov'), card.querySelector('textarea')),
    'the sentence': look(card.querySelector('textarea'), 'fontSize', 'lineHeight', 'color'),
  };
}

const RECORRIDO = { board: 'DocEscaleta', app: 'vv-outline-recorrido', drawn: '.de-main' };

/** A new thread: its question and the picks. */
function newThread({ look, below, beside, words, box, round }, { field, question, pick, number, mark, buttons }) {
  const all = (selector) => [...document.querySelectorAll(selector)];
  const [first, second] = all(pick);
  const line = document.querySelector(question);
  return {
    'the question, under the name': below(document.querySelector(field), line),
    'the question': look(line, 'fontSize', 'lineHeight', 'color'),
    'the picks, under the question': below(line, first),
    'a pick': round(box(first).width),
    'between two picks': beside(first, second),
    'its number': look(first.querySelector(number), 'fontSize', 'color'),
    'its mark, under the number': below(words(first.querySelector(number)), first.querySelector(mark)),
    'the empty mark': look(first.querySelector(mark), 'width', 'height', 'boxShadow'),
    'the buttons, under the picks': round(box(document.querySelector(buttons)).top - box(first.querySelector(mark)).bottom),
  };
}

/** The card of an episode: its labels and its fields. */
function episodeCard({ look, below, words }, { label, field }) {
  const labels = [...document.querySelectorAll(label)];
  const fields = [...document.querySelectorAll(field)];
  return {
    'a field, under its label': below(words(labels[0]), fields[0]),
    'a label, under the field before': below(fields[0], words(labels[1])),
    'a label': look(labels[0], 'fontSize', 'fontWeight', 'color'),
  };
}

/** An episode with no parts. */
function noParts({ look, below, beside, words, box, round }, { heading, room, button }) {
  const gap = document.querySelector(room);
  const add = document.querySelector(button);
  return {
    'the room, under the heading': below(document.querySelector(heading), gap),
    'its edge': look(gap, 'borderTopStyle', 'borderTopColor', 'borderTopLeftRadius', 'color'),
    'the question, inside it': [box(words(gap)).left - box(gap).left, box(words(gap)).top - box(gap).top].map(round).join(' and '),
    'the button, under the question': below(words(gap), add),
    'the button, against the question': round(box(add).left - box(words(gap)).left),
  };
}

/** A work with no outline yet. */
function newOutline({ look, below, words, box, round, control }, { room, title, body, button }) {
  const all = document.querySelector(room);
  const icon = all.querySelector('ki-icon');
  const ways = [...all.querySelectorAll('ki-button')];
  return {
    'its width': round(box(all).width),
    'the title, under the icon': below(icon, words(document.querySelector(title))),
    'the title': look(document.querySelector(title), 'fontSize', 'fontWeight'),
    'the sentence, under the title': below(words(document.querySelector(title)), words(document.querySelector(body))),
    'the sentence': look(document.querySelector(body), 'fontSize', 'lineHeight', 'color'),
    'the buttons, under the sentence': below(document.querySelector(body), ways[0]),
    'the buttons': ways.map(control).join(', '),
  };
}

/** The question of a move that breaks the order of the days. */
function brokenDays({ look, below, beside, words, control, box, round }, { title, text, ring, line, button }) {
  const all = (selector) => [...document.querySelectorAll(selector)];
  const heading = document.querySelector(title.host ?? title);
  const said = title.host ? heading.shadowRoot.querySelector(title.part) : heading;
  const ways = all(button);
  const rings = all(ring);
  return {
    'the title': look(said, 'fontSize', 'fontWeight', 'fontFamily'),
    'the text, under the title': below(words(said), words(document.querySelector(text))),
    'the text': look(document.querySelector(text), 'fontSize', 'lineHeight', 'color'),
    'the choices, under the text': below(words(document.querySelector(text)), rings[0]),
    'the ring of what is chosen': look(rings[0], 'width', 'borderTopWidth', 'borderTopColor'),
    'the other ring': look(rings[1], 'width', 'borderTopWidth', 'borderTopColor'),
    'a choice, beside its ring': beside(rings[0], all(line)[0]),
    'one choice, under the other': round(box(rings[1]).top - box(rings[0]).top),
    'the buttons': ways.map(control).join(', '),
    'between them': beside(ways[0], ways[1]),
    'against the text': round(box(ways[0]).left - box(words(document.querySelector(text))).left),
  };
}

/** The columns of the Tablero with every card closed. */
function columns({ look, hovered, below, beside, box, round }, { scroll, card, empty }) {
  const cols = [...document.querySelectorAll('.dt-col')];
  const inCol = (selector) => [...cols[1].querySelectorAll(selector)];
  const cards = inCol(card);
  const add = cols[1].querySelector('.dt-add');
  const bare = [...document.querySelectorAll('.dt-card p')].find((line) => line.textContent.trim() === empty);
  const loose = document.querySelector('.dt-card[draggable="true"]');
  return {
    'captions over the cards': document.querySelectorAll('.dt-cap').length,
    'what a card holds': [...new Set([...cards[0].querySelectorAll('h3, p, .vv-ini')].map((el) => el.localName))].join(', '),
    'the first card, under the name of its column': below(inCol('.dt-colh')[0], cards[0]),
    'between two cards': below(cards[0], cards[1]),
    'between two columns': beside(cols[0], cols[1]),
    'a card with nothing said': look(bare, 'fontSize', 'lineHeight', 'color'),
    'a card under the pointer': hovered(cards[0], 'boxShadow').replace(/rgba\([^)]*\)/, ''),
    'the pointer over what can be moved': look(loose, 'cursor'),
    '«Añadir»': `${round(box(add).width)} · ${look(add, 'height', 'padding', 'borderTopLeftRadius', 'color')}`,
    '«Añadir» under the pointer': hovered(add, 'backgroundColor', 'color'),
    'what scrolls': look(document.querySelector(scroll), 'overflowX', 'overflowY', 'overscrollBehaviorY'),
  };
}

/** A card of the Tablero, open. */
function openCard({ look, below, beside, control, box, round }, selector) {
  const card = document.querySelector(selector);
  const field = card.querySelector('textarea');
  const under = card.querySelector('.dt-x');
  const chips = [...under.querySelectorAll('.vv-chip')];
  const ways = [...under.querySelectorAll('ki-button')];
  return {
    'the card': look(card, 'borderTopColor', 'boxShadow'),
    'its name says who tells it': card.querySelector('h3').textContent.includes(' · '),
    'the field, under the name': below(card.querySelector('h3'), field),
    'the field': `${round(box(field).height)} · ${look(field, 'fontSize', 'lineHeight', 'color')}`,
    'who narrates and the ways out': look(under, 'marginTop', 'paddingTop', 'borderTopWidth', 'borderTopStyle', 'borderTopColor'),
    'the names to press': chips.every((chip) => ['true', 'false'].includes(chip.getAttribute('aria-pressed') ?? 'false')),
    'a name': look(chips[0], 'height', 'fontSize', 'padding', 'backgroundColor', 'color'),
    'the name of who tells it': look(chips.find((chip) => chip.getAttribute('aria-pressed') === 'true'), 'backgroundColor', 'color'),
    'between two names': beside(chips[0], chips[1]),
    'the ways out': ways.map(control).join(', '),
    'under the names': below(chips.at(-1), ways[0]),
    'pulled to the edges': [box(ways[0]).left - box(under).left, box(under).right - box(ways[1]).right].map(round).join(' and '),
    'the line that parts them, the whole card wide': round(box(card).width - box(under).width),
    'the room under them': round(box(card).bottom - box(under).bottom),
    'the name': look(card.querySelector('h3'), 'fontSize', 'fontWeight', 'color'),
  };
}

/** A part carried over another, on the Tablero. */
function carried({ look, below, round, box }, { left, copy, gap, next }) {
  const at = (selector) => document.querySelector(selector);
  const { a, b } = new DOMMatrix(getComputedStyle(at(copy)).transform);
  return {
    'the card that stays': look(at(left), 'opacity'),
    // Where it is, the pointer says.
    'how much what the pointer carries is turned': round(Math.atan2(b, a) * (180 / Math.PI)),
    'what the pointer carries': look(at(copy), 'boxShadow', 'borderLeftColor'),
    'where it would go': `${round(box(at(gap)).height)} · ${look(at(gap), 'borderTopStyle', 'borderTopColor', 'borderTopLeftRadius', 'backgroundColor')}`,
    'against the card under it': below(at(gap), at(next)),
  };
}

/** The Tablero on its way. */
function coming({ look, below, beside, box, round, size }, { head, column, slip }) {
  const top = document.querySelector(head);
  const cols = [...document.querySelectorAll(column)];
  const slips = [...cols[0].querySelectorAll(slip)];
  const bones = (el) => [...el.querySelectorAll('.vv-sk')].map(size).join(', ');
  return {
    'its head': `${round(box(top).height)} · ${look(top, 'backgroundColor', 'borderBottomWidth', 'borderBottomColor')}`,
    'in its head': bones(top),
    'the first piece, from the corner': [box(top.querySelector('.vv-sk')).left - box(top).left, box(top.querySelector('.vv-sk')).top - box(top).top].map(round).join(' and '),
    'the cards of each column': cols.map((col) => col.querySelectorAll(slip).length).join(' '),
    'a column': `${round(box(cols[0]).width)} · ${round(box(cols[0]).left - box(top).left)} · ${below(top, cols[0])}`,
    'between two columns': beside(cols[0], cols[1]),
    'its name': size(cols[0].querySelector('.vv-sk')),
    'the first card, under it': below(cols[0].querySelector('.vv-sk'), slips[0]),
    'between two cards': below(slips[0], slips[1]),
    'a card': `${size(slips[0])} · ${look(slips[0], 'backgroundColor', 'borderTopColor', 'borderLeftWidth', 'borderLeftColor', 'borderTopLeftRadius')}`,
    'in a card': bones(slips[0]),
    'between its lines': [...slips[0].querySelectorAll('.vv-sk')].slice(1).map((line, at) => below(slips[0].querySelectorAll('.vv-sk')[at], line)).join(' and '),
  };
}

const CELL = '[data-chosen] .gi-f';
/** What opens on the Escaleta, with where each side keeps its pieces: the app's, then the board's. */
const OPENED = {
  thread: {
    board: 'EscaletaEstados', cell: 'Un hilo nuevo', read: newThread,
    app: { field: '.de-thread .de-input', question: '.de-thread p', pick: '.de-pick', number: '.vv-meta', mark: '.de-mk', buttons: '.de-thread .de-buttons' },
    drawn: { field: `${CELL} .vv-ar-inp`, question: `${CELL} > p`, pick: `${CELL} > p + div > span`, number: '.vv-meta', mark: '.de-mk', buttons: `${CELL} > div:last-child` },
  },
  episode: {
    board: 'EscaletaEstados', cell: 'Editar un episodio', read: episodeCard,
    app: { label: '.de-station label', field: '.de-station .de-input' }, drawn: { label: `${CELL} .vv-ar-lab`, field: `${CELL} .vv-ar-inp` },
  },
  empty: {
    board: 'EscaletaEstados', cell: 'Un episodio sin partes', read: noParts,
    app: { heading: '.de-sec', room: '.de-nothing', button: '.de-nothing ki-button' }, drawn: { heading: `${CELL} h2`, room: `${CELL} h2 + div`, button: `${CELL} ki-button` },
  },
  days: {
    board: 'EscaletaEstados', cell: 'Rompe el orden de los días', read: brokenDays,
    app: { title: { host: 'ki-dialog.dt-ask', part: '[part="heading"]' }, text: '.dt-ask p', ring: '.dt-ask .vv-ar-r > i', line: '.dt-ask .vv-ar-r > span', button: '.dt-ask ki-button' },
    drawn: { title: `${CELL} > b`, text: `${CELL} > p`, ring: `${CELL} .vv-ar-r > i`, line: `${CELL} .vv-ar-r > div`, button: `${CELL} ki-button` },
  },
  work: {
    board: 'EscaletaEstados', cell: 'Obra nueva', read: newOutline,
    app: { room: '.de-empty-work', title: '.de-empty-work h1', body: '.de-empty-work p' }, drawn: { room: `${CELL} > div`, title: `${CELL} b`, body: `${CELL} span` },
  },
};

/** Runs `steps` in the app of `space` with the boards at hand, in each appearance: every step is tried, so one run names all that differs. */
function measured(name, make, steps) {
  for (const appearance of ['light', 'dark']) {
    test(`outline-view-design-4 · ${name} stands as drawn, in ${appearance}`, () => inSpace(make)(appearance, async (context) => {
      const renderer = await artboardRenderer();
      const wrong = [];
      const same = (what, asked) => matchesMeasures(context.browser, renderer, what, { dark: appearance === 'dark', ...asked }).catch((error) => wrong.push(error.message));
      try {
        await sizeViewport(context.browser, 1440, 900);
        await steps({ ...context, same });
      } finally {
        await renderer.close();
      }
      assert.equal(wrong.join('\n'), '');
    }));
  }
}

measured('the open station', withEmptyEpisode, async ({ browser, same }) => {
  await openOutline(browser);
  await same('the Recorrido', { ...RECORRIDO, read: standing });
  const tops = await browser.execute(() => [...document.querySelectorAll('.de-stop .de-dot')].map((dot) => Math.round(dot.getBoundingClientRect().top)));
  assert.equal(new Set(tops).size, 1, `an episode with no day stands off the line of the others: ${tops}`);
  await press(browser, '.de-part[data-cur] .de-say');
  await same('a sentence being written', { ...RECORRIDO, read: writing, state: { sel: 3, ed: 9 } });
  await browser.keys('Escape');
  await inOutline(browser, 'station', `${EMPTY.slice(WORK.length + 1)}`);
  await eventually(() => browser.execute("return Boolean(document.querySelector('.de-nothing'))"), Boolean, { message: 'the episode with no parts' });
  await same('an episode with no parts', OPENED.empty);
});

measured('what opens on the Recorrido', serialSpace, async ({ browser, same }) => {
  await openOutline(browser);
  await press(browser, '.de-new-thread');
  await same('a new thread', OPENED.thread);
  await press(browser, '.de-thread .de-buttons ki-button:last-child');
  await press(browser, '.de-edit-station');
  await same('the card of an episode', OPENED.episode);
  await eventually(() => browser.execute(() => {
    const card = document.querySelector('.de-station').getBoundingClientRect();
    const pane = document.querySelector('.de-station').closest('main').getBoundingClientRect();
    return Math.max(0, Math.round(card.bottom - pane.bottom)) + Math.max(0, Math.round(pane.top - card.top));
  }), (points) => points === 0, { timeout: 3000, message: 'the whole card of the episode in view' });
  const heights = () => browser.execute(() => [...document.querySelectorAll('.de-actions ki-button')].map((button) => button.getBoundingClientRect().height));
  const asDrawn = await heights();
  await sizeViewport(browser, 960, 600);
  assert.deepEqual(await heights(), asDrawn, 'an action over the parts breaks its words in two lines in the narrowest window');
});

const TABLERO = { board: 'DocEscaletaTablero' };
const EMPTY_CARD = 'Sin resumen todavía.';
/** The parts of the fixture the Tablero is tried with: one still to write, in chapter 7, and the one being written. */
const LOOSE = `${EP4.slice(WORK.length + 1)}/ch-07-iris/part-1.md`;
const OPEN = RESUMED.slice(WORK.length + 1);
const cardOf = (unit) => `.dt-card[data-unit="${unit}"]`;

measured('the Tablero', serialSpace, async (context) => {
  const { browser, same } = context;
  await openOutline(browser);
  await openBoard(context);
  await same('the columns', { ...TABLERO, read: columns, app: { scroll: '.dt-scroll', card: '.dt-card', empty: EMPTY_CARD }, drawn: { scroll: '.dt-scroll', card: '.dt-card', empty: EMPTY_CARD } });
  await press(browser, `${cardOf(OPEN)} .de-say`);
  await same('an open card', { ...TABLERO, read: openCard, state: { on: 17 }, app: '.dt-card[data-ed]', drawn: '.dt-card[data-on]' });
  await browser.keys('Escape');
  // The picture the pointer carries is taken as the press begins to drag: the test keeps it where it was laid.
  await browser.execute((from, over) => {
    DataTransfer.prototype.setDragImage = (picture) => document.querySelector('.dt-board').append(Object.assign(picture.cloneNode(true), { id: 'carried' }));
    const at = document.querySelector(over).getBoundingClientRect();
    const dataTransfer = new DataTransfer();
    const send = (selector, type) => document.querySelector(selector).dispatchEvent(new DragEvent(type, { bubbles: true, cancelable: true, dataTransfer, clientX: at.left + 10, clientY: at.top + 2 }));
    send(from, 'dragstart');
    send(over, 'dragover');
  }, cardOf(LOOSE), cardOf(OPEN));
  await eventually(() => browser.execute("return Boolean(document.querySelector('.dt-drop') && document.querySelector('.dt-card[data-drag]'))"), Boolean, { message: 'the part over another' });
  await browser.pause(200);
  await same('a part carried over another', {
    board: 'EscaletaEstados', cell: 'Arrastrar en el Tablero', read: carried,
    app: { left: '.dt-card[data-drag]', copy: '#carried .dt-card', gap: '.dt-drop', next: cardOf(OPEN) },
    drawn: { left: `${CELL} .dt-card`, copy: `${CELL} .dt-card[data-drag]`, gap: `${CELL} .dt-drop`, next: `${CELL} .dt-drop + .dt-card` },
  });
});

measured('the head of the Tablero, over columns longer than the window,', serialSpace, async (context) => {
  const { browser } = context;
  await openOutline(browser);
  await openBoard(context);
  await sizeViewport(browser, 1100, 420);
  const seen = await browser.execute(() => {
    const at = (selector) => Math.round(document.querySelector(selector).getBoundingClientRect().top);
    const scroll = document.querySelector('.dt-scroll');
    const pane = scroll.closest('main');
    const before = at('.dt-top');
    scroll.scrollTop = 200;
    scroll.scrollLeft = 100;
    return { moved: scroll.scrollTop > 0, head: at('.dt-top') - before, pane: pane.scrollHeight - pane.clientHeight, foot: Math.round(pane.getBoundingClientRect().bottom - scroll.getBoundingClientRect().bottom) };
  });
  assert.deepEqual(seen, { moved: true, head: 0, pane: 0, foot: 0 });
});

measured('the Tablero on its way', serialSpace, async (context) => {
  const { browser, same } = context;
  await openOutline(browser);
  await openBoard(context);
  await page(browser, 'click', 'Parte (II)', 'navigator');
  await eventually(() => browser.execute("return !document.querySelector('vv-outline-board')"), Boolean, { message: 'another document' });
  await slow(browser, 'document_view', 8000);
  await page(browser, 'click', 'Escaleta', 'navigator');
  await eventually(() => browser.execute("return document.querySelectorAll('vv-document-frame .slip').length"), (slips) => slips > 0, { message: 'the shape of the Tablero' });
  await same('the shape of what comes', {
    ...TABLERO, read: coming, props: { cargando: true },
    app: { head: 'vv-document-frame .bar', column: 'vv-document-frame .lanes > .column', slip: '.slip' },
    drawn: { head: '.dt-main[aria-busy] .dt-top', column: '.dt-main[aria-busy] .dt-col', slip: '.dt-card' },
  });
});

measured('the question of a move that breaks the days', serialSpace, async (context) => {
  const { browser, same } = context;
  await openOutline(browser);
  await openBoard(context);
  await inOutline(browser, 'drag', DATED.slice(WORK.length + 1), `${EP4.slice(WORK.length + 1)}/branch.md`);
  await eventually(() => inOutline(browser, 'board'), (view) => view.asking !== null, { message: 'the question' });
  await same('the question', OPENED.days);
});

measured('a work with no outline', newWork, async ({ browser, same }) => {
  await chooseWork(browser);
  await page(browser, 'click', 'Escaleta', 'navigator');
  await eventually(() => browser.execute("return Boolean(document.querySelector('.de-empty-work'))"), Boolean, { message: 'the empty state' });
  await same('a new work', OPENED.work);
});
