// resume-6's measures: the "Dónde estamos" section and the editor below it, read the same way from the app
// (through WebDriver) and from the artboard Retomar.dc.html or OscuroRetomar.dc.html rendered in WebKit
// (through Playwright), so that each value the app must have is compared with the value the drawing has.
//
// What is compared is what does not depend on the letters a font draws: the drawing is rendered without the
// fonts the app ships (design/README.md), so the width of a word differs between the two. A box that sits
// after a word is compared by its distance from that word, and a block of text by its place and its line box.
// The drawing Retomar draws no panel, and the owner decided on 2026-12-11 that the app shows it from the first moment
// (resume-6). The editor's width and place are therefore compared with the workspace as it is drawn with the panel
// (Main.dc.html), and the card, the title and the prose are compared by where they sit in the editor's column (from
// the section's own edge and from the middle of the editor), which is what Retomar draws and does not depend on the panel.
import { Differences } from './design-page.mjs';

/** Runs inside the page, as plain source: gives the measures of the resume on whatever page it is called. */
export function resumeDesignHelpers() {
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
  const textOf = (root) => {
    const parts = [];
    const visit = (el) => {
      if (SKIP.has(el.tagName)) return;
      for (const n of el.childNodes) if (n.nodeType === 3 && n.data.trim() && visible(n.parentElement)) parts.push(n.data);
      if (el.shadowRoot) for (const c of el.shadowRoot.children) visit(c);
      for (const c of el.children) visit(c);
    };
    visit(root);
    return norm(parts.join(' '));
  };
  const round = (v) => Math.round(v * 100) / 100;
  const everything = () => [...elements(document.documentElement)].filter((e) => !SKIP.has(e.tagName) && visible(e));
  const innermost = (list) => list.filter((e) => !list.some((o) => o !== e && contains(e, o)));
  const byText = (re, within) => innermost(everything().filter((e) => (!within || contains(within, e)) && re.test(textOf(e))));
  const firstFamily = (family) => (family || '').split(',')[0].trim().replace(/^["']|["']$/g, '');

  const D = {
    measure(prose) {
      const main = everything().find((e) => e.localName === 'main');
      if (!main) return { main: null };
      const m = main.getBoundingClientRect();
      const rel = (el) => {
        const r = el.getBoundingClientRect();
        return { left: round(r.left - m.left), top: round(r.top - m.top), width: round(r.width), height: round(r.height), right: round(r.right - m.left), bottom: round(r.bottom - m.top) };
      };
      // Where a box sits in the window, not in the editor: a panel beside the editor moves the paper
      // and everything centered in it, which a measure taken inside the editor alone cannot see.
      const win = (el) => {
        const r = el.getBoundingClientRect();
        return { left: round(r.left), top: round(r.top), width: round(r.width), height: round(r.height) };
      };
      const style = (el) => {
        const cs = getComputedStyle(el);
        return {
          family: firstFamily(cs.fontFamily), size: cs.fontSize, weight: cs.fontWeight, lineHeight: cs.lineHeight, color: cs.color,
          background: cs.backgroundColor, radius: cs.borderRadius, padding: cs.padding, gap: cs.gap, direction: cs.flexDirection,
        };
      };
      const escaped = prose.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
      const paragraph = byText(new RegExp(`^${escaped}$`, 'u'), main)[0] || null;
      const heading = byText(/^Dónde estamos$/u, main)[0] || null;
      const section = paragraph && heading ? [...everything()].filter((e) => contains(e, paragraph) && contains(e, heading)).pop() || null : null;
      const day = byText(/^(·\s*)?(escrito al cerrar el ciclo|editado)\b/u, main)[0] || null;
      const button = byText(/^Seguir en\b/u, main)[0] || null;
      const last = byText(/^Lo último que escribiste\b/u, main)[0] || null;
      const icon = section ? [...elements(section)].find((e) => e.localName === 'ki-icon' && e.getAttribute('name') === 'map-pin' && visible(e)) || null : null;
      const title = [...elements(main)].find((e) => e.localName === 'h1' && visible(e)) || null;
      const badge = [...elements(main)].find((e) => e.localName === 'ki-badge' && visible(e)) || null;
      const proseRoot = (() => {
        const editable = [...elements(main)].find((e) => (e.getAttribute('contenteditable') === 'true' || (e.getAttribute('contenteditable') === 'false' && e.classList.contains('ProseMirror'))) && visible(e) && !(up(e) && up(e).isContentEditable));
        return editable || [...elements(main)].find((e) => e.classList && e.classList.contains('vv-prose') && visible(e)) || null;
      })();
      const proseBlocks = proseRoot ? [...proseRoot.children].filter((c) => visible(c)) : [];
      const prose1 = proseBlocks[0] || null;
      const proseLast = proseBlocks[proseBlocks.length - 1] || null;
      // The resume opens with a visible inline bar at the end of the last paragraph.
      const caret = (() => {
        if (!proseRoot || !proseLast) return null;
        const measureBar = (cs, width) => ({
          atEnd: true,
          width: round(width),
          color: cs.backgroundColor,
        });
        const isBar = (cs) => cs.display === 'inline-block' && cs.position === 'static' &&
          cs.visibility === 'visible' && Number(cs.opacity) === 1 && parseFloat(cs.height) > 0;
        const after = getComputedStyle(proseLast, '::after');
        if (after.content === '""' && isBar(after)) return measureBar(after, parseFloat(after.width));
        const bar = proseLast.lastChild;
        if (bar?.nodeType === Node.ELEMENT_NODE && !bar.textContent && visible(bar)) {
          const cs = getComputedStyle(bar);
          if (isBar(cs)) return measureBar(cs, bar.getBoundingClientRect().width);
        }
        let active = document.activeElement;
        while (active && active.shadowRoot && active.shadowRoot.activeElement) active = active.shadowRoot.activeElement;
        const sel = getSelection();
        if (!active || !contains(proseRoot, active) || !sel?.isCollapsed || !sel.rangeCount) return null;
        const rest = sel.getRangeAt(0).cloneRange();
        const start = rest.startContainer;
        if (!proseLast.contains(start)) return null;
        rest.setEnd(proseLast, proseLast.childNodes.length);
        const cs = getComputedStyle(start.nodeType === Node.ELEMENT_NODE ? start : start.parentElement);
        // A collapsed range supplies a position, but has no width for the browser-painted caret.
        // Report that missing measurement so a native selection alone cannot satisfy the design.
        return { atEnd: rest.toString().length === 0, width: null, color: cs.caretColor };
      })();
      const inner = button && button.shadowRoot ? button.shadowRoot.querySelector('button') : null;
      const some = (el, extra) => (el ? { box: rel(el), win: win(el), text: textOf(el), style: style(el), ...(extra || {}) } : null);
      const gapBetween = (a, b) => (a && b ? round(b.getBoundingClientRect().left - a.getBoundingClientRect().right) : null);
      return {
        viewport: { width: innerWidth, height: innerHeight },
        dark: matchMedia('(prefers-color-scheme: dark)').matches,
        main: { left: round(m.left), top: round(m.top), width: round(m.width), height: round(m.height), background: getComputedStyle(main).backgroundColor, padding: getComputedStyle(main).padding },
        section: some(section),
        icon: icon ? { box: rel(icon), color: getComputedStyle(icon).color } : null,
        heading: some(heading),
        day: some(day, { gapFromHeading: gapBetween(heading, day) }),
        paragraph: some(paragraph),
        button: some(button, { inner: inner ? { background: getComputedStyle(inner).backgroundColor, color: getComputedStyle(inner).color, radius: getComputedStyle(inner).borderRadius, height: round(inner.getBoundingClientRect().height), family: firstFamily(getComputedStyle(inner).fontFamily), size: getComputedStyle(inner).fontSize, weight: getComputedStyle(inner).fontWeight } : null }),
        last: some(last, { gapFromButton: gapBetween(button, last) }),
        title: some(title),
        badge: badge ? { box: rel(badge), text: textOf(badge), gapFromTitle: gapBetween(title, badge) } : null,
        firstBlock: some(prose1),
        lastBlock: some(proseLast),
        caret,
        words: everything().flatMap((e) => [...e.childNodes].filter((n) => n.nodeType === 3 && n.data.trim()).map((n) => norm(n.data)).concat(['aria-label', 'label', 'title'].map((a) => e.getAttribute(a)).filter(Boolean).map(norm))),
      };
    },
  };
  return D;
}

const SOURCE = `(${resumeDesignHelpers.toString()})()`;

/** The measures on a Playwright page (an artboard). */
export const measureOnArtboard = (pwPage, prose) => pwPage.evaluate(`${SOURCE}.measure(${JSON.stringify(prose)})`);

/** The measures in the app, through WebDriver. */
export const measureInApp = (browser, prose) => browser.execute(`return ${SOURCE}.measure(arguments[0]);`, prose);

/** Whether an `rgb(r, g, b)` background is dark: a drawing's own appearance, read from its colors. */
function drawnIsDark(background) {
  const channels = /^rgba?\((\d+),\s*(\d+),\s*(\d+)/.exec(background || '');
  return channels ? (Number(channels[1]) + Number(channels[2]) + Number(channels[3])) / 3 < 128 : false;
}

/**
 * Every difference between the app's resume and the drawing's, as the scenario states them: layout, spacing, sizes,
 * type, colors, icons and copy. Collects them all before failing, so one run names each.
 */
export function compareResume(app, drawn, { what, layout }) {
  const d = new Differences(what);
  const one = (name, a, b) => {
    d.ok(`${name} is shown in the app`, a);
    d.ok(`${name} is shown in the drawing`, b);
    return a && b;
  };
  // The app's editor is narrower than the drawing's, which has no panel beside it, and the section stays in the middle
  // of it: a horizontal place is read from the section's own left edge, and the section's from the middle of the editor.
  const fromSection = (m, el) => el.box.left - m.section.box.left;
  const geometry = (name, a, b, keys, tolerance = 1) => {
    for (const key of keys) {
      if (key === 'left' && app.section && drawn.section) d.near(`${name}: left, from the left edge of the section`, fromSection(app, a), fromSection(drawn, b), tolerance);
      else d.near(`${name}: ${key}`, a.box[key], b.box[key], tolerance);
    }
  };
  const type = (name, a, b, keys = ['family', 'size', 'weight', 'lineHeight', 'color']) => {
    // A line the drawing leaves at its natural height ("normal") is judged by its box's height instead.
    for (const key of keys) if (!(key === 'lineHeight' && b.style.lineHeight === 'normal')) d.equal(`${name}: ${key}`, a.style[key], b.style[key]);
  };

  d.equal('the window', `${app.viewport.width}×${app.viewport.height}`, `${drawn.viewport.width}×${drawn.viewport.height}`);
  // Corrected (resume-6, dark): the dark artboard is dark by its class and its colors, so the page itself reads as light
  // (prefers-color-scheme is false there), while the app is dark by the system's setting, which the debug build is asked for.
  // The app must be in the appearance the drawing shows: dark when the drawing's own editor background is dark.
  d.equal('the appearance (prefers-color-scheme dark)', app.dark, drawnIsDark(drawn.main && drawn.main.background));
  d.ok('the editor region is on screen', app.main && drawn.main);
  if (!app.main || !drawn.main) {
    d.assertNone();
    return;
  }
  d.near("the editor region's height", app.main.height, drawn.main.height, 1);
  d.equal("the editor region's background", app.main.background, drawn.main.background);
  // The paper's width and its place in the window are the workspace's with the panel, as Main.dc.html draws it:
  // the editor is narrowed by the panel beside it, and the card and the text keep their column inside it.
  d.ok('the workspace with the panel is drawn (layout)', layout);
  if (layout) {
    d.near("the editor region's width in the window (as Main draws it, with the panel)", app.main.width, layout.width, 1);
    d.near("the editor region's left edge in the window (as Main draws it)", app.main.left, layout.left, 1);
  }

  if (one('the section "Dónde estamos"', app.section, drawn.section)) {
    geometry('the section', app.section, drawn.section, ['top', 'width', 'height']);
    const middle = (m) => m.section.box.left + m.section.box.width / 2 - m.main.width / 2;
    d.near("the section's place: its distance from the middle of the editor", middle(app), middle(drawn), 1);
    d.near("the section's top in the window", app.section.win.top, drawn.section.win.top, 1);
    d.near("the section's width", app.section.win.width, drawn.section.win.width, 1);
    // How the section is built (its padding, its gap, its direction) is judged by where each of its parts lands, below.
    type('the section', app.section, drawn.section, ['background', 'radius']);
  }
  if (one('the pin icon', app.icon, drawn.icon)) {
    geometry('the icon', app.icon, drawn.icon, ['left', 'top', 'width', 'height']);
    d.equal('the icon: color', app.icon.color, drawn.icon.color);
  }
  if (one('the name "Dónde estamos"', app.heading, drawn.heading)) {
    d.equal('the name: copy', app.heading.text, drawn.heading.text);
    geometry('the name', app.heading, drawn.heading, ['left', 'top', 'height']);
    type('the name', app.heading, drawn.heading);
  }
  if (one('the line saying when it was written', app.day, drawn.day)) {
    d.equal('the day line: copy', app.day.text, drawn.day.text);
    geometry('the day line', app.day, drawn.day, ['top', 'height']);
    d.near('the day line: distance from the name', app.day.gapFromHeading, drawn.day.gapFromHeading, 1);
    type('the day line', app.day, drawn.day);
  }
  if (one('the text of "Dónde estamos"', app.paragraph, drawn.paragraph)) {
    d.equal('the text: copy', app.paragraph.text, drawn.paragraph.text);
    geometry('the text', app.paragraph, drawn.paragraph, ['left', 'top', 'width', 'height']);
    type('the text', app.paragraph, drawn.paragraph);
  }
  if (one('the button "Seguir en…"', app.button, drawn.button)) {
    d.equal('the button: copy', app.button.text, drawn.button.text);
    geometry('the button', app.button, drawn.button, ['left', 'top', 'height']);
    d.ok('the button is a Kimen button', app.button.inner, 'no <button> inside it');
    if (app.button.inner && drawn.button.inner) {
      // Corrected (resume-6, dark): the dark artboard marks its Kimen theme on a wrapper, which declares Kimen's own body face
      // ("Instrument Sans") inside the stand-in render, while the drawing's text and the light drawing's button are in the
      // interface face. The button must be set in the interface face the drawing sets its own name in.
      const face = drawn.heading ? drawn.heading.style.family : drawn.button.inner.family;
      for (const key of ['background', 'color', 'radius', 'height', 'family', 'size', 'weight']) d.equal(`the button: ${key}`, app.button.inner[key], key === 'family' ? face : drawn.button.inner[key]);
    }
  }
  if (one('the line "Lo último que escribiste…"', app.last, drawn.last)) {
    d.equal('the time line: copy', app.last.text, drawn.last.text);
    geometry('the time line', app.last, drawn.last, ['top', 'height']);
    d.near('the time line: distance from the button', app.last.gapFromButton, drawn.last.gapFromButton, 1);
    type('the time line', app.last, drawn.last);
  }
  if (one("the editor's title", app.title, drawn.title)) {
    d.equal('the title: copy', app.title.text, drawn.title.text);
    geometry('the title', app.title, drawn.title, ['left', 'top', 'height']);
    type('the title', app.title, drawn.title);
  }
  if (one("the title's badge", app.badge, drawn.badge)) {
    d.equal('the badge: copy', app.badge.text, drawn.badge.text);
    geometry('the badge', app.badge, drawn.badge, ['top', 'height']);
    // The badge opens the line under the title (PropEscribir), so what is compared is how far below the title it sits.
    d.near('the badge: distance below the title', app.badge.box.top - app.title.box.bottom, drawn.badge.box.top - drawn.title.box.bottom, 1);
  }
  // Where the drawing shows its own prose of part 2, the editor shows part 2's prose in the same place and style.
  if (one("the prose's first paragraph", app.firstBlock, drawn.firstBlock)) {
    geometry('the prose', app.firstBlock, drawn.firstBlock, ['left', 'top', 'width']);
    type('the prose', app.firstBlock, drawn.firstBlock, ['family', 'size', 'weight', 'lineHeight']);
    // The drawing dims its earlier paragraphs (--vv-ink-2): the first paragraph must be in that dimmed ink, not
    // in the full ink of the paragraph that holds the cursor. Accepting either would pass a screen that dims nothing.
    d.equal("the prose's first paragraph ink (the drawing's dimmed ink)", app.firstBlock.style.color, drawn.firstBlock.style.color);
  }
  if (one("the prose's last paragraph", app.lastBlock, drawn.lastBlock)) {
    type('the last paragraph', app.lastBlock, drawn.lastBlock, ['family', 'size', 'weight', 'lineHeight']);
    d.equal("the prose's last paragraph ink (the drawing's full ink)", app.lastBlock.style.color, drawn.lastBlock.style.color);
  }
  // The drawing puts a cursor at the end of the last paragraph; the resume must show one there, in the same ink.
  if (one('the cursor', app.caret, drawn.caret)) {
    d.ok('the cursor is at the end of the last paragraph in the app', app.caret.atEnd);
    d.ok('the cursor is at the end of the last paragraph in the drawing', drawn.caret.atEnd);
    d.ok('the cursor has a measurable width in the drawing', drawn.caret.width > 0);
    d.near('the cursor: width', app.caret.width, drawn.caret.width, 0);
    d.equal('the cursor: color', app.caret.color, drawn.caret.color);
  }
  d.assertNone();
}
