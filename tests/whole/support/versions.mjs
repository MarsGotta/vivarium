// What the versions checks (versions-1 to versions-7) share: an author space whose repository holds the
// versions a scenario names, made on the moments it names; the pause the debug build is told to wait;
// and what the panel lists and the read-only view of a version shows.
//
// Every moment is a moment of the Mac's local time (new Date(year, month - 1, day, hour, minute)), so the
// checks say the same on any Mac, whatever its time zone. The debug build alone reads
// VIVARIUM_DEBUG_VERSION_PAUSE_MS, the pause without typing after which saved changes become a version,
// the way it reads VIVARIUM_DEBUG_NOW and VIVARIUM_DEBUG_APPEARANCE; the installed app always waits 5 minutes.
import { execFileSync } from 'node:child_process';
import { readdirSync, readFileSync, utimesSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { launchApp } from './app.mjs';
import { CHAPTER_5, PART_2 } from './paths.mjs';
import { iso } from './resume.mjs';
import { git, makeSpace } from './space.mjs';
import { eventually, finishAnimations, page } from './ui.mjs';

export { PART_2 };
export const PART_1 = `${CHAPTER_5}/part-1.md`;
const BRANCHES = 'tidewater/branches';

/** The name the panel gives a version Vivarium records by itself. */
export const AUTOMATIC = 'Automática';
/** The identity the space's own git configuration holds in the scenarios that say so. */
export const IDENTITY = { name: 'Lía Montero', email: 'lia@example.invalid' };
/** What a version is recorded under when the author's git configuration has no identity. */
export const FALLBACK = 'Vivarium <vivarium@localhost>';

/** A moment in the Mac's local time; the month counts from 1. */
export const moment = (year, month, day, hour = 0, minute = 0) => new Date(year, month - 1, day, hour, minute, 0);

/** The same day as `now`, at `hour`:`minute`. */
export const sameDay = (now, hour, minute) => new Date(now.getFullYear(), now.getMonth(), now.getDate(), hour, minute, 0);

// ── The space and its versions ──────────────────────────────────────────────────────────────────

const GIT_BASE = { ...process.env, GIT_CONFIG_GLOBAL: '/dev/null', GIT_CONFIG_SYSTEM: '/dev/null', GIT_CONFIG_NOSYSTEM: '1' };
const AUTHOR = {
  GIT_AUTHOR_NAME: IDENTITY.name,
  GIT_AUTHOR_EMAIL: IDENTITY.email,
  GIT_COMMITTER_NAME: IDENTITY.name,
  GIT_COMMITTER_EMAIL: IDENTITY.email,
};

/** Runs git in `space` as the author, on the moment `when`. */
function asAuthor(space, args, when) {
  const env = { ...GIT_BASE, ...AUTHOR, GIT_AUTHOR_DATE: iso(when), GIT_COMMITTER_DATE: iso(when) };
  return execFileSync('git', ['-c', 'core.autocrlf=false', ...args], { cwd: space, env });
}

/** A prepared copy of the Tidewater space whose own git configuration holds the author's identity, or none. */
export function spaceWithIdentity({ identity = true } = {}) {
  const space = makeSpace();
  if (identity) {
    git(space, 'config', 'user.name', IDENTITY.name);
    git(space, 'config', 'user.email', IDENTITY.email);
  }
  return space;
}

/** Writes `source` at `rel` and commits exactly that file, as the version `message` made on `when`. */
export function commitFile(space, rel, source, message, when) {
  writeFileSync(path.join(space, rel), source);
  asAuthor(space, ['add', '--', rel], when);
  asAuthor(space, ['commit', '-q', '-m', message, '--', rel], when);
}

/** Changes when a file of the space was last changed, as the author leaving it would. */
export function touch(space, rel, when) {
  utimesSync(path.join(space, rel), when, when);
}

function filesUnder(dir) {
  const out = [];
  for (const entry of readdirSync(dir, { withFileTypes: true })) {
    if (entry.isDirectory()) out.push(...filesUnder(path.join(dir, entry.name)));
    else out.push(path.join(dir, entry.name));
  }
  return out;
}

/** A branch file of a part, with `title` and `paragraphs` as its prose. */
export function branchFile(title, paragraphs) {
  return `---\ntype: Branch\nx-vivarium-level: part\ntitle: ${title}\nstatus: draft\nx-vivarium-order: 2\n---\n\n${paragraphs.join('\n\n')}\n`;
}

/** The prose of the version the design canvas shows read-only, as design/canvas/Versiones.dc.html draws it. */
export const DRAWN_PROSE = [
  'El muelle olía a sal y a gasóleo. Iris caminaba delante, con las manos hundidas en el chaquetón, como hacía su padre, y Nora contaba barcas.',
  '—No hace falta que te quedes.',
  '—No.',
  'Solo se oía el agua contra los pilotes. En el bar del puerto alguien silbaba.',
];
export const MIGRATION_PROSE = ['El muelle olía a sal y a gasóleo.', 'Iris contaba barcas.'];
export const CLOSE_PROSE = ['El muelle olía a sal y a gasóleo frío de la noche.', 'Nora contaba las barcas amarradas.'];
export const PROPOSAL_PROSE = ['El muelle olía a sal y a gasóleo frío de la noche.', '—No hace falta que te quedes —dijo Nora.', '—Me quedo.'];

/** The names of the versions the panel lists in versions-3, from the newest to the oldest. */
export const DRAWN_NAMES = ['Propuesta aceptada · Norma', AUTOMATIC, 'Ciclo cerrado: capítulo 5, parte I', 'Antes de la migración'];

/**
 * The space of versions-3, versions-4 and versions-5, and of the design check. Part 2's versions are, from
 * the oldest, "Antes de la migración" (14 November), "Ciclo cerrado: capítulo 5, parte I" (4 December), an
 * automatic one (today at 14:20) and "Propuesta aceptada · Norma" (today at 15:02); a version that changed
 * only part 1 was made today at 15:00; and part 2 changed again today at 15:10, after the last version, so
 * "Ahora" is not a version. For versions-5, the newest named version already holds the current text.
 */
export function prepareDrawnSpace(now, { versionedNow = false } = {}) {
  const space = makeSpace({ gitRepo: false });
  const nowSource = readFileSync(path.join(space, PART_2), 'utf8');
  const part1 = readFileSync(path.join(space, PART_1), 'utf8');
  git(space, 'init', '-q', '-b', 'main');
  git(space, 'config', 'user.name', IDENTITY.name);
  git(space, 'config', 'user.email', IDENTITY.email);
  // Everything but part 2 is the space as it was before any version of this branch.
  const before = moment(2026, 11, 1, 9, 0);
  asAuthor(space, ['add', '-A'], before);
  asAuthor(space, ['rm', '-q', '--cached', '--', PART_2], before);
  asAuthor(space, ['commit', '-q', '-m', 'Espacio preparado'], before);

  commitFile(space, PART_2, branchFile('Entre las dos', MIGRATION_PROSE), 'Antes de la migración', moment(2026, 11, 14, 10, 0));
  commitFile(space, PART_2, branchFile('Entre las dos', CLOSE_PROSE), 'Ciclo cerrado: capítulo 5, parte I', moment(2026, 12, 4, 18, 30));
  commitFile(space, PART_2, branchFile('Entre las dos', DRAWN_PROSE), AUTOMATIC, sameDay(now, 14, 20));
  commitFile(space, PART_1, `${part1.trimEnd()}\n\nNora no dijo nada.\n`, 'Un cambio en la parte (I)', sameDay(now, 15, 0));
  const proposal = versionedNow ? nowSource : branchFile('Entre las dos', PROPOSAL_PROSE);
  commitFile(space, PART_2, proposal, 'Propuesta aceptada · Norma', sameDay(now, 15, 2));

  writeFileSync(path.join(space, PART_2), nowSource);
  for (const file of filesUnder(path.join(space, BRANCHES))) touch(space, path.relative(space, file), before);
  touch(space, PART_2, sameDay(now, 15, 10));
  return space;
}

/** The versions that changed `rel`, newest first: their identifier, the moment they were made and their name. */
export function versionsOf(space, rel) {
  return git(space, 'log', '--no-show-signature', '--format=%H%x00%ct%x00%s', '--', rel)
    .split('\n')
    .filter(Boolean)
    .map((line) => {
      const [id, at, subject] = line.split('\0');
      return { id, at: Number(at), subject };
    });
}

/** The paths a version holds, one per line. */
export function pathsOf(space, id) {
  return git(space, 'show', '--name-only', '--format=', id).split('\n').filter(Boolean);
}

/** The bytes a version saved at `rel`. */
export function bytesOf(space, id, rel) {
  return execFileSync('git', ['show', `${id}:${rel}`], { cwd: space, env: GIT_BASE });
}

/** Who made a version: its author and its committer, one line each. */
export function identityOf(space, id) {
  return git(space, 'show', '-s', '--format=%an <%ae>%n%cn <%ce>', id).split('\n').filter(Boolean);
}

/**
 * Opens the app on `space`. `pauseMs` is the pause the debug build waits before it records a version;
 * `now` is the moment the debug build reads as the present.
 */
export function launchVersions(space, { pauseMs, now, appearance, env = {} } = {}) {
  const extra = { ...env };
  if (pauseMs !== undefined) extra.VIVARIUM_DEBUG_VERSION_PAUSE_MS = String(pauseMs);
  if (now) extra.VIVARIUM_DEBUG_NOW = iso(now);
  return launchApp(space, { appearance, env: extra });
}

/** The environment of an app that must read no git configuration but the space's own. */
export const OWN_CONFIG_ONLY = { GIT_CONFIG_GLOBAL: '/dev/null', GIT_CONFIG_SYSTEM: '/dev/null', GIT_CONFIG_NOSYSTEM: '1' };

// ── What the author sees ────────────────────────────────────────────────────────────────────────

/**
 * Page helpers, sent to the app as plain source like ui.mjs's: they read open shadow roots and count only
 * what is on screen (displayed, visible and not clipped), and return plain data.
 */
export function versionsHelpers() {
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
  const all = (root = document.documentElement) => [...elements(root)];
  const panelOf = () => all().find((e) => e.localName === 'aside' && e.getAttribute('aria-label') === 'Panel' && shown(e)) || null;
  const mainOf = () => all().find((e) => e.localName === 'main' && shown(e)) || null;
  const textOf = (el) => norm([...el.childNodes].filter((n) => n.nodeType === 3 && n.data.trim()).map((n) => n.data).join(' '));
  const items = () => {
    const panel = panelOf();
    return panel ? all(panel).filter((e) => e.localName === 'ki-list-item' && shown(e)) : [];
  };
  const rowOf = (item) => {
    const secondary = [...item.children].find((c) => c.getAttribute('slot') === 'secondary');
    return {
      primary: textOf(item),
      secondary: secondary ? norm(secondary.textContent) : '',
      selected: item.selected === true || item.getAttribute('aria-selected') === 'true' || item.hasAttribute('selected'),
    };
  };
  const V = {
    // The panel: whether it is on screen, the tabs it shows, its heading and hint, and the rows of its list.
    panel() {
      const panel = panelOf();
      if (!panel) return { exists: false, tabs: [], title: null, hint: null, rows: [] };
      const texts = all(panel)
        .filter((e) => !SKIP.has(e.tagName) && shown(e))
        .flatMap((e) => [...e.childNodes].filter((n) => n.nodeType === 3 && n.data.trim()).map((n) => norm(n.data)));
      return {
        exists: true,
        tabs: all(panel).filter((e) => e.localName === 'a' && e.getAttribute('role') === 'tab' && shown(e)).map((e) => norm(e.textContent)),
        title: texts.find((t) => /^Versiones de esta rama$/.test(t)) ?? null,
        hint: texts.find((t) => /^Automáticas al hacer una pausa larga/.test(t)) ?? null,
        rows: items().map(rowOf),
      };
    },
    // The rows of the list, in screen order.
    rows() {
      return items().map(rowOf);
    },
    // Presses the row whose primary text is `primary`, or the row at that place, as an author clicking it would.
    clickRow(primary) {
      const item = typeof primary === 'number' ? items()[primary] : items().find((candidate) => rowOf(candidate).primary === primary);
      if (!item) throw new Error(`the panel lists no row "${primary}": ${items().map((i) => rowOf(i).primary).join(' | ')}`);
      const surface = (item.shadowRoot && item.shadowRoot.querySelector('[part="item"]')) || item;
      const r = surface.getBoundingClientRect();
      const x = r.left + Math.min(40, r.width / 2);
      const y = r.top + r.height / 2;
      let target = document.elementFromPoint(x, y);
      while (target && target.shadowRoot) {
        const inner = target.shadowRoot.elementFromPoint(x, y);
        if (!inner || inner === target) break;
        target = inner;
      }
      if (!target || !(contains(item, target) || contains(target, item))) throw new Error(`the row "${primary}" is covered by ${target ? target.localName : 'nothing'}`);
      const base = { bubbles: true, composed: true, cancelable: true, clientX: x, clientY: y, button: 0, view: window };
      const pointer = { ...base, pointerId: 1, pointerType: 'mouse', isPrimary: true };
      target.dispatchEvent(new PointerEvent('pointerdown', { ...pointer, buttons: 1 }));
      target.dispatchEvent(new MouseEvent('mousedown', { ...base, buttons: 1 }));
      target.dispatchEvent(new PointerEvent('pointerup', pointer));
      target.dispatchEvent(new MouseEvent('mouseup', base));
      let clickable = target;
      while (clickable && typeof clickable.click !== 'function') clickable = up(clickable);
      (clickable || item).click();
      return primary;
    },
    // What the editor's area shows while a version is read: its bar, the buttons, the title and the prose.
    reading() {
      const main = mainOf();
      const bar = main ? all(main).find((e) => e.getAttribute('role') === 'status' && shown(e)) : null;
      if (!bar) return null;
      const strong = all(bar).find((e) => e.localName === 'strong' && shown(e));
      const spans = all(bar).filter((e) => e.localName === 'span' && /solo lectura/.test(e.textContent) && shown(e));
      const solo = spans.filter((e) => !spans.some((o) => o !== e && contains(e, o)))[0];
      const title = all(main).find((e) => e.localName === 'h1' && shown(e));
      const prose = all(main).find((e) => e.classList && e.classList.contains('vv-prose') && shown(e));
      const note = all(main).find((e) => e.classList && e.classList.contains('vv-meta') && shown(e));
      return {
        name: strong ? norm(strong.textContent) : null,
        solo: solo ? norm(solo.textContent) : null,
        buttons: all(bar).filter((e) => e.localName === 'ki-button' && shown(e)).map((e) => norm(e.textContent)),
        title: title ? norm(title.textContent) : null,
        paragraphs: prose ? [...prose.children].filter((c) => shown(c)).map((c) => norm(c.textContent)) : [],
        note: note ? norm(note.textContent) : null,
      };
    },
    // Whether the editor's area holds an editable prose.
    editable() {
      const main = mainOf();
      if (!main) return false;
      return all(main).some((e) => e.getAttribute('contenteditable') === 'true' && shown(e));
    },
    // The text the editor holds, whether or not it is on screen: what choosing a version must leave as it was.
    heldText() {
      const main = document.querySelector('main');
      const editor = main ? all(main).find((e) => e.getAttribute('contenteditable') === 'true') : null;
      return editor ? norm(editor.textContent) : null;
    },
  };
  return V;
}

const SOURCE = `(${versionsHelpers.toString()})()`;
const FINISH = `(${finishAnimations.toString()})();`;

/** Runs one of versionsHelpers in the app and returns its result. */
export function versionsPage(browser, name, ...args) {
  return browser.execute(`${FINISH} const V = ${SOURCE}; return V[${JSON.stringify(name)}].apply(null, arguments);`, ...args);
}

/** The rows of the panel's list, in screen order. */
export function panelRows(browser) {
  return versionsPage(browser, 'rows');
}

/** What the panel shows: its tabs, its heading and hint, and its rows. */
export function readPanel(browser) {
  return versionsPage(browser, 'panel');
}

/**
 * Chooses the tab "Versiones" of the panel, as the author does to see the versions of the open branch. The panel
 * opens on the chat, which needs an AI, as writing-18 says; since the December proposal the versions are not a tab: «Ver versiones de esta rama» in the menu of the cycle (⋯) gives the panel to them.
 */
export async function chooseVersionsTab(browser) {
  await page(browser, 'click', 'Más acciones del ciclo', 'titleBar');
  await eventually(() => page(browser, 'find', 'Ver versiones de esta rama', null), (found) => found.length > 0, {
    timeout: 8000,
    message: 'the menu of the cycle offering «Ver versiones de esta rama»',
  });
  await page(browser, 'click', 'Ver versiones de esta rama', null);
  await eventually(() => page(browser, 'find', 'Versiones de esta rama', 'panel'), (found) => found.length > 0, {
    timeout: 8000,
    message: 'the versions taking the panel',
  });
}

/** Presses the row of the list whose primary text is `primary`. */
export function chooseRow(browser, primary) {
  return versionsPage(browser, 'clickRow', primary);
}
