// The measures of the screens of bringing in a folder, read the same way from the app (through WebDriver) and from
// the artboards TraerObra, TraerObraPropuesta and EstadosMigracion with their dark twins (through Playwright), so that
// each value the app must have is compared with the value the drawing has, read from the drawing itself.
//
// A probe says where to find an element (by its text, by a selector or as a Kimen button) and which measures to
// compare. Where the page is laid out by the window (the plan and the proposal), the place and size of the box are
// compared; where the drawing is a card in a board of states, the box is compared from the card's own corner.
import { Differences } from './design-page.mjs';

/** Runs inside the page, as plain source: finds each probe and measures it. */
export function bringInMeasures() {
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
  const visible = (el) => {
    if (!el.isConnected || !el.getClientRects().length) return false;
    for (let a = el; a; a = up(a)) {
      const cs = getComputedStyle(a);
      if (cs.display === 'none' || cs.visibility === 'hidden' || Number(cs.opacity) === 0) return false;
    }
    return true;
  };
  const own = (el) => norm([...el.childNodes].filter((n) => n.nodeType === 3).map((n) => n.data).join(' '));
  const all = () => [...elements(document.documentElement)].filter((e) => !['SCRIPT', 'STYLE', 'svg'].includes(e.tagName) && visible(e));
  const first = (family) => (family || '').split(',')[0].trim().replace(/^["']|["']$/g, '');
  const round = (v) => Math.round(v * 100) / 100;
  const find = (q) => {
    let hits;
    if (q.css) hits = all().filter((e) => e.matches(q.css));
    else if (q.button) hits = all().filter((e) => e.localName === 'ki-button' && norm(e.textContent) === q.button);
    else hits = all().filter((e) => (q.starts ? own(e).startsWith(q.text) : own(e) === q.text));
    if (q.within) {
      const root = all().filter((e) => e.matches(q.within))[q.withinNth || 0];
      hits = root ? hits.filter((e) => root === e || root.contains(e) || (e.getRootNode() !== document && root.contains(e.getRootNode().host))) : [];
    }
    return hits[q.nth || 0] || null;
  };
  const measure = (el, frame) => {
    const inner = el.localName === 'ki-button' ? el.shadowRoot?.querySelector('button, a') : null;
    const target = inner || el;
    const r = el.getBoundingClientRect();
    const f = frame ? frame.getBoundingClientRect() : { left: 0, top: 0 };
    const cs = getComputedStyle(target);
    return {
      text: norm(el.textContent),
      left: round(r.left - f.left),
      top: round(r.top - f.top),
      width: round(r.width),
      height: round(r.height),
      family: first(cs.fontFamily),
      size: cs.fontSize,
      weight: cs.fontWeight,
      lineHeight: cs.lineHeight,
      color: cs.color,
      background: cs.backgroundColor,
      radius: cs.borderRadius,
      borderTop: `${cs.borderTopWidth} ${cs.borderTopColor}`,
      borderLeft: `${cs.borderLeftWidth} ${cs.borderLeftColor}`,
      variant: el.getAttribute('variant'),
      kimen: el.localName.startsWith('ki-'),
      disabled: target.disabled === true || target.getAttribute('aria-disabled') === 'true',
    };
  };
  return {
    // Every probe, by name: null when nothing on screen answers it.
    take(probes, frameQuery) {
      const frame = frameQuery ? find(frameQuery) : null;
      const out = {};
      for (const [name, q] of Object.entries(probes)) {
        const el = find(q);
        out[name] = el ? measure(el, frame) : null;
      }
      return out;
    },
    // The icons shown inside the elements a probe finds, by name.
    icons(query) {
      const el = find(query);
      return el ? [...elements(el)].filter((e) => e.localName === 'ki-icon' && visible(e)).map((e) => e.getAttribute('name')) : null;
    },
  };
}

const SOURCE = `(${bringInMeasures.toString()})()`;

export const inApp = (browser) => ({
  take: (probes, frame) => browser.execute(`const M = ${SOURCE}; return M.take(arguments[0], arguments[1]);`, probes, frame ?? null),
  icons: (query) => browser.execute(`const M = ${SOURCE}; return M.icons(arguments[0]);`, query),
});

export const onArtboard = (pw) => ({
  take: (probes, frame) => pw.evaluate(`${SOURCE}.take(${JSON.stringify(probes)}, ${JSON.stringify(frame ?? null)})`),
  icons: (query) => pw.evaluate(`${SOURCE}.icons(${JSON.stringify(query)})`),
});

/**
 * Compares what the app measures with what the drawing measures. `skip` names the values that depend on the
 * content of the example (the width of a line of text, the place of what follows a list that is longer).
 */
export function compare(what, drawn, measured, { skip = {} } = {}) {
  const d = new Differences(what);
  for (const [name, a] of Object.entries(drawn)) {
    const b = measured[name];
    if (!a) {
      d.ok(`the drawing has "${name}"`, false);
      continue;
    }
    if (!b) {
      d.ok(`the app shows "${name}"`, false);
      continue;
    }
    const ignored = new Set(skip[name] ?? []);
    for (const key of ['left', 'top', 'width', 'height']) if (!ignored.has(key)) d.near(`${name} ${key}`, b[key], a[key], 1);
    // The drawing's Kimen elements take the face of Kimen's own theme in its dark twin, which the app's window sets.
    const keys = a.kimen ? [] : ['family'];
    for (const key of [...keys, 'size', 'weight', 'lineHeight', 'color', 'background', 'radius', 'borderTop', 'borderLeft', 'variant', 'disabled']) {
      if (!ignored.has(key)) d.equal(`${name} ${key}`, b[key], a[key]);
    }
  }
  d.assertNone();
}
