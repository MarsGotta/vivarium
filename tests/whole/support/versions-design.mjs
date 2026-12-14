// The measures of the versions screen — the panel with its list and the read-only view of a version — read
// the same way from the app (through WebDriver) and from the artboards Versiones.dc.html and
// OscuroVersiones.dc.html rendered in WebKit (through Playwright), so that each value the app must have is
// compared with the value the drawing has, read from the drawing itself.
//
// What is compared is what the drawing decides: the sizes and places of the panel, of the list and of each
// row, of the bar and of the column, the type and the colors, the copy and which row is selected. The prose
// of the version is set in Literata, which the app ships and the drawing cannot load (design/README.md), so
// the height of the text itself is left out; its column, its place and its type are compared.
import { Differences } from './design-page.mjs';

/** Runs inside the page, as plain source: the measures of the versions screen on whatever page it is called. */
export function versionsDesignHelpers() {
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
  const all = (root = document.documentElement) => [...elements(root)];
  const round = (v) => Math.round(v * 100) / 100;
  const box = (el) => {
    const r = el.getBoundingClientRect();
    return { left: round(r.left), top: round(r.top), width: round(r.width), height: round(r.height) };
  };
  const firstFamily = (family) => (family || '').split(',')[0].trim().replace(/^["']|["']$/g, '');
  const style = (el) => {
    const cs = getComputedStyle(el);
    return {
      family: firstFamily(cs.fontFamily),
      size: cs.fontSize,
      weight: cs.fontWeight,
      lineHeight: cs.lineHeight,
      color: cs.color,
      background: cs.backgroundColor,
      radius: cs.borderRadius,
      padding: cs.padding,
      gap: cs.gap,
      borderBottomWidth: cs.borderBottomWidth,
      borderBottomColor: cs.borderBottomColor,
      margin: cs.margin,
    };
  };
  const ownText = (el) => norm([...el.childNodes].filter((n) => n.nodeType === 3 && n.data.trim()).map((n) => n.data).join(''));
  const panelOf = () => all().find((e) => e.localName === 'aside' && e.getAttribute('aria-label') === 'Panel' && visible(e)) || null;
  const mainOf = () => all().find((e) => e.localName === 'main' && visible(e)) || null;
  const some = (el, extra) => (el ? { ...box(el), ...(extra || {}) } : null);

  const D = {
    measure() {
      const panel = panelOf();
      const main = mainOf();
      const strip = panel ? all(panel).find((e) => e.localName === 'ki-tabs' && visible(e)) : null;
      const tabs = panel ? all(panel).filter((e) => e.localName === 'ki-tab' && visible(e)) : [];
      const list = panel ? all(panel).find((e) => e.localName === 'ki-list' && visible(e)) : null;
      const head = list && list.parentElement ? list.parentElement.previousElementSibling : null;
      const title = head ? all(head).find((e) => e.localName === 'span' && visible(e) && !e.classList.contains('vv-meta')) : null;
      const hint = head ? all(head).find((e) => e.classList && e.classList.contains('vv-meta') && visible(e)) : null;
      const items = list ? [...list.children].filter((e) => e.localName === 'ki-list-item' && visible(e)) : [];
      const rows = items.map((item) => {
        const secondary = [...item.children].find((c) => c.getAttribute('slot') === 'secondary');
        const primarySpan = item.shadowRoot ? item.shadowRoot.querySelector('.primary') : null;
        const secondarySpan = item.shadowRoot ? item.shadowRoot.querySelector('.secondary') : null;
        return {
          primary: ownText(item),
          secondary: secondary ? norm(secondary.textContent) : '',
          selected: item.selected === true || item.getAttribute('aria-selected') === 'true' || item.hasAttribute('selected'),
          ...box(item),
          primaryStyle: primarySpan ? { size: getComputedStyle(primarySpan).fontSize, weight: getComputedStyle(primarySpan).fontWeight, color: getComputedStyle(primarySpan).color } : null,
          secondaryStyle: secondarySpan ? { size: getComputedStyle(secondarySpan).fontSize, color: getComputedStyle(secondarySpan).color } : null,
        };
      });
      const bar = main ? all(main).find((e) => e.getAttribute('role') === 'status' && visible(e)) : null;
      const icon = bar ? all(bar).find((e) => e.localName === 'ki-icon' && e.getAttribute('name') === 'history' && visible(e)) : null;
      const strong = bar ? all(bar).find((e) => e.localName === 'strong' && visible(e)) : null;
      const soloSpans = bar ? all(bar).filter((e) => e.localName === 'span' && /solo lectura/.test(e.textContent) && visible(e)) : [];
      const solo = soloSpans.filter((e) => !soloSpans.some((o) => o !== e && contains(e, o)))[0] || null;
      const buttons = bar
        ? all(bar)
            .filter((e) => e.localName === 'ki-button' && visible(e))
            .map((e) => {
              const inner = e.shadowRoot ? e.shadowRoot.querySelector('button') : null;
              return {
                text: norm(e.textContent),
                variant: e.getAttribute('variant'),
                size: e.getAttribute('size'),
                ...box(e),
                inner: inner ? { ...box(inner), ...style(inner) } : null,
              };
            })
        : [];
      const h1 = main ? all(main).find((e) => e.localName === 'h1' && visible(e)) : null;
      const prose = main ? all(main).find((e) => e.classList && e.classList.contains('vv-prose') && visible(e)) : null;
      const body = prose && prose.parentElement ? prose.parentElement.parentElement : null;
      const column = prose && prose.parentElement ? prose.parentElement : null;
      const note = main ? all(main).find((e) => e.classList && e.classList.contains('vv-meta') && visible(e)) : null;
      const paragraphs = prose ? [...prose.children].filter((c) => visible(c)).map((c) => norm(c.textContent)) : [];
      const first = prose ? [...prose.children].find((c) => visible(c)) : null;
      return {
        viewport: { width: innerWidth, height: innerHeight },
        dark: matchMedia('(prefers-color-scheme: dark)').matches,
        panel: some(panel, panel ? { style: style(panel) } : null),
        strip: some(strip),
        tabs: tabs.map((tab) => ({ text: norm(tab.textContent), ...box(tab), style: style(tab) })),
        head: some(head, head ? { style: style(head) } : null),
        title: some(title, title ? { text: norm(title.textContent), style: style(title) } : null),
        hint: some(hint, hint ? { text: norm(hint.textContent), style: style(hint) } : null),
        listWrap: list && list.parentElement ? some(list.parentElement, { style: style(list.parentElement) }) : null,
        list: some(list, list ? { label: list.getAttribute('aria-label') || list.getAttribute('label') } : null),
        rows,
        main: some(main, main ? { style: style(main) } : null),
        bar: some(bar, bar ? { style: style(bar) } : null),
        icon: some(icon, icon ? { color: getComputedStyle(icon).color } : null),
        name: some(strong, strong ? { text: norm(strong.textContent), style: style(strong) } : null),
        solo: some(solo, solo ? { text: norm(solo.textContent), style: style(solo) } : null),
        buttons,
        body: some(body, body ? { style: style(body) } : null),
        column: some(column),
        h1: some(h1, h1 ? { text: norm(h1.textContent), style: style(h1) } : null),
        prose: some(prose, prose ? { style: style(prose) } : null),
        firstParagraph: some(first, first ? { style: style(first) } : null),
        note: some(note, note ? { text: norm(note.textContent), style: style(note) } : null),
        paragraphs,
      };
    },
  };
  return D;
}

const SOURCE = `(${versionsDesignHelpers.toString()})()`;

/** The measures on a Playwright page (an artboard). */
export const measureOnArtboard = (pwPage) => pwPage.evaluate(`${SOURCE}.measure()`);

/** The measures in the app, through WebDriver. */
export const measureInApp = (browser) => browser.execute(`return ${SOURCE}.measure();`);

/** Whether an `rgb(r, g, b)` background is dark: a drawing's own appearance, read from its colors. */
function drawnIsDark(background) {
  const channels = /^rgba?\((\d+),\s*(\d+),\s*(\d+)/.exec(background || '');
  return channels ? (Number(channels[1]) + Number(channels[2]) + Number(channels[3])) / 3 < 128 : false;
}

/**
 * Every difference between the app's versions screen and the drawing's, as the scenarios state them: layout,
 * spacing, sizes, type, colors, icons and copy. Collects them all before failing, so one run names each.
 * The app shows Chat, Comentarios and Versiones (writing-18, comments-8 and versions-3).
 */
export function compareVersions(app, drawn, { what }) {
  const d = new Differences(what);
  const near = (name, a, b, tolerance = 1) => d.near(name, a, b, tolerance);
  const boxOf = (name, a, b, keys = ['left', 'top', 'width', 'height']) => {
    d.ok(`${name} is shown in the app`, a);
    d.ok(`${name} is shown in the drawing`, b);
    if (!a || !b) return false;
    for (const key of keys) near(`${name}: ${key}`, a[key], b[key]);
    return true;
  };
  // A colour nothing shows: two ways of writing "no colour" are the same to the eye.
  const seen = (color) => /rgba?\([^)]*,\s*0\s*\)$/.test(color || '') ? 'transparent' : color;
  const type = (name, a, b, keys) => {
    if (!a || !b) return;
    for (const key of keys) d.equal(`${name}: ${key}`, seen(a.style[key]), seen(b.style[key]));
  };

  d.equal('the window', `${app.viewport.width}×${app.viewport.height}`, `${drawn.viewport.width}×${drawn.viewport.height}`);
  d.equal('the appearance (prefers-color-scheme dark)', app.dark, drawnIsDark(drawn.main && drawn.main.style.background));

  // The panel.
  if (boxOf('the panel', app.panel, drawn.panel)) type('the panel', app.panel, drawn.panel, ['background']);
  // Corrected for the owner decision of 2026-12-12 (Preparar is a tab of the panel, after the drawn ones, @assumed).
  d.equal('the tabs the app shows', app.tabs.map((tab) => tab.text).filter((text) => text !== 'Preparar').join(' | '), drawn.tabs.map((tab) => tab.text).join(' | '));
  for (const drawnTab of drawn.tabs) {
    const name = `the tab "${drawnTab.text}"`;
    const appTab = app.tabs.find((tab) => tab.text === drawnTab.text);
    if (boxOf(name, appTab, drawnTab)) type(name, appTab, drawnTab, ['size', 'weight', 'color']);
  }
  // The versions take the panel: neither the app nor the drawing has a tab strip over them.
  d.equal('the tab strip over the versions (app, drawing)', [Boolean(app.strip), Boolean(drawn.strip)].join(), 'false,false');
  if (boxOf('the heading of the list', app.head, drawn.head)) type('the heading of the list', app.head, drawn.head, ['padding', 'gap']);
  if (boxOf('the title "Versiones de esta rama"', app.title, drawn.title, ['left', 'top', 'width', 'height'])) {
    d.equal('the title: copy', app.title.text, drawn.title.text);
    type('the title', app.title, drawn.title, ['size', 'weight', 'color']);
  }
  if (boxOf('the hint under the title', app.hint, drawn.hint, ['left', 'top', 'width'])) {
    d.equal('the hint: copy', app.hint.text, drawn.hint.text);
    type('the hint', app.hint, drawn.hint, ['size', 'color']);
  }
  if (boxOf('the box of the list', app.listWrap, drawn.listWrap)) type('the box of the list', app.listWrap, drawn.listWrap, ['padding']);
  if (boxOf('the list', app.list, drawn.list, ['left', 'top', 'width', 'height'])) {
    d.equal('the list: accessible name', app.list.label, drawn.list.label);
  }
  d.equal('the number of rows', app.rows.length, drawn.rows.length);
  for (const [at, row] of app.rows.entries()) {
    const other = drawn.rows[at];
    if (!other) continue;
    d.equal(`row ${at + 1}: primary text`, row.primary, other.primary);
    d.equal(`row ${at + 1}: secondary text`, row.secondary, other.secondary);
    d.equal(`row ${at + 1}: selected`, row.selected, other.selected);
    for (const key of ['left', 'top', 'width', 'height']) near(`row ${at + 1} ("${row.primary}"): ${key}`, row[key], other[key]);
    if (row.primaryStyle && other.primaryStyle) {
      for (const key of ['size', 'weight', 'color']) d.equal(`row ${at + 1}: primary ${key}`, row.primaryStyle[key], other.primaryStyle[key]);
    }
    if (row.secondaryStyle && other.secondaryStyle) {
      for (const key of ['size', 'color']) d.equal(`row ${at + 1}: secondary ${key}`, row.secondaryStyle[key], other.secondaryStyle[key]);
    }
  }

  // The read-only view of a version.
  if (boxOf('the editor region', app.main, drawn.main)) type('the editor region', app.main, drawn.main, ['background']);
  if (boxOf('the bar of the version', app.bar, drawn.bar)) {
    type('the bar of the version', app.bar, drawn.bar, ['background', 'padding', 'borderBottomWidth', 'borderBottomColor']);
  }
  if (boxOf('the history icon', app.icon, drawn.icon)) d.equal('the history icon: color', app.icon.color, drawn.icon.color);
  if (boxOf('the name of the version', app.name, drawn.name, ['left', 'top', 'height'])) {
    d.equal('the name of the version: copy', app.name.text, drawn.name.text);
    type('the name of the version', app.name, drawn.name, ['size', 'weight', 'color']);
  }
  if (boxOf('the "solo lectura" line', app.solo, drawn.solo, ['height'])) {
    d.equal('the "solo lectura" line: copy', app.solo.text, drawn.solo.text);
    type('the "solo lectura" line', app.solo, drawn.solo, ['size', 'color']);
  }
  d.equal('the number of buttons', app.buttons.length, drawn.buttons.length);
  for (const [at, button] of app.buttons.entries()) {
    const other = drawn.buttons[at];
    if (!other) continue;
    d.equal(`button ${at + 1}: copy`, button.text, other.text);
    d.equal(`button ${at + 1}: variant`, button.variant, other.variant);
    d.equal(`button ${at + 1}: size`, button.size, other.size);
    for (const key of ['left', 'top', 'width', 'height']) near(`button ${at + 1} ("${button.text}"): ${key}`, button[key], other[key]);
    if (button.inner && other.inner) {
      for (const key of ['background', 'color', 'radius', 'size', 'weight']) d.equal(`button ${at + 1}: ${key}`, seen(button.inner[key]), seen(other.inner[key]));
    } else {
      d.ok(`button ${at + 1} is a Kimen button`, button.inner, 'no <button> inside it');
    }
  }
  if (boxOf('the body of the version', app.body, drawn.body, ['left', 'top', 'width'])) type('the body of the version', app.body, drawn.body, ['padding']);
  if (boxOf('the column of the version', app.column, drawn.column, ['left', 'width'])) {
    // the column is 640 wide and centred; its height depends on the prose's font, which the drawing cannot load
  }
  if (boxOf('the title of the version', app.h1, drawn.h1)) {
    d.equal('the title of the version: copy', app.h1.text, drawn.h1.text);
    type('the title of the version', app.h1, drawn.h1, ['family', 'size', 'lineHeight', 'weight', 'color', 'margin']);
  }
  if (boxOf('the prose of the version', app.prose, drawn.prose, ['left', 'top', 'width'])) {
    type('the prose of the version', app.prose, drawn.prose, ['family', 'size', 'lineHeight', 'color']);
  }
  if (app.firstParagraph && drawn.firstParagraph) {
    d.equal('the first paragraph: ink', app.firstParagraph.style.color, drawn.firstParagraph.style.color);
    d.equal('the first paragraph: margin', app.firstParagraph.style.margin, drawn.firstParagraph.style.margin);
  }
  if (boxOf('the note under the prose', app.note, drawn.note, ['left', 'width'])) {
    d.equal('the note: copy', app.note.text, drawn.note.text);
    type('the note', app.note, drawn.note, ['size', 'color', 'margin']);
  }
  d.equal('the paragraphs of the version', app.paragraphs.join(' | '), drawn.paragraphs.join(' | '));
  d.assertNone();
}
