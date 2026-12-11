// What the work-documents checks (docs-1 to docs-4) share: a prepared work that holds some of the documents at its
// root, and what the author sees in the navigator's section "Árbol": its heading, its rows, which one is marked,
// where the tabs start, and the measures docs-4 compares with the drawing.
//
// The page helpers are sent to the app, or to a rendered artboard, as plain source like ui.mjs's: they read open shadow
// roots and count only what is on screen.
import { writeFileSync } from 'node:fs';
import path from 'node:path';
import { at, branchesChangedAt, commitAt, prepareSpace, WORK } from './resume.mjs';
import { finishAnimations } from './ui.mjs';

export { WORK };

/** The documents' file names, in the order the navigator lists them, with their names on screen and their icons. */
export const DOCUMENTS = [
  { file: 'zeed.md', name: 'Semilla', icon: 'sprout' },
  { file: 'tone.md', name: 'Tono', icon: 'audio-lines' },
  { file: 'outline.md', name: 'Escaleta', icon: 'list-ordered' },
  { file: 'where-we-are.md', name: 'Dónde estamos', icon: 'map-pin' },
];

export const ZEED = '---\ntype: Zeed\n---\n\nUna premisa: dos hermanas guardan cartas que no deberían existir.\n';
export const TONE_TEXT = 'Frases cortas. Nada de adverbios en -mente.';
export const TONE = `---\ntype: Tone\n---\n\n${TONE_TEXT}\n`;
export const OUTLINE = '---\ntype: Outline\n---\n\nCapítulo 6: Iris sube al faro.\n';
export const WHERE_TEXT = 'Nora no suelta las cartas.';
export const WHERE_FILE = `---\ntype: State\n---\n\n${WHERE_TEXT}\n`;
export const FILES = { 'zeed.md': ZEED, 'tone.md': TONE, 'outline.md': OUTLINE, 'where-we-are.md': WHERE_FILE };

/** A prepared space whose work holds exactly the documents named, committed so that the space has no uncommitted change. */
export function spaceWith(files, when = new Date(2026, 11, 9, 9, 0, 0)) {
  const space = prepareSpace();
  for (const file of files) writeFileSync(path.join(space, WORK, file), FILES[file]);
  // Part 2 changed last, so the work opens on it.
  branchesChangedAt(space, { part1: at(8, 18, 0), part2: at(9, 19, 40) });
  commitAt(space, 'Documentos del árbol', when);
  return space;
}

export function documentsHelpers() {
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
  const visible = (el) => {
    if (!el || !el.isConnected || !el.getClientRects().length) return false;
    for (let a = el; a; a = up(a)) {
      const cs = getComputedStyle(a);
      if (cs.display === 'none' || cs.visibility === 'hidden' || Number(cs.opacity) === 0) return false;
    }
    return true;
  };
  const ownText = (el) => norm([...el.childNodes].filter((n) => n.nodeType === 3).map((n) => n.data).join(' '));
  const round = (v) => Math.round(v * 100) / 100;
  const firstFamily = (family) => (family || '').split(',')[0].trim().replace(/^["']|["']$/g, '');
  const nav = () => [...elements(document.documentElement)].find((e) => e.localName === 'nav' && e.getAttribute('aria-label') === 'Navegador del árbol' && visible(e)) || null;
  const all = (root) => [...elements(root)].filter(visible);
  const withText = (root, text) => {
    const hits = all(root).filter((e) => !SKIP.has(e.tagName) && ownText(e) === text);
    return hits[0] || null;
  };
  const rowOf = (el) => {
    for (let n = el; n; n = up(n)) if (n.classList && n.classList.contains('vv-row')) return n;
    return null;
  };

  return {
    // What the author sees in the section: its heading, its rows in screen order (the marked ones flagged) and where
    // the tabs start, all in points from the top of the navigator.
    section(names) {
      const root = nav();
      if (!root) return null;
      const top = root.getBoundingClientRect().top;
      const heading = withText(root, 'Árbol');
      const rows = names.map((name) => {
        const text = withText(root, name);
        const row = text && rowOf(text);
        if (!row) return null;
        const box = row.getBoundingClientRect();
        return { name, top: round(box.top - top), bottom: round(box.bottom - top), current: row.getAttribute('aria-current') === 'page' };
      }).filter(Boolean);
      const tabs = all(root).find((e) => e.localName === 'ki-tabs') || null;
      const first = all(root).find((e) => e.localName === 'ki-tab' && ownText(e) === 'Ramas') || null;
      const edge = (el) => (el ? round(el.getBoundingClientRect().top - top) : null);
      return {
        heading: heading ? { text: ownText(heading), top: edge(heading) } : null,
        rows,
        tabsTop: edge(tabs),
        tabTop: edge(first),
      };
    },
    // The measures docs-4 compares: each box in points from the navigator's top-left corner, and the type and colors.
    measure(names) {
      const root = nav();
      if (!root) return { nav: null };
      const n = root.getBoundingClientRect();
      const rel = (el) => {
        const r = el.getBoundingClientRect();
        return { left: round(r.left - n.left), top: round(r.top - n.top), width: round(r.width), height: round(r.height) };
      };
      const type = (el) => {
        const cs = getComputedStyle(el);
        return { family: firstFamily(cs.fontFamily), size: cs.fontSize, weight: cs.fontWeight, lineHeight: cs.lineHeight, color: cs.color, transform: cs.textTransform, letterSpacing: cs.letterSpacing };
      };
      const heading = withText(root, 'Árbol');
      const help = all(root).find((e) => e.localName === 'ki-icon-button' && e.getAttribute('label') === 'Qué es un árbol') || null;
      const rows = names.map((name) => {
        const text = withText(root, name);
        const row = text && rowOf(text);
        if (!row) return { name, row: null };
        const icon = all(row).find((e) => e.localName === 'ki-icon') || null;
        const cs = getComputedStyle(row);
        return {
          name,
          row: { box: rel(row), type: type(row), background: cs.backgroundColor, radius: cs.borderRadius, padding: cs.padding, gap: cs.gap, display: cs.display, alignItems: cs.alignItems },
          icon: icon ? { name: icon.getAttribute('name') ?? icon.name ?? null, box: rel(icon), color: getComputedStyle(icon).color } : null,
        };
      });
      const tabs = all(root).find((e) => e.localName === 'ki-tabs') || null;
      const first = all(root).find((e) => e.localName === 'ki-tab' && ownText(e) === 'Ramas') || null;
      // The foot: the last eyebrow of the navigator (the author space's name) and the rows "Tu voz" and "Ajustes".
      const eyebrows = all(root).filter((e) => e.classList && e.classList.contains('vv-eyebrow'));
      const eyebrow = eyebrows[eyebrows.length - 1] || null;
      const fromBottom = (el) => round(n.bottom - el.getBoundingClientRect().bottom);
      const footRows = ['Tu voz', 'Ajustes'].map((name) => {
        const text = withText(root, name);
        const row = text && rowOf(text);
        if (!row) return { name, row: null };
        const icon = all(row).find((e) => e.localName === 'ki-icon') || null;
        return {
          name,
          row: { box: rel(row), fromBottom: fromBottom(row), type: type(row) },
          icon: icon ? { name: icon.getAttribute('name') ?? icon.name ?? null, box: rel(icon), color: getComputedStyle(icon).color } : null,
        };
      });
      // The title bar's two buttons, in points of the window.
      const header = [...elements(document.documentElement)].find((e) => e.localName === 'header' && visible(e)) || null;
      const toggle = (label) => {
        const el = header && all(header).find((e) => e.localName === 'ki-icon-button' && e.getAttribute('label') === label);
        if (!el) return null;
        const r = el.getBoundingClientRect();
        const icon = all(el).find((e) => e.localName === 'ki-icon') || null;
        return { left: round(r.left), top: round(r.top), width: round(r.width), height: round(r.height), fromRight: round(innerWidth - r.right), icon: icon ? icon.getAttribute('name') ?? icon.name ?? null : null };
      };
      return {
        foot: {
          line: eyebrow ? round(eyebrow.getBoundingClientRect().top - n.top) : null,
          eyebrow: eyebrow ? { box: rel(eyebrow), type: type(eyebrow) } : null,
          rows: footRows,
        },
        toggles: { navigator: toggle('Mostrar u ocultar el navegador'), panel: toggle('Mostrar u ocultar el panel') },
        nav: { width: round(n.width), height: round(n.height), padding: getComputedStyle(root).padding, gap: getComputedStyle(root).gap },
        heading: heading ? { box: rel(heading), type: type(heading) } : null,
        help: help ? { box: rel(help) } : null,
        rows,
        tabs: tabs ? { box: rel(tabs) } : null,
        firstTab: first ? { box: rel(first) } : null,
      };
    },
  };
}

const SOURCE = `(${documentsHelpers.toString()})()`;
const FINISH = `(${finishAnimations.toString()})();`;

/** What the author sees in the navigator's section, in the app. */
export const sectionInApp = (browser, names) => browser.execute(`${FINISH} return ${SOURCE}.section(arguments[0]);`, names);

/** The measures of the section in the app, through WebDriver. */
export const measureInApp = (browser, names) => browser.execute(`${FINISH} return ${SOURCE}.measure(arguments[0]);`, names);

/** The measures of the section on a rendered artboard, through Playwright. */
export const measureOnArtboard = (pwPage, names) => pwPage.evaluate(`${SOURCE}.measure(${JSON.stringify(names)})`);
