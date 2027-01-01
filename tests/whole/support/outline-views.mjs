// What the Escaleta's view checks (outline-view-1 to outline-view-9, and their design checks) share: Tidewater as a serial of
// four episodes with invented text (fixture "fixtures/outline-views": the first two published, the third being written, the
// fourth still to write, with points of view, eves, threads and an outline written in the shapes the views recognise), a
// small book of poems for the Índice, and the page helpers that read the Recorrido and the Tablero as the author sees them.
//
// The page helpers are sent to the app as plain source, like ui.mjs's: they count only what is on screen.
import { mkdirSync, utimesSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { git, makeSpace, snapshot } from './space.mjs';
import { commitAt } from './resume.mjs';
import { eventually, finishAnimations, openWork, page } from './ui.mjs';

export const WORK = 'tidewater';
export const OUTLINE = `${WORK}/outline.md`;
export const EP3 = `${WORK}/branches/ep3-harvest-festival`;
export const EP4 = `${WORK}/branches/ep4-the-storm`;
/** The part being written: where the author resumes. */
export const RESUMED = `${EP3}/ch-05-iris/part-2.md`;
/** A part that says its own day, 12 October 1986, in episode 3 (11 October). */
export const DATED = `${EP3}/ch-05-iris/part-3.md`;
export const NOW = new Date(2026, 11, 19, 10, 0, 0);

/** Tidewater as the fixture's serial, committed, with the second part of chapter 5 written last. */
export function serialSpace() {
  const space = makeSpace({ additions: [['outline-views/tidewater', WORK]] });
  git(space, 'config', 'user.name', 'Lía Montero');
  git(space, 'config', 'user.email', 'lia@example.invalid');
  const long = new Date(2026, 10, 1, 9, 0, 0);
  for (const file of Object.keys(snapshot(path.join(space, WORK, 'branches')))) {
    utimesSync(path.join(space, WORK, 'branches', file), long, long);
  }
  const written = new Date(2026, 11, 18, 19, 40, 0);
  utimesSync(path.join(space, RESUMED), written, written);
  commitAt(space, 'La escaleta', new Date(2026, 11, 18, 20, 0, 0));
  return space;
}

const POEM = (order, status, body) => `---\ntype: Branch\nx-vivarium-level: poema\nstatus: ${status}\nx-vivarium-order: ${order}\n---\n\n${body}\n`;

/** A book of poems in the space, «Casa de sal»: two collections, poems published and still to write, and two motifs. */
export function poemsSpace() {
  const space = makeSpace();
  const work = path.join(space, 'casa-de-sal');
  const files = {
    'index.md': '---\nokf_version: "0.3"\ntitle: Casa de sal\nx-vivarium-kit: poetry\nx-vivarium-form: collection\n---\n\nPoemas de una casa que se queda vacía.\n',
    'roots/motifs/la-ventana.md': '---\ntype: Motif\ntitle: La ventana\n---\n\nLa ventana de la cocina.\n',
    'roots/motifs/el-frio.md': '---\ntype: Motif\ntitle: El frío\n---\n\nEl frío que entra.\n',
    'branches/cajas/branch.md': '---\ntype: Branch\nx-vivarium-level: coleccion\ntitle: Las cajas\nx-vivarium-order: 1\n---\n',
    'branches/cajas/primero.md': POEM(1, 'stable', 'Abro La ventana  \ny no entra nadie.'),
    'branches/cajas/segundo.md': POEM(2, 'stable', 'Las cajas esperan  \njunto a la puerta.'),
    'branches/hielo/branch.md': '---\ntype: Branch\nx-vivarium-level: coleccion\ntitle: El hielo\nx-vivarium-order: 2\n---\n',
    'branches/hielo/tercero.md': POEM(1, 'draft', 'El frío  \nse queda a dormir.'),
    'branches/hielo/cuarto.md': POEM(2, 'draft', ''),
    'outline.md': '---\ntype: Outline\n---\n\n# Índice\n\nTreinta poemas sobre una casa que se queda vacía, de La ventana a El frío.\n\n## Las cajas\n\nLa ventana abre el libro.\n\n## El hielo\n\nEl frío lo cierra.\n',
  };
  for (const [file, source] of Object.entries(files)) {
    mkdirSync(path.dirname(path.join(work, file)), { recursive: true });
    writeFileSync(path.join(work, file), source);
  }
  commitAt(space, 'El índice', new Date(2026, 11, 18, 20, 0, 0));
  return space;
}

/** Opens the work and its outline from the top of the lateral, which opens in its Vista, and waits for the Recorrido. */
export async function openOutline(browser, { work = 'Tidewater', name = 'Escaleta' } = {}) {
  await openWork(browser, work);
  await page(browser, 'click', name, 'navigator');
  return eventually(() => inOutline(browser, 'recorrido'), (view) => view !== null && view.stations.length > 0, { timeout: 15_000, message: 'the Recorrido of the outline' });
}

/** Reads the Escaleta's views as the author sees them. */
export function outlineHelpers() {
  const norm = (s) => String(s ?? '').replace(/\s+/g, ' ').trim();
  const shown = (el) => {
    if (!el || !el.isConnected || !el.getClientRects().length) return false;
    for (let a = el; a; a = a.parentElement || (a.getRootNode && a.getRootNode().host)) {
      const cs = getComputedStyle(a);
      if (cs.display === 'none' || cs.visibility === 'hidden') return false;
    }
    return true;
  };
  const text = (el) => (el ? norm(el.innerText ?? el.textContent) : null);
  const all = (root, selector) => [...root.querySelectorAll(selector)].filter(shown);
  const row = (root, selector) => {
    const grid = all(root, selector)[0];
    if (!grid) return null;
    const [label, ...cells] = [...grid.children];
    return { label: text(label), cells };
  };
  const card = (unit) => [...document.querySelectorAll(`[data-unit="${CSS.escape(unit)}"]`)].find(shown) || null;
  return {
    recorrido() {
      const root = [...document.querySelectorAll('vv-outline-recorrido')].find((el) => el.isConnected);
      if (!root || !all(root, '.de-card').length) return null;
      const groups = row(root, '.de-groups');
      const eves = row(root, '.de-eves');
      const units = row(root, '.de-units');
      return {
        title: text(root.querySelector('.de-title')),
        premise: text(root.querySelector('.de-sum')),
        mentions: all(root, '.de-sum .vv-mention').map(text),
        published: text(root.querySelector('.de-pub')),
        legend: text(root.querySelector('.de-legend')),
        chips: all(root, '.de-chips .vv-chip[aria-pressed]').map((el) => [text(el), el.getAttribute('aria-pressed')]),
        stopsLabel: text(root.querySelector('.de-stops .de-lbl')),
        stations: all(root, '.de-stop').map((el) => ({
          id: el.getAttribute('data-station'),
          name: text(el.querySelector('.de-ename')),
          day: text(el.querySelector('.de-edate')),
          state: el.querySelector('.de-dot')?.getAttribute('data-st'),
          here: Boolean(el.querySelector('.de-here')),
          selected: el.classList.contains('de-sel'),
        })),
        groups: groups && { label: groups.label, cells: groups.cells.map((cell) => all(cell, '.de-cap').map((cap) => [text(cap), cap.getAttribute('data-h')])) },
        eves: eves && { label: eves.label, cells: eves.cells.map(text) },
        lines: all(root, '.de-line').map((line) => ({
          name: text(line.querySelector('.de-lbl b')),
          marks: [...line.querySelectorAll('.de-lane')].map((lane) => (lane.querySelector('.de-key') ? 'key' : lane.querySelector('.de-mk')?.getAttribute('data-v') ?? '')),
        })),
        units: units && { label: units.label, cells: units.cells.map((cell) => [...cell.querySelectorAll('.de-unit')].map((unit) => [unit.getAttribute('aria-label'), unit.querySelector('.de-sq').getAttribute('data-st')])) },
        open: text(root.querySelector('.de-sec h2')),
        strip: all(root, '.de-part').map((part) => ({
          id: part.getAttribute('data-unit'),
          title: text(part.querySelector('h3')),
          pov: text(part.querySelector('.vv-pov')),
          line: text(part.querySelector('p')),
          changed: part.hasAttribute('data-changed'),
          foot: text(part.querySelector('footer')),
          state: part.getAttribute('data-st'),
          current: part.hasAttribute('data-cur'),
        })),
        rules: all(root, '.de-rule').map(text),
        rulesButton: text(root.querySelector('.de-rules-button')),
        notes: [...document.querySelectorAll('vv-doc-outline-view vv-doc-notes .note')].filter(shown).map(text),
        board: Boolean(document.querySelector('vv-outline-board')),
      };
    },
    board() {
      const root = [...document.querySelectorAll('vv-outline-board')].find((el) => el.isConnected);
      if (!root) return null;
      return {
        title: text(root.querySelector('.dt-title')),
        hint: text(root.querySelector('.dt-hint')),
        hide: text(root.querySelector('.dt-hide')),
        columns: all(root, '.dt-col').map((col) => ({
          id: col.getAttribute('data-station'),
          head: text(col.querySelector('.dt-colh')),
          caps: all(col, '.dt-cap').map(text),
          cards: all(col, '.dt-card').map((el) => ({
            id: el.getAttribute('data-unit'),
            title: text(el.querySelector('h3')),
            line: text(el.querySelector('p')),
            who: all(el, '.vv-ini').map(text),
            tone: el.getAttribute('data-h'),
            state: el.getAttribute('data-st'),
            draggable: el.getAttribute('draggable'),
          })),
          add: text(col.querySelector('.dt-add')),
        })),
        asking: ((dialog) => dialog && norm(`${dialog.getAttribute('heading') ?? dialog.heading} ${dialog.textContent}`))([...document.querySelectorAll('ki-dialog.dt-ask')].find((el) => el.isConnected)) ?? null,
        failed: text(document.querySelector('vv-doc-outline-view .failed')),
        toast: text([...document.querySelectorAll('ki-toast')].find(shown) ?? null),
      };
    },
    /** Drags the unit `from` over `to` (a unit's card, a group's caption or a station's column) and lets it go there. */
    async drag(from, to, side) {
      const source = card(from);
      if (!source) throw new Error(`no card ${from}`);
      const dataTransfer = new DataTransfer();
      const send = (el, type, at = {}) => el.dispatchEvent(new DragEvent(type, { bubbles: true, cancelable: true, composed: true, dataTransfer, ...at }));
      send(source, 'dragstart');
      // The name of a group with no card to drop beside stands only while something is dragged: it is looked for now.
      const place = () => card(to) || document.querySelector(`[data-group="${CSS.escape(to)}"]`) || document.querySelector(`.dt-col[data-station="${CSS.escape(to)}"]`);
      for (let waited = 0; !place() && waited < 5000; waited += 20) await new Promise((resolve) => setTimeout(resolve, 20));
      const target = place();
      if (!target) throw new Error(`no place ${to}`);
      const r = target.getBoundingClientRect();
      const at = { clientX: r.left + 10, clientY: side === 'before' ? r.top + 2 : side === 'after' ? r.bottom - 2 : r.top + r.height / 2 };
      send(target, 'dragover', at);
      send(target, 'drop', at);
      send(source, 'dragend');
      return true;
    },
    /** Focuses the unit's card and presses ⌥ with an arrow. */
    altArrow(unit, key) {
      const el = card(unit);
      el.focus();
      el.dispatchEvent(new KeyboardEvent('keydown', { key, altKey: true, bubbles: true, cancelable: true, composed: true }));
      return true;
    },
    /** Presses a button of the question a move asks about the date: «Deshacer» or «Listo». */
    answer(which) {
      const dialog = [...document.querySelectorAll('ki-dialog.dt-ask')].find((el) => el.isConnected);
      const button = dialog?.querySelector(which === 'undo' ? '.dt-undo' : '.dt-confirm');
      if (!button) throw new Error('no question about the chronology');
      button.click();
      return true;
    },
    /** Presses a control of the views by its words: a button, a chip or a segment. */
    press(words) {
      const scope = document.querySelector('vv-doc-outline-view');
      const said = (el) => norm(el.textContent) || norm(el.getAttribute('label'));
      const names = (el) => [said(el), norm(el.getAttribute('aria-label'))];
      const found = [...scope.querySelectorAll('button, ki-button, ki-icon-button')].filter(shown).find((el) => names(el).some((name) => name === words || (name && name.startsWith(words))));
      if (!found) throw new Error(`nothing reads "${words}"`);
      found.click();
      return true;
    },
    /** Hides or shows a thread from its chip. */
    pickLine(name) {
      const chip = [...document.querySelectorAll('.de-chips .vv-chip')].filter(shown).find((el) => norm(el.textContent) === name);
      if (!chip) throw new Error(`no thread "${name}" to pick`);
      chip.click();
      return true;
    },
    /** A double click on a unit's card, as the author opens it. */
    dblclick(unit) {
      const el = card(unit);
      el.scrollIntoView({ block: 'center' });
      const r = el.getBoundingClientRect();
      el.dispatchEvent(new MouseEvent('dblclick', { bubbles: true, cancelable: true, composed: true, clientX: r.left + 12, clientY: r.top + 12, view: window, detail: 2 }));
      return true;
    },
    /** Opens a station's units below the Recorrido. */
    station(id) {
      document.querySelector(`.de-stop[data-station="${CSS.escape(id)}"]`).click();
      return true;
    },
    navigatorOutline() {
      return text(document.querySelector('[data-document="outline"]'));
    },
  };
}

const SOURCE = `(${outlineHelpers.toString()})()`;
const FINISH = `(${finishAnimations.toString()})();`;

/** Runs one of the outline's page helpers in the app. */
export const inOutline = (browser, name, ...args) => browser.execute(`${FINISH} const O = ${SOURCE}; return O[${JSON.stringify(name)}].apply(null, arguments);`, ...args);

/** The author's files: everything but what the app keeps in `.vivarium/`. */
export const authorFiles = (space) => Object.fromEntries(Object.entries(snapshot(space)).filter(([name]) => !name.includes('.vivarium/')));
