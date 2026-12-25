// What the norm-check checks share: the prepared space with a part from fixtures/norm-check laid over
// part 2, what the author sees of "Revisar" (the panel's lines and buttons, and the marks drawn in the
// text), the fake agents of norm-2 and norm-10, and a watch for agent processes started by the app.
//
// Where the check's result is read: the shown text of the right-hand panel (every shown <aside>: the
// design draws the check panel as an <aside> too) and the underlines drawn in the editor's text. The
// brief decides how a slip is marked: a leaf highlight (.vv-norm, Revisar), on the screen only.
import { execFile } from 'node:child_process';
import { mkdtempSync, readFileSync, realpathSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';
import { promisify } from 'node:util';
import assert from 'node:assert/strict';
import { appBinary } from './app.mjs';
import { Differences, rgb } from './design-page.mjs';
import { FIXTURES, PART_2 } from './paths.mjs';
import { git, makeSpace } from './space.mjs';
import { eventually, expandAll, finishAnimations, openBranch, openWork, page } from './ui.mjs';

const run = promisify(execFile);

/** The copy the brief and the design canvas draw. */
export const COPY = {
  heading: 'Al momento',
  row: 'Rayas y comillas',
  inOrder: 'en orden',
  /** Nothing to say of the part: one line instead of the three rows (EstadosRevision). */
  clear: 'sin faltas ni avisos',
  fix3: 'Arreglar los 3',
  step: 'sin IA',
};

export const fixtureBytes = (name) => readFileSync(path.join(FIXTURES, 'norm-check', name));

/**
 * A prepared Tidewater space (a git repository with no uncommitted changes) whose part 2 is the fixture
 * `norm-check/<part2>`; `extra` adds files `[path inside the space, content]` before the commit.
 */
export function makeNormSpace({ part2 = 'part-2.md', extra = [] } = {}) {
  const dir = makeSpace({ additions: [[`norm-check/${part2}`, PART_2]], gitRepo: false });
  for (const [rel, content] of extra) writeFileSync(path.join(dir, rel), content);
  git(dir, 'init', '-q', '-b', 'main');
  git(dir, 'add', '-A');
  git(dir, 'commit', '-q', '-m', 'Prepared space');
  const dirty = git(dir, 'status', '--porcelain', '--untracked-files=all', '--ignored');
  if (dirty !== '') throw new Error(`the prepared space is not clean:\n${dirty}`);
  return dir;
}

/** Replaces `from` by `to` exactly once in `source`; fails when `from` is not there exactly once. */
export function replaceOnce(source, from, to) {
  const parts = source.split(from);
  assert.equal(parts.length, 2, `the fixture holds ${JSON.stringify(from)} ${parts.length - 1} times, not once`);
  return parts.join(to);
}

// ── What the page shows ───────────────────────────────────────────────────────────────────────────

export function normHelpers() {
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
  const all = (root) => [...elements(root || document.documentElement)];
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
  const labelsOf = (el) => ['aria-label', 'label', 'title', 'alt', 'placeholder', 'heading'].map((a) => el.getAttribute(a)).filter((v) => v && v.trim());
  const box = (el) => {
    const r = el.getBoundingClientRect();
    return { left: r.left, top: r.top, right: r.right, bottom: r.bottom, width: r.width, height: r.height };
  };
  const firstFamily = (family) => (family || '').split(',')[0].trim().replace(/^["']|["']$/g, '');
  const fontOf = (el) => {
    const cs = getComputedStyle(el);
    return { family: firstFamily(cs.fontFamily), size: cs.fontSize, weight: cs.fontWeight, lineHeight: cs.lineHeight, color: cs.color };
  };
  const panelRoot = () => all().find((e) => e.localName === 'aside' && shown(e)) || null;
  const editorRoot = () => {
    const main = all().find((e) => e.localName === 'main' && shown(e));
    if (!main) return null;
    return all(main).find((e) => (e.getAttribute('contenteditable') === 'true' || (e.getAttribute('contenteditable') === 'false' && e.classList.contains('ProseMirror'))) && shown(e) && !(up(e) && up(e).isContentEditable)) || null;
  };
  const wordsOf = (root) => {
    const out = [];
    for (const el of all(root)) {
      if (SKIP.has(el.tagName) || !shown(el)) continue;
      for (const n of el.childNodes) if (n.nodeType === 3 && n.data.trim()) out.push(norm(n.data));
      out.push(...labelsOf(el).map(norm));
    }
    return out;
  };
  const innermost = (hits) => hits.filter((e) => !hits.some((o) => o !== e && e.contains(o)));
  const ownText = (root, text) => innermost(all(root).filter((e) => !SKIP.has(e.tagName) && shown(e) && [...e.childNodes].some((n) => n.nodeType === 3 && norm(n.data) === text)))[0] || null;
  const wholeText = (root, text) => innermost(all(root).filter((e) => !SKIP.has(e.tagName) && shown(e) && norm(e.textContent) === text))[0] || null;
  const labelled = (root, text) => innermost(all(root).filter((e) => shown(e) && labelsOf(e).map(norm).includes(text)))[0] || null;
  const iconName = (e) => e.getAttribute('name') || e.name || null;

  const N = {
    // Every piece of text and label shown in the right-hand panel, one entry each; null when no panel is shown.
    panelWords() {
      const root = panelRoot();
      return root ? wordsOf(root) : null;
    },
    // The shown controls of the right-hand panel: tag and text or label.
    panelControls() {
      const root = panelRoot();
      if (!root) return null;
      const isControl = (e) =>
        (e.localName === 'a' && e.hasAttribute('href')) || ['button', 'ki-button', 'ki-icon-button', 'input', 'select'].includes(e.localName) || e.getAttribute('role') === 'button';
      const out = [];
      for (const e of all(root)) {
        if (!isControl(e) || !shown(e)) continue;
        let nested = false;
        for (let a = up(e); a && a !== root; a = up(a)) if (isControl(a)) nested = true;
        if (!nested) out.push({ tag: e.localName, text: norm(e.getAttribute('aria-label') || e.getAttribute('label') || e.textContent) });
      }
      return out;
    },
    // Whole page: every shown text and label, one entry each.
    pageWords() {
      return wordsOf(document.documentElement);
    },
    // The editor's blocks as drawn: each block's text (spaces kept) and the ranges of its norm underlines.
    // design/canvas/Revisar.dc.html also shows a spelling underline alongside the norm check.
    blocks() {
      const ed = editorRoot();
      if (!ed) return null;
      const out = [];
      for (const block of ed.children) {
        if (!(shown(block) || block.getClientRects().length)) continue;
        const whole = document.createRange();
        whole.selectNodeContents(block);
        const marks = [];
        for (const el of [block, ...block.querySelectorAll('*')]) {
          if (el.hasAttribute('data-spelling')) continue;
          const cs = getComputedStyle(el);
          // A norm slip is a leaf highlight (Revisar), with no underline of the spelling's.
          if (!el.classList.contains('vv-norm')) continue;
          const inside = document.createRange();
          inside.selectNodeContents(el);
          const text = inside.toString();
          if (!text) continue;
          const before = document.createRange();
          before.setStart(block, 0);
          before.setEnd(inside.startContainer, inside.startOffset);
          const start = before.toString().length;
          marks.push({ start, end: start + text.length, text: text.replace(/ /g, ' '), leaf: cs.backgroundColor !== 'rgba(0, 0, 0, 0)' && !/underline/.test(cs.textDecorationLine) });
        }
        out.push({ text: whole.toString().replace(/ /g, ' '), marks });
      }
      return out;
    },
    // What the panel and the title bar's "Revisar" look like, in numbers, on the app and on a drawing.
    design(copy) {
      const root = panelRoot();
      const header = all().find((e) => e.localName === 'header' && shown(e)) || null;
      const result = { viewport: { width: innerWidth, height: innerHeight }, dark: matchMedia('(prefers-color-scheme: dark)').matches, panel: null, titleBar: null, pieces: {}, icons: [], words: [] };
      if (header) {
        const button = wholeText(header, 'Revisar');
        const toolbar = button ? [...(function* () { for (let a = up(button); a; a = up(a)) yield a; })()].find((a) => a.getAttribute && a.getAttribute('role') === 'toolbar') : null;
        const icon = button ? all(button).find((e) => e.localName === 'ki-icon') : null;
        result.titleBar = {
          box: box(header),
          button: button ? { box: box(button), icon: icon ? iconName(icon) : null, toolbar: toolbar ? toolbar.getAttribute('aria-label') : null, font: fontOf(button) } : null,
        };
      }
      if (!root) return result;
      result.panel = { box: box(root), background: getComputedStyle(root).backgroundColor, borderLeft: getComputedStyle(root).borderLeftWidth };
      result.words = wordsOf(root);
      result.icons = all(root).filter((e) => e.localName === 'ki-icon' && shown(e)).map(iconName);
      // A piece of text is measured by the text itself (its line box), not by whatever wraps it, so equivalent markup measures alike.
      const textBox = (el, text) => {
        const node = [...el.childNodes].find((n) => n.nodeType === 3 && norm(n.data) === text);
        const range = document.createRange();
        range.selectNodeContents(node);
        return box(range);
      };
      const piece = (el, withFont, text) => (el ? { box: text ? textBox(el, text) : box(el), ...(withFont ? { font: fontOf(el) } : {}) } : null);
      result.pieces.heading = piece(ownText(root, copy.heading), true, copy.heading);
      result.pieces.step = piece(ownText(root, copy.step), true, copy.step);
      const line = ownText(root, copy.line);
      result.pieces.line = piece(line, true, copy.line);
      result.pieces.fix = piece(wholeText(root, copy.fix), false);
      result.pieces.close = piece(labelled(root, 'Cerrar y volver al chat'), false);
      // The gap between the norm line's row and what sits above it, and where the line and its button sit in the row.
      let row = line;
      while (row && row.parentElement && row.parentElement !== root && !(result.pieces.fix && row.contains(wholeText(root, copy.fix)))) row = row.parentElement;
      const above = row && row.previousElementSibling && shown(row.previousElementSibling) ? row.previousElementSibling : null;
      result.pieces.row = row && row !== line ? { box: box(row), gapAbove: above ? row.getBoundingClientRect().top - above.getBoundingClientRect().bottom : null } : null;
      return result;
    },
  };
  return N;
}

const SOURCE = `(${normHelpers.toString()})()`;

/** Runs one of the norm helpers in the app's page. */
export function norm(browser, name, ...args) {
  return browser.execute(`(${finishAnimations.toString()})(); const N = ${SOURCE}; return N[${JSON.stringify(name)}].apply(null, arguments);`, ...args);
}

/** Runs one of the norm helpers on a rendered artboard (a Playwright page). */
export function normOnDrawing(pwPage, name, ...args) {
  return pwPage.evaluate(`(${SOURCE})[${JSON.stringify(name)}](...${JSON.stringify(args)})`);
}

// ── What the author does ──────────────────────────────────────────────────────────────────────────

const firstLine = (error) => String(error && error.message ? error.message : error).split('\n')[0];

/** Opens the work and then part 2, as the author does. */
export async function openPart2(browser) {
  await openWork(browser);
  await expandAll(browser);
  return openBranch(browser, 'Parte (II)');
}

/** Opens «Revisar» from the title bar; when its panel is open already, closes it and opens it again, so that it reads anew. */
export async function pressReview(browser) {
  const open = () => browser.execute(() => Boolean(document.querySelector('vv-review-panel')));
  try {
    if (await open()) await page(browser, 'click', 'Revisar', 'titleBar');
    await eventually(open, (now) => !now, { timeout: 2000, interval: 40, message: 'the panel closed before it is opened again' });
    await page(browser, 'click', 'Revisar', 'titleBar');
  } catch (error) {
    throw new Error(`the author cannot press "Revisar" in the title bar: ${firstLine(error)}`);
  }
}

/** Presses a button of the check panel by its label, e.g. "Arreglar los 3". */
export async function pressInPanel(browser, label) {
  try {
    await page(browser, 'click', label, null);
  } catch (error) {
    throw new Error(`the author cannot press "${label}": ${firstLine(error)}`);
  }
}

export const panelWords = async (browser) => (await norm(browser, 'panelWords')) ?? [];
export const panelControls = async (browser) => (await norm(browser, 'panelControls')) ?? [];

/** How many slips of the norm the panel counts: 0 when that row, or the whole part, is in order, and null while it says nothing. */
export function slipsOf(words) {
  if (words.includes(COPY.clear)) return 0;
  const said = words[words.indexOf(COPY.row) + 1] ?? '';
  if (!words.includes(COPY.row)) return null;
  return said === COPY.inOrder ? 0 : Number(/^(\d+) avisos?$/.exec(said)?.[1] ?? Number.NaN);
}

/** Waits until the panel says how many slips there are and returns the count with the panel's words. */
export async function waitForResult(browser, { timeout = 15_000, interval = 100 } = {}) {
  const words = await eventually(() => panelWords(browser), (w) => slipsOf(w) !== null, {
    timeout,
    interval,
    message: 'the check panel saying how many norm warnings it found (or that it found none)',
  });
  return { slips: slipsOf(words), words };
}

/** Waits for the panel to count exactly `slips` slips of the norm, and returns its words. */
export async function waitForSlips(browser, slips, { timeout = 15_000, interval = 100, message } = {}) {
  return eventually(() => panelWords(browser), (w) => slipsOf(w) === slips, {
    timeout, interval, message: message ?? `the panel counting ${slips} slips of the norm`,
  });
}

/** Waits for the panel to say `line` and returns the panel's words. */
export async function waitForLine(browser, line, { timeout = 15_000, interval = 100, message } = {}) {
  return eventually(() => panelWords(browser), (w) => w.includes(line), {
    timeout,
    interval,
    message: message ?? `the check panel saying "${line}"`,
  });
}

/** True when the panel offers some "Arreglar…" button. */
export const offersFix = async (browser) => (await panelControls(browser)).some((c) => /^Arreglar/.test(c.text));

/** The editor's blocks with their underlined stretches. */
export async function blocksOf(browser) {
  const blocks = await norm(browser, 'blocks');
  assert.ok(blocks, 'the editor shows no blocks');
  return blocks;
}

/** Command-Z in the editor, as the author presses it. */
export const pressUndo = (browser) => page(browser, 'shortcut', 'z');

// ── What a slip's mark may cover ──────────────────────────────────────────────────────────────────

/**
 * `expected` lists the marked slips: `{ block, ctx, required, allowed }`.
 *   block    a piece of text that identifies the editor block the slip is in (it must hold exactly one block)
 *   ctx      a piece of that block's text, found once, that places the slip
 *   required [from, to) ranges inside ctx; some mark must overlap one of them (a pair of quotes lists both quotes)
 *   allowed  [from, to) inside ctx: a mark of this slip may not reach outside it; 'block' lets it cover its whole block (a
 *            block the editor shows read-only cannot be marked in part)
 * Every mark must be a wavy underline inside some slip's allowed range, and no block that holds no listed slip
 * may hold a mark. Returns nothing; fails naming what is wrong.
 */
export function assertMarks(blocks, expected, what) {
  const problems = [];
  const holding = new Map();
  for (const slip of expected) {
    const hits = blocks.map((b, i) => [b, i]).filter(([b]) => b.text.includes(slip.block));
    if (hits.length !== 1) {
      problems.push(`${hits.length} editor blocks hold "${slip.block}", expected exactly 1 (blocks: ${blocks.map((b) => JSON.stringify(b.text.slice(0, 40))).join(' | ')})`);
      continue;
    }
    const [block, index] = hits[0];
    const at = block.text.indexOf(slip.ctx);
    if (at === -1 || block.text.indexOf(slip.ctx, at + 1) !== -1) {
      problems.push(`block ${JSON.stringify(block.text.slice(0, 50))} does not hold ${JSON.stringify(slip.ctx)} exactly once`);
      continue;
    }
    if (!holding.has(index)) holding.set(index, []);
    holding.get(index).push({ ...slip, from: at, absRequired: slip.required.map(([a, b]) => [at + a, at + b]), absAllowed: slip.allowed === 'block' ? [0, block.text.length] : [at + slip.allowed[0], at + slip.allowed[1]] });
  }
  blocks.forEach((block, index) => {
    const slips = holding.get(index) ?? [];
    for (const mark of block.marks) {
      if (!mark.leaf) problems.push(`the mark ${JSON.stringify(mark.text)} is not a leaf highlight without an underline`);
      const inside = slips.some((s) => mark.start >= s.absAllowed[0] && mark.end <= s.absAllowed[1]);
      if (!inside) {
        problems.push(
          slips.length
            ? `the mark ${JSON.stringify(mark.text)} in ${JSON.stringify(block.text.slice(0, 40))} reaches outside the slips it may cover (${slips.map((s) => JSON.stringify(block.text.slice(s.absAllowed[0], s.absAllowed[1]))).join(', ')})`
            : `the block ${JSON.stringify(block.text.slice(0, 60))} holds no slip, yet ${JSON.stringify(mark.text)} is marked in it`,
        );
      }
    }
    for (const slip of slips) {
      const covered = slip.absRequired.some(([a, b]) => block.marks.some((m) => m.start < b && m.end > a));
      if (!covered) problems.push(`the slip ${JSON.stringify(block.text.slice(slip.absAllowed[0], slip.absAllowed[1]))} is not marked (marks in its block: ${JSON.stringify(block.marks.map((m) => m.text))})`);
    }
  });
  assert.equal(problems.length, 0, `${what}:\n  - ${problems.join('\n  - ')}`);
}

/** Fails when any mark is drawn in the editor's text. */
export function assertNoMarks(blocks, what) {
  const marked = blocks.flatMap((b) => b.marks.map((m) => `${JSON.stringify(m.text)} in ${JSON.stringify(b.text.slice(0, 40))}`));
  assert.equal(marked.length, 0, `${what}: ${marked.join('; ')}`);
}

// ── The fake agents ───────────────────────────────────────────────────────────────────────────────

/**
 * Fake `claude` and `codex` programs first on PATH. Each start is written, with its arguments, to a
 * log outside the space. A signed-in one answers its status question and then nothing at all; a
 * signed-out one says so and stops.
 */
export function fakeAgents({ signedIn }) {
  const dir = realpathSync(mkdtempSync(path.join(tmpdir(), 'vivarium-agents-')));
  const log = path.join(dir, 'starts.log');
  writeFileSync(log, '');
  for (const name of ['claude', 'codex']) {
    const script = [
      '#!/bin/sh',
      `printf '%s %s %s\\n' "$$" "${name}" "$*" >> "${log}"`,
      'case "$*" in',
      `  *"auth status"*|*"login status"*) echo '{"loggedIn": ${signedIn}}'; exit ${signedIn ? 0 : 1};;`,
      `  *--version*) echo "9.9.9 (fake ${name})"; exit 0;;`,
      'esac',
      signedIn ? 'exec sleep 120' : 'exit 1',
      '',
    ].join('\n');
    writeFileSync(path.join(dir, name), script, { mode: 0o755 });
  }
  return {
    env: { PATH: `${dir}:${process.env.PATH}` },
    starts: () => readFileSync(log, 'utf8').split('\n').filter(Boolean),
    cleanup() {
      for (const line of readFileSync(log, 'utf8').split('\n').filter(Boolean)) {
        try {
          process.kill(Number(line.split(' ')[0]));
        } catch {
          // already gone
        }
      }
      rmSync(dir, { recursive: true, force: true });
    },
  };
}

/**
 * Watches the processes the app (the one started on `space`) starts, every 30 ms, and lists the commands
 * of those that look like an agent (claude, codex). A fake on PATH catches a start by name; this also
 * catches one by another route, as long as it lives a few tens of milliseconds.
 */
export function watchAgentProcesses(space) {
  const binary = appBinary();
  const seen = new Set();
  let stopped = false;
  const loop = (async () => {
    while (!stopped) {
      try {
        const { stdout } = await run('ps', ['-A', '-o', 'pid=,ppid=,command=']);
        const rows = stdout.split('\n').map((l) => /^\s*(\d+)\s+(\d+)\s+(.*)$/.exec(l)).filter(Boolean).map((m) => ({ pid: Number(m[1]), ppid: Number(m[2]), command: m[3] }));
        const app = rows.find((r) => r.command.startsWith(binary) && r.command.includes(space));
        if (app) {
          const family = new Set([app.pid]);
          for (let grew = true; grew; ) {
            grew = false;
            for (const r of rows) if (!family.has(r.pid) && family.has(r.ppid)) (family.add(r.pid), (grew = true));
          }
          for (const r of rows) if (family.has(r.pid) && r.pid !== app.pid && /(^|[\s/])(claude|codex)(\s|$)/i.test(r.command)) seen.add(r.command);
        }
      } catch {
        // ps failed once: the next round tries again
      }
      await sleep(30);
    }
  })();
  return {
    async stop() {
      stopped = true;
      await loop;
      return [...seen];
    },
  };
}

/** Removes a folder made by the helpers above. */
export const removeFolder = (dir) => rmSync(dir, { recursive: true, force: true });

// ── What the check panel and the title bar's "Comprobar" must look like ──────────────────────────

const WORKS = [COPY.heading, COPY.step, COPY.done, COPY.three, COPY.fix3, 'Cerrar'];
const SAME = 1; // points
// The controls after «Comprobar» in the bar hold words, and the drawing is rendered without the fonts the app ships.
const TEXT_WIDTHS = 6;

/**
 * Every difference between what the app shows with the check panel open (`app`, from the design helper)
 * and what the artboard draws (`drawn`, the same helper on the drawing). `dark` is the appearance asked of the app.
 */
const relative = (piece, panel) => ({ x: piece.box.left - panel.box.left, y: piece.box.top - panel.box.top, w: piece.box.width, h: piece.box.height, right: panel.box.right - piece.box.right });
const px = (value) => parseFloat(value);
const lineHeightPx = (f) => (/px$/.test(f.lineHeight) ? px(f.lineHeight) : parseFloat(f.lineHeight) * px(f.size));
const sameColor = (a, b) => {
  const x = rgb(a);
  const y = rgb(b);
  return Boolean(x && y && x.every((v, i) => Math.abs(v - y[i]) <= (i === 3 ? 0.01 : 0)));
};


export function panelDifferences(app, drawn, dark, what) {
  const d = new Differences(what);
  d.equal('the window', `${app.viewport.width}×${app.viewport.height}`, '1440×900');
  d.equal('the appearance (prefers-color-scheme dark)', app.dark, dark);
  d.ok('the check panel is on screen', app.panel);
  d.ok('the title bar shows "Comprobar"', app.titleBar && app.titleBar.button);
  if (!app.panel || !app.titleBar || !app.titleBar.button) return d;

  // The panel: its size, its color, its edge.
  d.near(`the panel width (drawn ${drawn.panel.box.width.toFixed(2)})`, app.panel.box.width, drawn.panel.box.width, SAME);
  d.near(`the panel height (drawn ${drawn.panel.box.height.toFixed(2)})`, app.panel.box.height, drawn.panel.box.height, SAME);
  d.ok(`the panel's background (drawn ${drawn.panel.background})`, sameColor(app.panel.background, drawn.panel.background), app.panel.background);
  d.equal("the panel's left border width", app.panel.borderLeft, drawn.panel.borderLeft);

  // Where each piece sits in the panel, its size and its type.
  for (const name of ['heading', 'step', 'done', 'line', 'fix', 'close']) {
    d.ok(`the panel shows its ${name}`, app.pieces[name], 'not on screen');
    d.ok(`the drawing has the panel's ${name}`, drawn.pieces[name], 'not in the drawing');
  }
  for (const name of ['heading', 'step', 'done', 'line', 'fix', 'close']) {
    const a = app.pieces[name];
    const b = drawn.pieces[name];
    if (!a || !b) continue;
    const at = relative(a, app.panel);
    const was = relative(b, drawn.panel);
    d.near(`the ${name}'s distance from the panel's left edge (drawn ${was.x.toFixed(2)})`, at.x, was.x, SAME);
    d.near(`the ${name}'s width (drawn ${was.w.toFixed(2)})`, at.w, was.w, SAME);
    d.near(`the ${name}'s height (drawn ${was.h.toFixed(2)})`, at.h, was.h, SAME);
    if (['heading', 'step', 'done', 'close'].includes(name)) d.near(`the ${name}'s distance from the panel's top (drawn ${was.y.toFixed(2)})`, at.y, was.y, SAME);
    if (['fix', 'close'].includes(name)) d.near(`the ${name}'s distance from the panel's right edge (drawn ${was.right.toFixed(2)})`, at.right, was.right, SAME);
    if (a.font && b.font) {
      // The badge takes its face from Kimen's theme, which the dark artboard sets on its own wrapper.
      if (name !== 'done') d.equal(`the ${name}'s font`, a.font.family, b.font.family);
      d.near(`the ${name}'s size (drawn ${b.font.size})`, px(a.font.size), px(b.font.size), 0);
      d.equal(`the ${name}'s weight`, a.font.weight, b.font.weight);
      if (Number.isFinite(lineHeightPx(b.font)) && Number.isFinite(lineHeightPx(a.font))) {
        d.near(`the ${name}'s line height (drawn ${b.font.lineHeight})`, lineHeightPx(a.font), lineHeightPx(b.font), 0.05);
      } else {
        d.equal(`the ${name}'s line height`, a.font.lineHeight, b.font.lineHeight);
      }
      d.ok(`the ${name}'s color (drawn ${b.font.color})`, sameColor(a.font.color, b.font.color), a.font.color);
    }
  }
  // The norm line and its button share a row, centred on each other and set below what comes before as the drawing sets its rows.
  if (app.pieces.line && app.pieces.fix && drawn.pieces.line && drawn.pieces.fix) {
    const centre = (p) => p.box.top + p.box.height / 2;
    d.near("the norm line's centre against its button's centre", centre(app.pieces.line) - centre(app.pieces.fix), centre(drawn.pieces.line) - centre(drawn.pieces.fix), SAME);
  }
  d.ok('the norm line sits in a row with its button', app.pieces.row && drawn.pieces.row);
  if (app.pieces.row && drawn.pieces.row) {
    d.near(`the norm row's height (drawn ${drawn.pieces.row.box.height.toFixed(2)})`, app.pieces.row.box.height, drawn.pieces.row.box.height, SAME);
    // The first section follows the header, which the app keeps outside the scrolling body.
    if (app.pieces.row.gapAbove !== null && drawn.pieces.row.gapAbove !== null) d.near(`the space above the norm row (drawn ${drawn.pieces.row.gapAbove})`, app.pieces.row.gapAbove, drawn.pieces.row.gapAbove, SAME);
  }

  // The icons: the panel's own three, as drawn.
  const names = (list) => [...new Set(list)].sort().join(', ');
  d.equal('the icons of the panel', names(app.icons), names(drawn.icons));

  // The title bar's "Comprobar": its icon, the group it sits in, its size and its height in the bar.
  const a = app.titleBar.button;
  const b = drawn.titleBar.button;
  d.ok('the drawing has the title bar\'s "Comprobar"', b);
  if (b) {
    d.equal('the icon of the title bar\'s "Comprobar"', a.icon, b.icon);
    d.equal('the group the title bar\'s "Comprobar" sits in', a.toolbar, b.toolbar);
    d.near(`the title bar's "Comprobar" width (drawn ${b.box.width.toFixed(2)})`, a.box.width, b.box.width, SAME);
    d.near(`the title bar's "Comprobar" height (drawn ${b.box.height.toFixed(2)})`, a.box.height, b.box.height, SAME);
    const middle = (t) => t.button.box.top + t.button.box.height / 2 - t.box.top;
    d.near(`the title bar's "Comprobar" height from the top of the bar (drawn ${middle(drawn.titleBar).toFixed(2)})`, middle(app.titleBar), middle(drawn.titleBar), SAME);
    const toRight = (t) => t.box.right - t.button.box.right;
    d.near(`the title bar's "Comprobar" distance from the bar's right edge (drawn ${toRight(drawn.titleBar).toFixed(2)})`, toRight(app.titleBar), toRight(drawn.titleBar), TEXT_WIDTHS);
  }

  // The drawing's panel (PropComprobar, in the panel of 340) shows the no-AI step first, then the craft, then the two AI steps.
  // What depends on the part (a spelling line, names that look like roots, findings) is not asked of the fixture here.
  for (const word of WORKS.filter((w) => w !== 'Cerrar')) d.ok(`the panel shows "${word}"`, app.words.includes(word));
  return d;
}
