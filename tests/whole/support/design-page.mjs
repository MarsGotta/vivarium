// The design checks' measures, taken the same way on the app (through WebDriver) and on an artboard
// rendered in WebKit (through Playwright), so that each value the app must have is compared with the
// value the drawing has, read from the drawing itself.
//
// `designHelpers` runs inside the page, as plain source like ui.mjs's helpers. The checks below it run
// in Node on a "screen": `{ ui(name, ...args), design(name, ...args) }`, built by `webdriverScreen`
// for the app or `playwrightScreen` for a rendered artboard.
import assert from 'node:assert/strict';
import { setTimeout as sleep } from 'node:timers/promises';
import { launchApp } from './app.mjs';
import { makeSpace, removeSpace } from './space.mjs';
import { eventually, expandAll, finishAnimations, openBranch, openWork, page, pageHelpers, showsPhrase } from './ui.mjs';

export function designHelpers() {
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
  const visible = (el) => {
    if (!el || !el.isConnected || !el.getClientRects().length) return false;
    for (let a = el; a; a = up(a)) {
      const cs = getComputedStyle(a);
      if (cs.display === 'none' || cs.visibility === 'hidden' || Number(cs.opacity) === 0) return false;
    }
    return true;
  };
  const box = (el) => {
    const r = el.getBoundingClientRect();
    return { left: r.left, top: r.top, right: r.right, bottom: r.bottom, width: r.width, height: r.height };
  };
  // The same five regions as ui.mjs: the title bar, the navigator, the editor, the panel and the status bar.
  const FINDERS = {
    titleBar: (e) => e.localName === 'header',
    // PropLateral names it «Lateral del árbol»; the app and the older boards, «Navegador del árbol».
    navigator: (e) => e.localName === 'nav' && /^(Navegador|Lateral) del árbol$/.test(e.getAttribute('aria-label') ?? ''),
    editor: (e) => e.localName === 'main',
    panel: (e) => e.localName === 'aside' && e.getAttribute('aria-label') === 'Panel',
    statusBar: (e) => e.localName === 'footer',
  };
  const region = (name) => [...elements(document.documentElement)].find((e) => FINDERS[name](e) && visible(e)) || null;
  // The prose: the outermost editable element in the editor region, or, on a drawing, its .vv-prose.
  const proseRoot = () => {
    const main = region('editor');
    if (!main) return null;
    const all = [...elements(main)];
    return (
      all.find((e) => (e.getAttribute('contenteditable') === 'true' || (e.getAttribute('contenteditable') === 'false' && e.classList.contains('ProseMirror'))) && visible(e) && !(up(e) && up(e).isContentEditable)) ||
      all.find((e) => e.classList && e.classList.contains('vv-prose') && visible(e)) ||
      null
    );
  };
  const background = (el) => {
    for (let a = el; a; a = up(a)) {
      const bg = getComputedStyle(a).backgroundColor;
      const m = /rgba?\(([^)]+)\)/.exec(bg);
      if (m) {
        const parts = m[1].split(/[ ,/]+/).filter(Boolean).map(Number);
        if (parts.length < 4 || parts[3] > 0) return bg;
      }
    }
    return getComputedStyle(document.documentElement).backgroundColor;
  };
  const textElement = (scope, text) => {
    for (const el of elements(scope)) {
      for (const n of el.childNodes) {
        if (n.nodeType === 3 && n.data.replace(/\s+/g, ' ').trim() === text && visible(el)) return el;
      }
    }
    return null;
  };
  const fontOf = (el) => {
    const cs = getComputedStyle(el);
    return { family: cs.fontFamily, size: cs.fontSize, lineHeight: cs.lineHeight, weight: cs.fontWeight, color: cs.color };
  };
  const D = {
    // Everything writing-19 and writing-20 compare, on whatever page this runs.
    measure() {
      const regions = {};
      for (const name of Object.keys(FINDERS)) {
        const el = region(name);
        regions[name] = el ? box(el) : null;
      }
      const main = region('editor');
      const title = main ? [...elements(main)].find((e) => e.localName === 'h1' && visible(e)) : null;
      const prose = proseRoot();
      const firstBlock = prose ? [...prose.children].find((c) => visible(c)) || null : null;
      const footer = region('statusBar');
      const saved = footer ? textElement(footer, 'Guardado') : null;
      const nav = region('navigator');
      const panel = region('panel');
      return {
        viewport: { width: innerWidth, height: innerHeight },
        dark: matchMedia('(prefers-color-scheme: dark)').matches,
        regions,
        title: title ? { ...fontOf(title), box: box(title), text: title.textContent.replace(/\s+/g, ' ').trim() } : null,
        firstBlock: firstBlock ? { ...fontOf(firstBlock), box: box(firstBlock) } : null,
        proseSpellcheck: prose ? prose.spellcheck : null,
        backgrounds: {
          editor: main ? background(main) : null,
          navigator: nav ? background(nav) : null,
          panel: panel ? background(panel) : null,
        },
        status: saved ? fontOf(saved) : null,
        fontFaces: [...document.fonts].map((f) => ({ family: f.family.replace(/^["']|["']$/g, ''), weight: f.weight, style: f.style, status: f.status })),
        fontsStatus: document.fonts.status,
      };
    },
    // The boxes of the innermost shown elements whose text, or label, is exactly `text`.
    boxesOf(text, scope) {
      const root = scope ? region(scope) : document.documentElement;
      if (!root) return [];
      const labels = (e) => ['aria-label', 'label', 'title'].map((a) => e.getAttribute(a)).filter(Boolean);
      const hits = [...elements(root)].filter((e) => visible(e) && (e.textContent.replace(/\s+/g, ' ').trim() === text || labels(e).includes(text)));
      const inner = hits.filter((e) => !hits.some((o) => o !== e && e.contains(o)));
      return inner.map(box);
    },
    // Shown controls in a region: links, buttons and their Kimen forms, with their text or label.
    controls(scope) {
      const root = region(scope);
      if (!root) return [];
      const isControl = (e) =>
        (e.localName === 'a' && e.hasAttribute('href')) || e.localName === 'button' || e.localName === 'ki-button' || e.localName === 'ki-icon-button' ||
        e.getAttribute('role') === 'button' || e.localName === 'input' || e.localName === 'select';
      const out = [];
      for (const e of elements(root)) {
        if (!isControl(e) || !visible(e)) continue;
        let nested = false;
        for (let a = up(e); a && a !== root; a = up(a)) if (isControl(a)) nested = true;
        if (nested) continue;
        out.push({ tag: e.localName, text: (e.getAttribute('aria-label') || e.getAttribute('label') || e.textContent).replace(/\s+/g, ' ').trim(), box: box(e) });
      }
      return out;
    },
    // The selection toolbar, as drawn: a shown role="toolbar" named "Acciones sobre la selección".
    selectionToolbars() {
      return [...elements(document.documentElement)]
        .filter((e) => e.getAttribute('role') === 'toolbar' && visible(e))
        .map((e) => e.getAttribute('aria-label') || '');
    },
    clearSelection() {
      getSelection().removeAllRanges();
      return true;
    },
    windowControlsEnd() {
      const lights = document.querySelector('.vv-lights');
      if (!lights) return null;
      return lights.getBoundingClientRect().right + parseFloat(getComputedStyle(lights).marginRight || '0');
    },
  };
  return D;
}

const DESIGN_SOURCE = `(${designHelpers.toString()})()`;
const UI_SOURCE = `(${pageHelpers.toString()})()`;

/** A screen in the app, through WebDriver. */
export function webdriverScreen(browser) {
  return {
    ui: (name, ...args) => page(browser, name, ...args),
    design: (name, ...args) => browser.execute(`(${finishAnimations.toString()})(); const D = ${DESIGN_SOURCE}; return D[${JSON.stringify(name)}].apply(null, arguments);`, ...args),
  };
}

/** A screen in a Playwright page, such as a rendered artboard. */
export function playwrightScreen(pwPage) {
  const call = (source, name, args) => pwPage.evaluate(`${source}[${JSON.stringify(name)}](...${JSON.stringify(args)})`);
  return {
    ui: (name, ...args) => call(UI_SOURCE, name, args),
    design: (name, ...args) => call(DESIGN_SOURCE, name, args),
  };
}

// ── Comparing ───────────────────────────────────────────────────────────────────────────────────

/** Collects every difference before failing, so one run names them all. */
export class Differences {
  constructor(what) {
    this.what = what;
    this.list = [];
  }
  near(name, actual, expected, tolerance) {
    if (typeof actual !== 'number' || Number.isNaN(actual) || Math.abs(actual - expected) > tolerance) {
      this.list.push(`${name} is ${typeof actual === 'number' ? Math.round(actual * 100) / 100 : actual}, expected ${Math.round(expected * 100) / 100}${tolerance ? ` ± ${tolerance}` : ''}`);
    }
  }
  equal(name, actual, expected) {
    if (actual !== expected) this.list.push(`${name} is ${JSON.stringify(actual)}, expected ${JSON.stringify(expected)}`);
  }
  ok(name, value, detail = '') {
    if (!value) this.list.push(`${name}${detail ? `: ${detail}` : ''}`);
  }
  color(name, actual, hex) {
    const got = rgb(actual);
    const want = rgb(hex);
    if (!got || got.some((v, i) => Math.abs(v - want[i]) > (i === 3 ? 0.01 : 0))) this.list.push(`${name} is ${actual}, expected ${hex}`);
  }
  assertNone() {
    assert.equal(this.list.length, 0, `${this.what}:\n  - ${this.list.join('\n  - ')}`);
  }
}

/** [r, g, b, a] from "#RRGGBB" or "rgb(…)"/"rgba(…)"; null when it is neither. */
export function rgb(value) {
  if (!value) return null;
  const hex = /^#([0-9a-f]{6})$/i.exec(value);
  if (hex) return [0, 2, 4].map((i) => parseInt(hex[1].slice(i, i + 2), 16)).concat(1);
  const m = /rgba?\(([^)]+)\)/.exec(value);
  if (!m) return null;
  const parts = m[1].split(/[ ,/]+/).filter(Boolean).map(Number);
  return [parts[0], parts[1], parts[2], parts.length > 3 ? parts[3] : 1];
}

const firstFamily = (family) => (family || '').split(',')[0].trim().replace(/^["']|["']$/g, '');
const px = (value) => parseFloat(value);
const lineHeightPx = (f) => (/px$/.test(f.lineHeight) ? px(f.lineHeight) : parseFloat(f.lineHeight) * px(f.size));

function weightRange(weight) {
  const nums = String(weight).match(/\d+/g)?.map(Number) ?? [];
  if (/normal/.test(weight)) return [400, 400];
  if (/bold/.test(weight)) return [700, 700];
  return nums.length ? [nums[0], nums[nums.length - 1]] : [400, 400];
}

/** Whether a Literata face that covers `weight` has loaded: the text is set in Literata, not in a fallback. */
export function literataLoaded(measure, weight) {
  return measure.fontFaces.some((f) => f.family === 'Literata' && f.status === 'loaded' && f.style === 'normal' && weightRange(f.weight)[0] <= weight && weight <= weightRange(f.weight)[1]);
}

/**
 * The sizes and the type of the workspace with part 2 open, as writing-19 states them:
 * `literal` holds the scenario's numbers; `drawn` is the same measure on the artboard, for the widths
 * the scenario takes from the drawing.
 */
export function checkSizesAndType(measure, literal, drawn, { what, fontsMustLoad = true } = {}) {
  const d = new Differences(what);
  d.equal('the viewport', `${measure.viewport.width}×${measure.viewport.height}`, `${literal.viewport.width}×${literal.viewport.height}`);
  const r = measure.regions;
  for (const name of ['titleBar', 'navigator', 'editor', 'panel', 'statusBar']) d.ok(`the ${name} region is on screen`, r[name]);
  if (r.titleBar) d.near('the title bar height', r.titleBar.height, literal.titleBar, 0.5);
  for (const name of ['navigator', 'editor', 'panel']) if (r[name]) d.near(`the ${name} height (the row below the title bar)`, r[name].height, literal.row, 0.5);
  if (r.statusBar) d.near('the status bar height', r.statusBar.height, literal.statusBar, 0.5);
  for (const name of ['navigator', 'editor', 'panel']) {
    if (r[name] && drawn.regions[name]) d.near(`the ${name} width (drawn ${drawn.regions[name].width.toFixed(2)})`, r[name].width, drawn.regions[name].width, literal.widthTolerance);
  }
  d.ok('the editor shows prose', measure.firstBlock);
  d.ok('the editor shows a title', measure.title);
  if (measure.firstBlock && r.editor) {
    d.near("the editor's text column width", measure.firstBlock.box.width, literal.column.width, 0.5);
    const columnTop = Math.min(measure.firstBlock.box.top, measure.title ? measure.title.box.top : Infinity);
    d.near('where the text column starts below the top of the editor', columnTop - r.editor.top, literal.column.top, 0.5);
    if (drawn.firstBlock && drawn.regions.editor) {
      d.near('where the text column starts from the left of the editor (as drawn)', measure.firstBlock.box.left - r.editor.left, drawn.firstBlock.box.left - drawn.regions.editor.left, literal.widthTolerance);
    }
  }
  if (measure.title) {
    d.equal('the title', measure.title.text, literal.title.text);
    d.equal("the title's font", firstFamily(measure.title.family), literal.title.family);
    d.near("the title's size", px(measure.title.size), literal.title.size, 0);
    d.near("the title's line height", lineHeightPx(measure.title), literal.title.lineHeight, 0.05);
    d.near("the title's weight", Number(measure.title.weight), literal.title.weight, 0);
  }
  if (measure.firstBlock) {
    d.equal("the prose's font", firstFamily(measure.firstBlock.family), literal.prose.family);
    d.near("the prose's size", px(measure.firstBlock.size), literal.prose.size, 0);
    d.near("the prose's line height", lineHeightPx(measure.firstBlock) / px(measure.firstBlock.size), literal.prose.lineHeight, 0.001);
  }
  if (measure.status) d.near("the status bar's text size", px(measure.status.size), literal.statusText.size, 0);
  else d.ok('the status bar shows "Guardado"', false);
  if (fontsMustLoad) {
    d.ok('Literata at weight 500 has loaded for the title', literataLoaded(measure, literal.title.weight), `faces: ${JSON.stringify(measure.fontFaces.filter((f) => /literata/i.test(f.family)))}`);
    d.ok('Literata at weight 400 has loaded for the prose', literataLoaded(measure, 400), `faces: ${JSON.stringify(measure.fontFaces.filter((f) => /literata/i.test(f.family)))}`);
  }
  d.assertNone();
}

/** The colors of writing-19 (light) or writing-20 (dark). */
export function checkColors(measure, palette, { what } = {}) {
  const d = new Differences(what);
  d.color("the editor's background", measure.backgrounds.editor, palette.editor);
  d.color("the navigator's background", measure.backgrounds.navigator, palette.navigator);
  d.color("the panel's background", measure.backgrounds.panel, palette.panel);
  d.color('the prose', measure.firstBlock?.color, palette.prose);
  d.color("the status bar's text", measure.status?.color, palette.statusText);
  d.assertNone();
}

// ── writing-18: only what works is shown ────────────────────────────────────────────────────────

/** Every region keeps the size it has in the drawing (within 1 point). */
export function checkRegionsAsDrawn(measure, drawn, d) {
  for (const name of ['titleBar', 'navigator', 'editor', 'panel', 'statusBar']) {
    const a = measure.regions[name];
    const b = drawn.regions[name];
    if (!a) {
      d.ok(`the ${name} region is on screen`, false);
      continue;
    }
    d.near(`the ${name} width (drawn ${b.width.toFixed(2)})`, a.width, b.width, 1);
    d.near(`the ${name} height (drawn ${b.height.toFixed(2)})`, a.height, b.height, 1);
  }
}

/**
 * writing-18 on any screen with part 2 open: every region keeps its drawn size, the drawn copy in
 * `expected` shows where it is drawn, and nothing that does not work yet is shown.
 */
export async function checkOnlyWhatWorks(screen, drawn, expected, { what }) {
  const d = new Differences(what);
  const measure = await screen.design('measure');
  checkRegionsAsDrawn(measure, drawn, d);

  // The title bar: the window controls and the crumb, and nothing else.
  // Corrected for norm-check (norm-9: "the title bar's "Comprobar" matches the design canvas"): once that change ships, the
  // title bar also shows "Comprobar" where BarraTitulo.dc.html draws it. `expected.titleBarMay` lists the controls that
  // later changes show: each may follow the crumb, and no other control may.
  // Corrected for the owner report of 2026-12-12 (trail-1, @assumed): the trail also names the space before the work.
  const titleText = ((await screen.ui('shownText', 'titleBar')) ?? '').replace(new RegExp(`^\\S+ / (?=${expected.work} )`), '');
  const may = expected.titleBarMay ?? [];
  d.ok(
    'what the title bar shows',
    titleText === expected.titleBar || (may.length > 0 && titleText === `${expected.titleBar} ${may.join(' ')}`),
    `it shows ${JSON.stringify(titleText)}, expected ${JSON.stringify(expected.titleBar)}${may.length ? ` with ${may.map((m) => JSON.stringify(m)).join(', ')} after it` : ''}`,
  );
  const titleControls = await screen.design('controls', 'titleBar');
  // Copy-1 requires the labeled menu button in addition to the title bar's visible text.
  const required = expected.titleBarRequired ?? [];
  // «Atrás» is in the bar of every view of a work, as BarraTitulo draws it.
  const allowed = [expected.work, ...may, ...required, 'Atrás', 'Adelante'];
  const others = titleControls.filter((c) => !allowed.includes(c.text) && !c.text.startsWith('Biblioteca · '));
  d.ok('the title bar has only the controls that work', others.length === 0, others.map((c) => `<${c.tag}> "${c.text}"`).join(', '));
  for (const label of required) {
    d.equal(`the title bar shows "${label}" once`, titleControls.filter((c) => c.text === label).length, 1);
  }
  const crumb = await screen.design('boxesOf', expected.work, 'titleBar');
  d.ok(`the title bar shows "${expected.work}" once`, crumb.length === 1, `found ${crumb.length}`);
  if (crumb.length && drawn.windowControlsEnd != null) {
    d.ok('the window controls keep their drawn place at the left of the title bar', crumb[0].left >= drawn.windowControlsEnd - 1, `"${expected.work}" starts at ${crumb[0].left}, the drawn controls end at ${drawn.windowControlsEnd}`);
  }

  // The navigator.
  for (const copy of expected.navigator) d.ok(`the navigator shows "${copy}"`, (await screen.ui('find', copy, 'navigator')).length > 0);
  const rows = ((await screen.ui('rows')) ?? []).map((r) => `${r.label}${r.status ? ` + ${r.status}` : ''}`);
  d.equal("the navigator's rows", rows.join(' | '), expected.rows.join(' | '));

  // The editor: the title with its badge under it, above the prose.
  const title = measure.title;
  d.equal("the editor's title", title?.text, expected.title);
  const badges = await screen.design('boxesOf', expected.badge, 'editor');
  d.ok(`the editor shows the badge "${expected.badge}" once`, badges.length === 1, `found ${badges.length}`);
  if (title && badges.length === 1) {
    // PropEscribir draws the line under the title: the badge opens it, with the reading time after it, and the title is alone above.
    d.ok('the badge sits under the title, at its left', badges[0].top >= title.box.bottom - 1 && Math.abs(badges[0].left - title.box.left) <= 1, JSON.stringify({ badge: badges[0], title: title.box }));
    if (measure.firstBlock) d.ok('the title and its badge sit above the prose', badges[0].bottom <= measure.firstBlock.box.top && title.box.bottom <= measure.firstBlock.box.top);
  }

  // The panel and the status bar.
  for (const copy of expected.panel) d.ok(`the panel shows "${copy}"`, (await screen.ui('find', copy, 'panel')).length > 0);
  for (const copy of expected.statusBar) d.ok(`the status bar shows "${copy}"`, (await screen.ui('find', copy, 'statusBar')).length > 0);

  // What does not work yet is not shown.
  const words = (await screen.ui('shownWords', null)) ?? [];
  for (const phrase of expected.notShown) d.ok(`the screen does not show "${phrase}"`, !showsPhrase(words, phrase));
  const spelling = words.filter((w) => /(^|\s)(\d+|Sin) faltas?(\s|$)/i.test(w));
  d.ok('the screen does not show the spelling count', spelling.length === 0, spelling.join(', '));
  const underlines = await screen.ui('underlinesInProse');
  d.ok('the editor shows prose to look at for underlines', Array.isArray(underlines));
  d.ok('the prose shows no underline', Array.isArray(underlines) && underlines.length === 0, (underlines ?? []).join(', '));
  d.ok("the prose is not under WebKit's own spelling check, which underlines words", measure.proseSpellcheck === false, `spellcheck is ${measure.proseSpellcheck}`);

  // Comments-4 brings the selection toolbar with its working action.
  let selected = false;
  try {
    selected = await screen.ui('selectWord', expected.select.block, expected.select.word);
  } catch (error) {
    selected = String(error.message || error).split('\n')[0];
  }
  d.ok(`a word of the prose can be selected ("${expected.select.word}")`, selected === true, String(selected));
  await sleep(800);
  const toolbars = await screen.design('selectionToolbars');
  d.ok('selecting text shows the selection toolbar', toolbars.includes(expected.selectionToolbar), toolbars.join(', '));
  const withSelection = (await screen.ui('shownWords', null)) ?? [];
  d.ok('the working selection action is available', showsPhrase(withSelection, expected.selectionAction));
  for (const control of expected.selectionControls ?? []) d.ok(`selecting text does not show "${control}"`, !showsPhrase(withSelection, control));
  // What the selection bar draws and works (SinIA.dc.html): bold and italic, and the question to the AI kept in place but unavailable with no AI.
  for (const control of expected.selectionRequired ?? []) d.ok(`selecting text shows "${control}"`, showsPhrase(withSelection, control));
  if (expected.selectionHint) d.ok(`selecting text says "${expected.selectionHint}"`, showsPhrase(withSelection, expected.selectionHint));
  if (expected.selectionDisabled) {
    const asks = await screen.ui('find', expected.selectionDisabled, null);
    const unavailable = await screen.ui('isDisabled', expected.selectionDisabled, null);
    d.ok(`"${expected.selectionDisabled}" is shown unavailable`, asks.length > 0 && unavailable === true, JSON.stringify({ asks, unavailable }));
  }
  await screen.design('clearSelection');
  d.assertNone();
}

// ── Opening part 2 in the app ───────────────────────────────────────────────────────────────────

/** Makes the web view exactly `width`×`height` points by correcting the window by the difference. */
/**
 * Reads `read()` until two reads, a moment apart, say the same: what the screen measures once its fonts have loaded and
 * its lists are drawn, not the frame in between. On a busy machine the last frames come late; the check measures what
 * stays, never a fixed wait.
 */
export async function settled(browser, read, { gap = 250, timeout = 30_000 } = {}) {
  await eventually(() => browser.execute('return document.fonts.status'), (status) => status === 'loaded', { message: 'the fonts finishing loading' });
  const deadline = Date.now() + timeout;
  let before = JSON.stringify(await read());
  for (;;) {
    await sleep(gap);
    const after = JSON.stringify(await read());
    if (after === before) return JSON.parse(after);
    if (Date.now() > deadline) throw new Error(`the screen kept changing for ${timeout} ms; last two reads differ`);
    before = after;
  }
}

export async function sizeViewport(browser, width, height) {
  for (let attempt = 0; attempt < 3; attempt++) {
    const inner = await browser.execute('return [innerWidth, innerHeight]');
    if (inner[0] === width && inner[1] === height) return;
    const rect = await browser.getWindowRect();
    await browser.setWindowRect(null, null, rect.width + width - inner[0], rect.height + height - inner[1]);
    await sleep(300);
  }
  const inner = await browser.execute('return [innerWidth, innerHeight]');
  assert.deepEqual(inner, [width, height], `the window could not be sized to a ${width}×${height} web view`);
}

// ── The appearance for one launch ───────────────────────────────────────────────────────────────
//
// The debug build's setting VIVARIUM_DEBUG_APPEARANCE=light|dark opens its window in that appearance,
// whatever macOS uses (the person's decision, 2026-12-08). The checks pass it through launchApp and
// then assert that the web view reports it (prefers-color-scheme), so a setting that does nothing fails.

/**
 * Opens a fresh copy of the Tidewater space in the app, in the `appearance` ("Light" or "Dark") asked through VIVARIUM_DEBUG_APPEARANCE,
 * with a 1440×900 web view, and opens part 2 from the navigator. `prepare`, when given, adds to the copy before the app opens it.
 */
export async function openPart2(appearance, { width = 1440, height = 900, prepare } = {}) {
  const space = makeSpace();
  prepare?.(space);
  let app;
  try {
    app = await launchApp(space, { appearance: appearance.toLowerCase() });
    const { browser } = app;
    await sizeViewport(browser, width, height);
    await openWork(browser);
    await expandAll(browser);
    await openBranch(browser, 'Parte (II)');
    // Corrected for resume-9: opening the work from the library now shows the resume offer ("Dónde estamos" and "Seguir
    // en…") above the branch to follow until the author chooses a branch in the navigator, and part 2 is already open then,
    // so choosing it does not change the editor. These checks start from part 2 once the offer is gone, as writing-15,
    // writing-18, writing-19 and writing-20 say ("opens part 2"). Nothing is waited for where the work has no resume.
    await eventually(
      async () => (await page(browser, 'shownWords', 'editor')) ?? [],
      (words) => !showsPhrase(words, 'Dónde estamos') && !words.some((w) => /^Seguir en\b/.test(w)),
      { timeout: 10_000, message: 'the resume offer gone once part 2 is chosen in the navigator (resume-9)' },
    );
    await eventually(() => browser.execute('return document.fonts.status'), (s) => s === 'loaded', { timeout: 10_000, message: 'the fonts finishing loading' });
    await sleep(300);
  } catch (error) {
    if (app) await app.close();
    removeSpace(space);
    throw error;
  }
  return {
    app,
    browser: app.browser,
    screen: webdriverScreen(app.browser),
    async close() {
      await app.close();
      removeSpace(space);
    },
  };
}

/** The measures of a rendered artboard, with where its drawn window controls end. */
export async function drawnMeasures(renderer, name) {
  const { page: pw } = await renderer.render(name);
  const screen = playwrightScreen(pw);
  const measure = await screen.design('measure');
  measure.windowControlsEnd = await screen.design('windowControlsEnd');
  return { measure, page: pw, screen };
}
