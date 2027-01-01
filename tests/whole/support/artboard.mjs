// Renders an artboard of the design canvas (design/canvas/*.dc.html) in Playwright's WebKit, at the
// size the design checks compare with, so that what the drawing says is read from the drawing itself.
//
// The canvas's own runtime and its private Kimen bundle are not in the repository (design/README.md).
// This renderer stands in for them, as the brief decides:
//   - each <dc-import name="X" prop="…"> is replaced by the content of X.dc.html, with X's
//     `{{…}}` placeholders filled from its DCLogic class's renderVals() given those props, recursively;
//   - <helmet> keeps its <style> rules (body margins, link colors) and drops its links, which point at
//     Google Fonts; the canvas's support.js and private bundle are not loaded;
//   - design/canvas/vivarium.css is loaded after @kimen/tokens 0.10.0, and @kimen/elements 0.10.0's
//     lazy loader defines every ki-* tag, both from the judges' tools in gdd/checks/node_modules.
// Nothing leaves the machine: every request outside the renderer's own origin is aborted and listed
// in `blocked`.
import { readFile } from 'node:fs/promises';
import path from 'node:path';
import { webkit } from '../../../gdd/checks/lib/drivers.mjs';
import { CANVAS, ROOT } from './paths.mjs';

const ORIGIN = 'http://artboard.invalid';
const KIMEN = path.join(ROOT, 'gdd', 'checks', 'node_modules', '@kimen');
const TYPES = { '.html': 'text/html', '.css': 'text/css', '.js': 'text/javascript', '.mjs': 'text/javascript', '.json': 'application/json', '.svg': 'image/svg+xml', '.woff2': 'font/woff2' };

// The page that builds the artboard. It runs in WebKit, so it uses the browser's own HTML parser.
const RENDER_PAGE = `<!doctype html>
<html lang="es"><head><meta charset="utf-8">
<link rel="stylesheet" href="/kimen/tokens/dist/css/tokens.css">
<link rel="stylesheet" href="/kimen/tokens/dist/css/base.css">
<link rel="stylesheet" href="/canvas/vivarium.css">
<style>/* A dark twin's theme makes Kimen derive its tokens again, which brings back its own face: the drawings' is Vivarium's. */
.vv-dark[data-ki-theme] { --ki-font-family-body: var(--vv-font-ui); --ki-font-family-display: var(--vv-font-prose); }</style>
</head><body>
<script type="module">
import { defineCustomElements } from '/kimen/elements/loader/index.js';

class DCLogic { constructor(props) { this.props = props; } }
const evaluate = (expr, vals) => new Function('vals', 'with (vals) { return (' + expr + '); }')(vals);
const camel = (name) => name.replace(/-([a-z])/g, (_, c) => c.toUpperCase());
const sheets = new Set();

async function artboard(name) {
  const response = await fetch('/canvas/' + name + '.dc.html');
  if (!response.ok) throw new Error('no artboard ' + name + ' in design/canvas');
  const doc = new DOMParser().parseFromString(await response.text(), 'text/html');
  const xdc = doc.querySelector('x-dc');
  if (!xdc) throw new Error(name + ' has no <x-dc>');
  const script = doc.querySelector('script[data-dc-script]');
  return { xdc, script };
}

// Fills {{expr}} in text and attributes. An attribute that is only a placeholder takes the value
// itself: undefined, null or false removes it, as the canvas does with disabled="{{dis}}".
function fill(root, vals) {
  // <sc-for list="{{items}}" as="m"> repeats its children once per item, with m bound to it, as
  // the design tool does; the element itself does not stay in the page.
  for (const loop of [...root.querySelectorAll('sc-for')]) {
    if (!root.contains(loop) || loop.parentElement?.closest('sc-for')) continue;
    const listExpr = /^{{([^}]*)}}$/.exec(loop.getAttribute('list') || '');
    const items = listExpr ? evaluate(listExpr[1], vals) || [] : [];
    const as = loop.getAttribute('as') || 'item';
    const out = document.createDocumentFragment();
    for (const item of items) {
      const copy = document.createElement('div');
      for (const child of loop.childNodes) copy.appendChild(child.cloneNode(true));
      fill(copy, Object.assign(Object.create(null), vals, { [as]: item }));
      while (copy.firstChild) out.appendChild(copy.firstChild);
    }
    loop.replaceWith(out);
  }
  const walker = document.createTreeWalker(root, NodeFilter.SHOW_ELEMENT | NodeFilter.SHOW_TEXT);
  const nodes = [];
  for (let n = walker.currentNode; n; n = walker.nextNode()) nodes.push(n);
  for (const node of nodes) {
    if (node.nodeType === 3) {
      if (node.data.includes('{{')) node.data = node.data.replace(/{{([^}]*)}}/g, (_, e) => String(evaluate(e, vals) ?? ''));
      continue;
    }
    for (const attr of [...node.attributes]) {
      const whole = /^{{([^}]*)}}$/.exec(attr.value);
      // A board's handlers do nothing in this renderer, and some boards name one their script leaves out.
      if (whole && attr.name.startsWith('on')) node.removeAttribute(attr.name);
      else if (whole) {
        const value = evaluate(whole[1], vals);
        if (value === undefined || value === null || value === false) node.removeAttribute(attr.name);
        else node.setAttribute(attr.name, String(value));
      } else if (attr.value.includes('{{')) {
        node.setAttribute(attr.name, attr.value.replace(/{{([^}]*)}}/g, (_, e) => String(evaluate(e, vals) ?? '')));
      }
    }
  }
}

// Expand state-card lists and conditions before filling text that uses their local bindings (review-8).
function expandControls(root, vals) {
  const controls = 'sc-for, sc-if';
  for (const control of [...root.querySelectorAll(controls)]) {
    if (control.parentElement.closest(controls)) continue;
    const loop = control.localName === 'sc-for';
    const binding = control.getAttribute(loop ? 'list' : 'value');
    const value = evaluate(binding.slice(2, -2), vals);
    const contexts = loop ? value.map((item) => ({ ...vals, [control.getAttribute('as')]: item })) : value ? [vals] : [];
    const nodes = contexts.flatMap((context) => {
      const clone = control.cloneNode(true);
      const holder = document.createElement('div');
      holder.append(...clone.childNodes);
      expandControls(holder, context);
      fill(holder, context);
      return [...holder.childNodes];
    });
    control.replaceWith(...nodes);
  }
}

const params = new URL(location.href).searchParams;
/** What the test asks of the board: its own properties and the state a press would leave it in; a dark twin hands them on. */
const asked = { name: params.get('name').replace(/^Oscuro/, ''), props: JSON.parse(params.get('props')), state: JSON.parse(params.get('state')) };

async function instantiate(name, props) {
  const { xdc, script } = await artboard(name);
  let vals = {};
  if (script) {
    const Component = new Function('DCLogic', script.textContent + '\\n;return Component;')(DCLogic);
    const own = name === asked.name;
    const component = new Component(own ? { ...props, ...asked.props } : props);
    if (own) component.state = { ...component.state, ...asked.state };
    vals = component.renderVals() ?? {};
  }
  const holder = document.createElement('div');
  for (const child of [...xdc.childNodes]) {
    if (child.nodeType === 1 && child.localName === 'helmet') {
      for (const style of child.querySelectorAll('style')) {
        if (!sheets.has(style.textContent)) {
          sheets.add(style.textContent);
          document.head.append(document.importNode(style, true));
        }
      }
      continue;
    }
    holder.append(document.importNode(child, true));
  }
  expandControls(holder, vals);
  fill(holder, vals);
  for (const imp of [...holder.querySelectorAll('dc-import')]) {
    const childProps = {};
    for (const attr of imp.attributes) {
      if (attr.name === 'name' || attr.name === 'hint-size') continue;
      const whole = /^{{([^}]*)}}$/.exec(attr.value);
      childProps[camel(attr.name)] = whole ? evaluate(whole[1], {}) : attr.value;
    }
    const content = await instantiate(imp.getAttribute('name'), childProps);
    imp.replaceWith(...content.childNodes);
  }
  return holder;
}

window.__artboard = (async () => {
  const content = await instantiate(params.get('name'), {});
  document.body.append(...content.childNodes);
  const glyphs = [...new Set([...document.querySelectorAll('ki-icon[name]')].map((e) => e.getAttribute('name')))];
  const missingGlyphs = [];
  await Promise.all(glyphs.map((g) => import('/kimen/elements/icons/' + g + '.js').catch(() => missingGlyphs.push(g))));
  await defineCustomElements();
  const tags = [...new Set([...document.querySelectorAll('*')].map((e) => e.localName).filter((t) => t.startsWith('ki-')))];
  await Promise.all(tags.map((t) => customElements.whenDefined(t)));
  await Promise.all([...document.querySelectorAll('*')].filter((e) => e.localName.startsWith('ki-') && e.componentOnReady).map((e) => e.componentOnReady()));
  await document.fonts.ready;
  await new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r)));
  const undefinedTags = tags.filter((t) => !customElements.get(t));
  return { tags, undefinedTags, missingGlyphs };
})();
</script>
</body></html>`;

async function serve(route, blocked) {
  const url = new URL(route.request().url());
  if (url.origin !== ORIGIN) {
    blocked.push(url.href);
    return route.abort('blockedbyclient');
  }
  if (url.pathname === '/render.html') {
    return route.fulfill({ status: 200, contentType: 'text/html', body: RENDER_PAGE });
  }
  let file = null;
  if (url.pathname.startsWith('/canvas/')) file = path.join(CANVAS, decodeURIComponent(url.pathname.slice('/canvas/'.length)));
  if (url.pathname.startsWith('/kimen/')) file = path.join(KIMEN, decodeURIComponent(url.pathname.slice('/kimen/'.length)));
  const inside = file && [CANVAS, KIMEN].some((base) => file.startsWith(base + path.sep));
  if (!inside) return route.fulfill({ status: 404, body: '' });
  try {
    const body = await readFile(file);
    return route.fulfill({ status: 200, contentType: TYPES[path.extname(file)] ?? 'application/octet-stream', body });
  } catch {
    return route.fulfill({ status: 404, body: '' });
  }
}

/**
 * Opens WebKit once; `render(name)` gives a Playwright page showing that artboard at 1440×900 (or the
 * size asked for), as it opens or with the `props` and the `state` given. Call `close()` when done.
 */
export async function artboardRenderer() {
  const browser = await webkit.launch();
  const pages = [];
  return {
    async render(name, { width = 1440, height = 900, props = {}, state = {} } = {}) {
      const context = await browser.newContext({ viewport: { width, height }, deviceScaleFactor: 1, reducedMotion: 'reduce' });
      const blocked = [];
      await context.route('**/*', (route) => serve(route, blocked));
      const page = await context.newPage();
      const errors = [];
      page.on('pageerror', (e) => errors.push(String(e)));
      await page.goto(`${ORIGIN}/render.html?${new URLSearchParams({ name, props: JSON.stringify(props), state: JSON.stringify(state) })}`);
      const result = await page.evaluate('window.__artboard');
      if (result.undefinedTags.length) {
        throw new Error(`@kimen/elements 0.10.0 does not define ${result.undefinedTags.join(', ')} used by ${name}`);
      }
      if (errors.length) throw new Error(`rendering ${name} failed: ${errors.join('; ')}`);
      pages.push(context);
      return { page, blocked, tags: result.tags, missingGlyphs: result.missingGlyphs };
    },
    async close() {
      for (const c of pages) await c.close().catch(() => {});
      await browser.close();
    },
  };
}
