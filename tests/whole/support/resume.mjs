// What the resume checks (resume-1 to resume-9) share: a prepared work with its "where-we-are.md", a git
// history whose commits are made on the dates a scenario names, the times of the branch files, the clock the
// debug build reads, and what the author sees: the "Dónde estamos" section, the offer "Seguir en…", the
// navigator's mark and the cursor.
//
// Every moment is a moment of the Mac's local time (new Date(2026, 11, day, hour, minute)), so the checks
// say the same on any Mac, whatever its time zone. The debug build alone reads VIVARIUM_DEBUG_NOW, an ISO 8601
// date and time with the Mac's offset ("2026-12-09T22:30:00+01:00"), the way it reads VIVARIUM_DEBUG_APPEARANCE;
// the installed app has no such setting.
import { execFileSync } from 'node:child_process';
import { readdirSync, rmSync, statSync, utimesSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { launchApp } from './app.mjs';
import { CHAPTER_5, PART_2 } from './paths.mjs';
import { git, makeSpace } from './space.mjs';
import { eventually, finishAnimations, page, waitForLibrary } from './ui.mjs';

export { PART_2 };
export const WORK = 'tidewater';
export const WHERE = `${WORK}/where-we-are.md`;
export const PART_1 = `${CHAPTER_5}/part-1.md`;
export const BRANCHES = `${WORK}/branches`;

/** The text of "Dónde estamos" the scenarios use, and the one the close of part 1 saved. */
export const TEXT = 'Nora no suelta las cartas; Iris ha visto el cordel asomar del abrigo.';
export const OLDER_TEXT = 'Nora no suelta las cartas; Iris no se ha fijado en nada.';
export const CLOSE_PART_2 = 'Ciclo cerrado: capítulo 5, parte II';
export const CLOSE_PART_1 = 'Ciclo cerrado: capítulo 5, parte I';

/** What each part opens with, and the prose each shows in the editor, paragraph by paragraph. */
export const PROSE_2 = [
  'El muelle olía a sal y a gasóleo frío de la noche. Iris caminaba delante, con las manos hundidas en el chaquetón, y Nora contaba las barcas amarradas como quien cuenta deudas pendientes.',
  '—No hace falta que te quedes —dijo Nora.',
  '—Me quedo.',
  'Durante un rato solo se oyó el agua contra los pilotes. En el bar del puerto alguien silbaba una canción con una tristeza que no era suya.',
];
export const PROSE_1 = [
  'Iris dejó el farol junto a la verja y no lo apagó, como si pensara bajar la cuesta otra vez antes de que amaneciera.',
  'Nora la esperaba en la cocina, con la radio encendida y el volumen tan bajo que solo se oía el zumbido.',
  '—Llegas tarde —dijo sin volverse.',
];

// ── The clock ───────────────────────────────────────────────────────────────────────────────────

/** A moment of December 2026 in the Mac's local time. */
export const at = (day, hour = 0, minute = 0) => new Date(2026, 11, day, hour, minute, 0);

/** Wednesday 9 December 2026 at 22:30, the clock of the feature's Background. */
export const NOW = at(9, 22, 30);

/** Long before every moment a scenario names: what the files no scenario mentions were last changed at. */
export const LONG_AGO = at(1, 9, 0);

/** ISO 8601 with the Mac's own offset for that moment: "2026-12-09T22:30:00+01:00". */
export function iso(date) {
  const pad = (n) => String(n).padStart(2, '0');
  const offset = -date.getTimezoneOffset();
  const sign = offset < 0 ? '-' : '+';
  const abs = Math.abs(offset);
  return (
    `${date.getFullYear()}-${pad(date.getMonth() + 1)}-${pad(date.getDate())}` +
    `T${pad(date.getHours())}:${pad(date.getMinutes())}:${pad(date.getSeconds())}` +
    `${sign}${pad(Math.floor(abs / 60))}:${pad(abs % 60)}`
  );
}

// ── The prepared work ───────────────────────────────────────────────────────────────────────────

/** A copy of the Tidewater space, a git repository with no uncommitted changes whose author identity is set. */
export function prepareSpace() {
  const space = makeSpace();
  git(space, 'config', 'user.name', 'Lía Montero');
  git(space, 'config', 'user.email', 'lia@example.invalid');
  return space;
}

/** The file "where-we-are.md" as the close writes it: front matter of type State, then the text. */
export const whereWeAreFile = (text) => `---\ntype: State\n---\n\n${text}\n`;

const GIT_BASE = { ...process.env, GIT_CONFIG_GLOBAL: '/dev/null', GIT_CONFIG_SYSTEM: '/dev/null', GIT_CONFIG_NOSYSTEM: '1' };

/**
 * Commits everything in the space as the author did: `committed` is the committer date and `authored` the
 * author date (they differ when a commit is amended or rebased), both in the Mac's local time.
 */
export function commitAt(space, message, committed, authored = committed) {
  const identity = { GIT_AUTHOR_NAME: 'Lía Montero', GIT_AUTHOR_EMAIL: 'lia@example.invalid', GIT_COMMITTER_NAME: 'Lía Montero', GIT_COMMITTER_EMAIL: 'lia@example.invalid' };
  const env = { ...GIT_BASE, ...identity, GIT_AUTHOR_DATE: iso(authored), GIT_COMMITTER_DATE: iso(committed) };
  execFileSync('git', ['-c', 'core.autocrlf=false', 'add', '-A'], { cwd: space, env });
  execFileSync('git', ['-c', 'core.autocrlf=false', 'commit', '-q', '--allow-empty', '-m', message], { cwd: space, env });
}

/** Writes "where-we-are.md" with `text` and changes its modification time to `modified`. */
export function writeWhereWeAre(space, text, modified) {
  writeFileSync(path.join(space, WHERE), whereWeAreFile(text));
  if (modified) touch(space, WHERE, modified);
}

/** Changes the modification time of a file of the space. */
export function touch(space, rel, moment) {
  utimesSync(path.join(space, rel), moment, moment);
}

function filesUnder(dir) {
  const out = [];
  for (const entry of readdirSync(dir, { withFileTypes: true })) {
    const full = path.join(dir, entry.name);
    if (entry.isDirectory()) out.push(...filesUnder(full));
    else out.push(full);
  }
  return out;
}

/**
 * Says when each branch file of the work was last changed: every branch file (the episode's, the chapter's and
 * both parts') at LONG_AGO, except part 1 and part 2, which take the moments given.
 */
export function branchesChangedAt(space, { part1 = LONG_AGO, part2 = LONG_AGO } = {}) {
  for (const file of filesUnder(path.join(space, BRANCHES))) utimesSync(file, LONG_AGO, LONG_AGO);
  touch(space, PART_1, part1);
  touch(space, PART_2, part2);
}

/** Removes every branch file of the work and commits that, as "the work holds no branch file". */
export function removeBranches(space, committed) {
  rmSync(path.join(space, BRANCHES), { recursive: true, force: true });
  commitAt(space, 'Sin ramas', committed);
}

export const modifiedAt = (space, rel) => statSync(path.join(space, rel)).mtime;

/** When every file of the space but git's own was last changed: what "Vivarium writes nothing to remember it" reads. */
export function modifiedTimes(space) {
  const times = {};
  for (const file of filesUnder(space)) {
    const rel = path.relative(space, file);
    if (rel === '.git' || rel.startsWith(`.git${path.sep}`)) continue;
    times[rel] = statSync(file).mtimeMs;
  }
  return times;
}

/** Opens the app on the space with the debug clock at `now` (and the appearance, when asked). */
export function launchAt(space, now, options = {}) {
  const { env = {}, ...rest } = options;
  return launchApp(space, { ...rest, env: { ...env, VIVARIUM_DEBUG_NOW: iso(now) } });
}

/**
 * The author chooses the work in the library, as `openWork` does, but without waiting for navigator rows: a work
 * with no branch has none.
 */
export async function chooseWork(browser, work = 'Tidewater') {
  await waitForLibrary(browser, work);
  await page(browser, 'click', work, null);
}

// ── What the author sees ────────────────────────────────────────────────────────────────────────

/**
 * Page helpers, sent to the app as plain source like ui.mjs's: they read open shadow roots and count only what
 * is on screen (displayed, visible and not clipped), and return plain data.
 */
export function resumeHelpers() {
  const SKIP = new Set(['SCRIPT', 'STYLE', 'TEMPLATE', 'NOSCRIPT', 'svg']);
  const norm = (s) => String(s ?? '').replace(/\s+/g, ' ').trim();
  const up = (node) => {
    if (node.assignedSlot) return node.assignedSlot;
    if (node.parentElement) return node.parentElement;
    const root = node.getRootNode && node.getRootNode();
    return root && root.host ? root.host : null;
  };
  function* elements(root) {
    const stack = [root];
    while (stack.length) {
      const node = stack.pop();
      if (node.nodeType === 1) yield node;
      const children = [];
      if (node.shadowRoot) children.push(...node.shadowRoot.children);
      if (node.children) children.push(...node.children);
      for (let i = children.length - 1; i >= 0; i--) stack.push(children[i]);
    }
  }
  const contains = (outer, inner) => {
    for (let n = inner; n; n = up(n)) if (n === outer) return true;
    return false;
  };
  function shown(el) {
    if (!el || !el.isConnected || !el.getClientRects().length) return false;
    if (getComputedStyle(el).visibility !== 'visible') return false;
    const r = el.getBoundingClientRect();
    let box = { l: r.left, t: r.top, r: r.right, b: r.bottom };
    if (box.r - box.l <= 0 && box.b - box.t <= 0) return false;
    for (let a = el; a; a = up(a)) {
      const cs = getComputedStyle(a);
      if (cs.display === 'none' || Number(cs.opacity) === 0) return false;
      if (a !== el && (cs.overflowX !== 'visible' || cs.overflowY !== 'visible')) {
        const c = a.getBoundingClientRect();
        box = { l: Math.max(box.l, c.left), t: Math.max(box.t, c.top), r: Math.min(box.r, c.right), b: Math.min(box.b, c.bottom) };
      }
    }
    box = { l: Math.max(box.l, 0), t: Math.max(box.t, 0), r: Math.min(box.r, innerWidth), b: Math.min(box.b, innerHeight) };
    return box.r - box.l > 0 && box.b - box.t > 0;
  }
  const textNodesOf = (root) => {
    const out = [];
    const visit = (el) => {
      if (SKIP.has(el.tagName)) return;
      for (const n of el.childNodes) if (n.nodeType === 3 && n.data.trim()) out.push(n);
      if (el.shadowRoot) for (const c of el.shadowRoot.children) visit(c);
      for (const c of el.children) visit(c);
    };
    visit(root);
    return out;
  };
  const shownTextOf = (root) => norm(textNodesOf(root).filter((n) => shown(n.parentElement)).map((n) => n.data).join(' '));
  const box = (el) => {
    const r = el.getBoundingClientRect();
    const round = (v) => Math.round(v * 10) / 10;
    return { left: round(r.left), top: round(r.top), right: round(r.right), bottom: round(r.bottom), width: round(r.width), height: round(r.height) };
  };
  const all = () => [...elements(document.documentElement)];
  const region = (test) => all().find((e) => test(e) && shown(e)) || null;
  const mainRegion = () => region((e) => e.localName === 'main');
  const navRegion = () => region((e) => e.localName === 'nav' && e.getAttribute('aria-label') === 'Navegador del árbol');
  const editorRoot = () => {
    const main = mainRegion();
    if (!main) return null;
    return [...elements(main)].find((e) => (e.getAttribute('contenteditable') === 'true' || (e.getAttribute('contenteditable') === 'false' && e.classList.contains('ProseMirror'))) && shown(e) && !(up(e) && up(e).isContentEditable)) || null;
  };
  const blocksOf = (ed) => [...ed.children].filter((c) => shown(c) || c.getClientRects().length);

  const R = {
    // The innermost shown elements whose whole text matches the pattern, with where they are.
    matching(source, flags) {
      const re = new RegExp(source, flags);
      const hits = all().filter((e) => !SKIP.has(e.tagName) && shown(e) && re.test(shownTextOf(e)));
      return hits
        .filter((e) => !hits.some((o) => o !== e && contains(e, o)))
        .map((e) => ({ tag: e.localName, text: shownTextOf(e), box: box(e), inMain: Boolean(mainRegion() && contains(mainRegion(), e)), inNavigator: Boolean(navRegion() && contains(navRegion(), e)) }));
    },
    // The editor's title and the box of the editor's region.
    title() {
      const main = mainRegion();
      if (!main) return null;
      const h1 = [...elements(main)].find((e) => e.localName === 'h1' && shown(e));
      return h1 ? { text: shownTextOf(h1), box: box(h1) } : null;
    },
    // The rows of the navigator the author sees marked as where they are: aria-current="page", as the drawing marks them.
    marked() {
      const nav = navRegion();
      if (!nav) return [];
      const rows = [...elements(nav)].filter((e) => e.getAttribute('aria-current') === 'page' && shown(e));
      const own = rows.filter((e) => !rows.some((o) => o !== e && contains(e, o)));
      return own.map((e) => ({ label: textNodesOf(e).filter((n) => shown(n.parentElement)).map((n) => norm(n.data))[0] || '', text: shownTextOf(e) }));
    },
    // Where the cursor is in the editor: in which block, how far into its text, and whether the editor has the focus.
    caret() {
      const ed = editorRoot();
      if (!ed) return { editor: false };
      let active = document.activeElement;
      while (active && active.shadowRoot && active.shadowRoot.activeElement) active = active.shadowRoot.activeElement;
      const focused = Boolean(active && contains(ed, active));
      const selection = getSelection();
      if (!selection || selection.rangeCount === 0) return { editor: true, focused, placed: false };
      const range = selection.getRangeAt(0);
      const blocks = blocksOf(ed);
      const index = blocks.findIndex((b) => contains(b, range.startContainer));
      if (index === -1) return { editor: true, focused, placed: false };
      let offset = 0;
      let length = 0;
      const walker = document.createTreeWalker(blocks[index], NodeFilter.SHOW_TEXT);
      for (let n = walker.nextNode(); n; n = walker.nextNode()) {
        if (n === range.startContainer) offset = length + range.startOffset;
        length += n.data.length;
      }
      if (range.startContainer === blocks[index]) offset = range.startOffset === 0 ? 0 : length;
      return { editor: true, focused, placed: true, collapsed: selection.isCollapsed, block: index, blocks: blocks.length, offset, length };
    },
  };
  return R;
}

const RESUME_SOURCE = `(${resumeHelpers.toString()})()`;
const FINISH = `(${finishAnimations.toString()})();`;

/** Runs one of resumeHelpers in the app and returns its result. */
export function resumePage(browser, name, ...args) {
  return browser.execute(`${FINISH} const R = ${RESUME_SOURCE}; return R[${JSON.stringify(name)}].apply(null, arguments);`, ...args);
}

const escapeRegExp = (text) => text.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
export const exactly = (text) => `^${escapeRegExp(text)}$`;

/**
 * What the screen shows of the resume right now: the "Dónde estamos" heading and its day line, the section's text,
 * the offer "Seguir en…" with "Lo último que escribiste…", the editor's title and the marked rows of the navigator.
 * `prose` is the text of "where-we-are.md" the section should show, when it should.
 */
export async function readResume(browser, prose) {
  const matching = (source) => resumePage(browser, 'matching', source, 'u');
  const [headings, days, paragraphs, offers, lasts, title, marked, editor] = await Promise.all([
    matching('^Dónde estamos$'),
    matching('^(·\\s*)?(escrito al cerrar el ciclo|editado)\\b.*$'),
    prose ? matching(exactly(prose)) : [],
    matching('^Seguir en\\b'),
    matching('^Lo último que escribiste\\b'),
    resumePage(browser, 'title'),
    resumePage(browser, 'marked'),
    page(browser, 'editor'),
  ]);
  return { headings, days, paragraphs, offers, lasts, title, marked, editor };
}

/** Polls the screen until the resume offer "Seguir en…" is shown, and returns what it shows. */
export function waitForOffer(browser, prose, { timeout = 12_000, message = 'the resume offering "Seguir en…"' } = {}) {
  return eventually(() => readResume(browser, prose), (view) => view.offers.length > 0 && view.editor.exists, { timeout, message });
}

/** Polls the screen until the work's resume shows "Dónde estamos" with the text, and returns what it shows. */
export function waitForSection(browser, prose, { timeout = 12_000, message = 'the "Dónde estamos" section' } = {}) {
  return eventually(() => readResume(browser, prose), (view) => view.headings.length > 0 && view.paragraphs.length > 0 && view.days.length > 0, { timeout, message });
}

/** What the page shows anywhere, one entry per text or label. */
export const shownWords = (browser) => page(browser, 'shownWords', null);

export { git };
