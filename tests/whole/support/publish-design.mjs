// The measures of the publish dialog, taken the same way on the app (through WebDriver) and on an
// artboard rendered in WebKit (through Playwright), so that each value the app must have is compared
// with the value the drawing has, read from the drawing itself.
//
// `publishDesignHelpers` runs inside the page, as plain source like ui.mjs's helpers.
import { Differences, rgb } from './design-page.mjs';
import { finishAnimations } from './ui.mjs';

export function publishDesignHelpers() {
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
    for (let a = el; a; a = up(a)) {
      const cs = getComputedStyle(a);
      if (cs.display === 'none' || Number(cs.opacity) === 0) return false;
    }
    return true;
  }
  const box = (el) => {
    const r = el.getBoundingClientRect();
    return { left: r.left, top: r.top, right: r.right, bottom: r.bottom, width: r.width, height: r.height };
  };
  const firstFamily = (family) => (family || '').split(',')[0].trim().replace(/^["']|["']$/g, '');
  const fontOf = (el) => {
    const cs = getComputedStyle(el);
    return { family: firstFamily(cs.fontFamily), size: cs.fontSize, weight: cs.fontWeight, lineHeight: cs.lineHeight, color: cs.color };
  };
  const textOf = (el) => norm(all(el).flatMap((node) => [...node.childNodes].filter((n) => n.nodeType === 3).map((n) => n.data)).join(' '));
  const innermost = (hits) => hits.filter((e) => !hits.some((o) => o !== e && e.contains(o)));
  const byText = (root, wanted) => innermost(all(root).filter((e) => !SKIP.has(e.tagName) && shown(e) && wanted.test(textOf(e))))[0] || null;
  const iconName = (e) => e.getAttribute('name') || e.name || null;
  const iconsOf = (el) => (el ? all(el).filter((e) => e.localName === 'ki-icon' && shown(e)).map(iconName) : []);
  // A piece of text is measured by the text itself (its line box), not by whatever wraps it.
  const textBox = (el, wanted) => {
    const node = [...el.childNodes].find((n) => n.nodeType === 3 && wanted.test(norm(n.data)));
    if (!node) return box(el);
    const range = document.createRange();
    range.selectNodeContents(node);
    return box(range);
  };

  const P = {
    // Everything the design comparison reads of the publish dialog and the veil under it.
    dialog() {
      // The app's dialog is a ki-dialog: the native dialog in its shadow root is the surface, the heading and
      // the footer are its parts, and the content is slotted. The drawing's is a plain role="dialog" element.
      const host = all().find((e) => e.localName === 'ki-dialog' && e.hasAttribute('open') && shown(e)) || null;
      const dialog = host ? host.shadowRoot.querySelector('dialog') : all().find((e) => e.getAttribute('role') === 'dialog' && shown(e)) || null;
      const scope = host || dialog;
      const result = {
        viewport: { width: innerWidth, height: innerHeight },
        dark: matchMedia('(prefers-color-scheme: dark)').matches,
        veil: null,
        dialog: null,
        pieces: {},
        icons: {},
        words: [],
        kimen: Boolean(host),
      };
      if (!dialog) return result;
      const cs = getComputedStyle(dialog);
      if (host) {
        result.veil = { box: { width: innerWidth, height: innerHeight }, background: getComputedStyle(dialog, '::backdrop').backgroundColor };
      } else {
        const veil = dialog.parentElement;
        result.veil = veil ? { box: box(veil), background: getComputedStyle(veil).backgroundColor } : null;
      }
      result.dialog = {
        box: box(dialog),
        background: cs.backgroundColor,
        radius: cs.borderTopLeftRadius,
        shadow: cs.boxShadow,
      };
      const piece = (name, wanted, { withFont = true } = {}) => {
        const el = byText(scope, wanted);
        result.pieces[name] = el ? { box: textBox(el, wanted), whole: box(el), ...(withFont ? { font: fontOf(el) } : {}) } : null;
        result.icons[name] = iconsOf(el);
        return el;
      };
      const title = all(scope).find((e) => e.localName === 'h2' && shown(e)) || null;
      // The title's content box: the ki-dialog heading carries the dialog's padding itself.
      const content = (el) => {
        const r = el.getBoundingClientRect();
        const c = getComputedStyle(el);
        const [t, rt, b, l] = ['Top', 'Right', 'Bottom', 'Left'].map((side) => parseFloat(c['padding' + side]));
        return { left: r.left + l, top: r.top + t, right: r.right - rt, bottom: r.bottom - b, width: r.width - l - rt, height: r.height - t - b };
      };
      result.pieces.title = title ? { box: content(title), whole: box(title), font: fontOf(title) } : null;
      const body = all(scope).find((e) => e.localName === 'p' && shown(e)) || null;
      result.pieces.body = body ? { box: box(body), whole: box(body), font: fontOf(body) } : null;
      piece('copy', /^Copiar el texto para publicar$/, { withFont: false });
      piece('meta', /minutos? de lectura$/);
      piece('marking', /^Al marcarla$/);
      piece('cycleClose', /^Se abre el cierre de ciclo/);
      piece('comments', /comentarios? abiertos?/);
      const cancel = piece('cancel', /^Cancelar$/, { withFont: false });
      piece('confirm', /^Marcar como publicada$/, { withFont: false });
      const row = host ? host.shadowRoot.querySelector('[part=footer]') : cancel && cancel.parentElement;
      result.pieces.actions = row ? { box: box(row) } : null;
      result.words = all(scope)
        .filter((e) => !SKIP.has(e.tagName) && shown(e))
        .flatMap((e) => [...e.childNodes].filter((n) => n.nodeType === 3 && n.data.trim()).map((n) => norm(n.data)));
      result.icons.all = iconsOf(scope);
      return result;
    },
  };
  return P;
}

const SOURCE = `(${publishDesignHelpers.toString()})()`;

/** Runs one of the helpers in the app's page. */
export function publishDesign(browser, name, ...args) {
  return browser.execute(`(${finishAnimations.toString()})(); const P = ${SOURCE}; return P[${JSON.stringify(name)}].apply(null, arguments);`, ...args);
}

/** Runs one of the helpers on a rendered artboard (a Playwright page). */
export function publishDesignOnDrawing(pwPage, name, ...args) {
  return pwPage.evaluate(`${SOURCE}[${JSON.stringify(name)}](...${JSON.stringify(args)})`);
}

const SAME = 1; // points
const px = (value) => parseFloat(value);
const lineHeightPx = (f) => (/px$/.test(f.lineHeight) ? px(f.lineHeight) : parseFloat(f.lineHeight) * px(f.size));
const sameColor = (a, b) => {
  const x = rgb(a);
  const y = rgb(b);
  return Boolean(x && y && x.every((v, i) => Math.abs(v - y[i]) <= (i === 3 ? 0.01 : 0)));
};

/** The copy the drawing shows of what this change does not show yet. */
const NOT_YET = ['hechos que salen de esta parte'];

/**
 * Every difference between the publish dialog the app shows (`app`) and the one the artboard draws
 * (`drawn`), for the appearance `dark` asked of the app.
 */
export function dialogDifferences(app, drawn, dark, what, { facts = false } = {}) {
  const d = new Differences(what);
  d.equal('the window', `${app.viewport.width}×${app.viewport.height}`, '1440×900');
  d.equal('the appearance (prefers-color-scheme dark)', app.dark, dark);
  d.ok('the publish dialog is on screen', app.dialog, 'not on screen');
  d.ok('the drawing has the publish dialog', drawn.dialog, 'not in the drawing');
  if (!app.dialog || !drawn.dialog) return d;

  // The veil over the window.
  d.ok('the veil is on screen', app.veil, 'not on screen');
  if (app.veil && drawn.veil) {
    d.near('the veil width (drawn ' + drawn.veil.box.width.toFixed(2) + ')', app.veil.box.width, drawn.veil.box.width, SAME);
    d.near('the veil height (drawn ' + drawn.veil.box.height.toFixed(2) + ')', app.veil.box.height, drawn.veil.box.height, SAME);
    d.ok(`the veil's color (drawn ${drawn.veil.background})`, sameColor(app.veil.background, drawn.veil.background), app.veil.background);
  }

  // The dialog: its size, its surface, its shape and its spacing.
  d.near(`the dialog width (drawn ${drawn.dialog.box.width.toFixed(2)})`, app.dialog.box.width, drawn.dialog.box.width, SAME);
  d.near(`the dialog height (drawn ${drawn.dialog.box.height.toFixed(2)})`, app.dialog.box.height, drawn.dialog.box.height, SAME);
  d.ok(`the dialog's background (drawn ${drawn.dialog.background})`, sameColor(app.dialog.background, drawn.dialog.background), app.dialog.background);
  d.equal('the dialog\'s corner radius', app.dialog.radius, drawn.dialog.radius);
  d.equal("the dialog's shadow", app.dialog.shadow, drawn.dialog.shadow);
  d.ok('the dialog is a ki-dialog', app.kimen, 'a hand-built dialog');

  // Where each piece sits in the dialog, its size and its type.
  const fromTop = ['title', 'body', 'copy', 'meta', 'marking', 'cycleClose'];
  for (const name of ['title', 'body', 'copy', 'meta', 'marking', 'cycleClose', 'comments', 'cancel', 'confirm']) {
    const a = app.pieces[name];
    const b = drawn.pieces[name];
    d.ok(`the dialog shows its ${name}`, a, 'not on screen');
    d.ok(`the drawing has the dialog's ${name}`, b, 'not in the drawing');
    if (!a || !b) continue;
    d.near(`the ${name}'s distance from the dialog's left edge (drawn ${(b.box.left - drawn.dialog.box.left).toFixed(2)})`, a.box.left - app.dialog.box.left, b.box.left - drawn.dialog.box.left, SAME);
    if (fromTop.includes(name)) {
      d.near(`the ${name}'s distance from the dialog's top (drawn ${(b.box.top - drawn.dialog.box.top).toFixed(2)})`, a.box.top - app.dialog.box.top, b.box.top - drawn.dialog.box.top, SAME);
    }
    d.near(`the ${name}'s height (drawn ${b.box.height.toFixed(2)})`, a.box.height, b.box.height, SAME);
    if (name !== 'copy' && name !== 'cancel' && name !== 'confirm') {
      d.near(`the ${name}'s width (drawn ${b.box.width.toFixed(2)})`, a.box.width, b.box.width, SAME);
    }
    if (a.font && b.font) {
      d.equal(`the ${name}'s font`, a.font.family, b.font.family);
      d.near(`the ${name}'s size (drawn ${b.font.size})`, px(a.font.size), px(b.font.size), 0);
      d.equal(`the ${name}'s weight`, a.font.weight, b.font.weight);
      if (Number.isFinite(lineHeightPx(b.font)) && Number.isFinite(lineHeightPx(a.font))) {
        d.near(`the ${name}'s line height (drawn ${b.font.lineHeight})`, lineHeightPx(a.font), lineHeightPx(b.font), 0.05);
      }
      d.ok(`the ${name}'s color (drawn ${b.font.color})`, sameColor(a.font.color, b.font.color), a.font.color);
    }
  }

  // The line about open comments sits right under "Al marcarla", where the drawing puts its own.
  if (app.pieces.marking && app.pieces.comments && drawn.pieces.marking && drawn.pieces.comments) {
    const gap = (m) => m.pieces.comments.whole.top - m.pieces.marking.whole.bottom;
    d.near(`the space between "Al marcarla" and the line about comments (drawn ${gap(drawn).toFixed(2)})`, gap(app), gap(drawn), SAME);
  }
  // The action row and the spacing of its buttons.
  d.ok('the dialog shows its action row', app.pieces.actions, 'not on screen');
  d.ok('the drawing has the action row', drawn.pieces.actions, 'not in the drawing');
  if (app.pieces.actions && drawn.pieces.actions) {
    const top = (m) => m.pieces.actions.box.top - m.dialog.box.top;
    d.near(`the action row's distance from the dialog's top (drawn ${top(drawn).toFixed(2)})`, top(app), top(drawn), SAME);
  }
  if (app.pieces.cancel && app.pieces.confirm && drawn.pieces.cancel && drawn.pieces.confirm) {
    const right = (m) => m.dialog.box.right - m.pieces.confirm.whole.right;
    d.near(`the buttons' distance from the dialog's right edge (drawn ${right(drawn).toFixed(2)})`, right(app), right(drawn), SAME);
    const between = (m) => m.pieces.confirm.whole.left - m.pieces.cancel.whole.right;
    d.near(`the space between the two buttons (drawn ${between(drawn).toFixed(2)})`, between(app), between(drawn), SAME);
    d.near(`the buttons' height (drawn ${drawn.pieces.confirm.whole.height.toFixed(2)})`, app.pieces.confirm.whole.height, drawn.pieces.confirm.whole.height, SAME);
  }

  // The icons of the pieces this change shows.
  for (const name of ['copy', 'cycleClose', 'comments']) {
    d.equal(`the icon of the ${name}`, (app.icons[name] ?? []).join(', '), (drawn.icons[name] ?? []).join(', '));
  }

  // The copy: what the drawing says, with this part's own reading time and count of open comments,
  // and the cycle close line introduced by close-24.
  const shown = app.words.join(' ');
  // Corrected for publish-facts-1 (owner decision of 2026-12-11): a part some roots point to does show the facts line.
  for (const phrase of facts ? [] : NOT_YET) d.ok(`the dialog does not show "${phrase}", which later changes bring`, !shown.includes(phrase));
  d.ok('the dialog shows its title', app.words.includes('¿Marcar la parte (II) como publicada?'));
  d.ok('the dialog shows what marking does not do', app.words.includes('Vivarium no publica por ti. Hazlo en Wattpad y vuelve aquí para marcarla.'));
  d.ok('the dialog shows the part\'s own reading time', app.words.includes('Unos 2 minutos de lectura'));
  d.ok('the dialog shows the count of open comments', app.words.includes('Quedan 2 comentarios abiertos. No bloquean nada.'));
  d.ok('the dialog shows the box under "Al marcarla"', app.words.includes('Al marcarla'));
  d.ok('the dialog shows its two buttons', app.words.includes('Cancelar') && app.words.includes('Marcar como publicada'));
  d.ok('the dialog does not show the drawing\'s own reading time', !app.words.includes('Unos 7 minutos de lectura'));
  return d;
}
