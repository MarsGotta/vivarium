// What the author sees and does, read and done inside the app's page. The helpers below are sent with
// every WebDriver call as plain source (nothing is evaluated by the page itself, so a strict Content
// Security Policy does not block them). They see through open shadow roots, because Kimen elements
// render there, and they only count what is on screen: displayed, not transparent and not clipped.
import { setTimeout as sleep } from 'node:timers/promises';

export function pageHelpers() {
  const SKIP = new Set(['SCRIPT', 'STYLE', 'TEMPLATE', 'NOSCRIPT', 'svg']);
  const norm = (s) => String(s ?? '').replace(/\s+/g, ' ').trim();
  const up = (node) => {
    if (node.assignedSlot) return node.assignedSlot;
    if (node.parentElement) return node.parentElement;
    const root = node.getRootNode && node.getRootNode();
    return root && root.host ? root.host : null;
  };
  function* elements(root = document) {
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
  const all = (root) => [...elements(root || document)];
  const contains = (outer, inner) => {
    for (let n = inner; n; n = up(n)) if (n === outer) return true;
    return false;
  };
  function shown(el) {
    if (!el || !el.isConnected || !el.getClientRects().length) return false;
    const own = getComputedStyle(el);
    if (own.visibility !== 'visible') return false;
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
      // An open popover or modal dialog sits in the top layer, so no ancestor of it clips it.
      if (a.matches && a.matches(':popover-open, :modal')) break;
    }
    box = { l: Math.max(box.l, 0), t: Math.max(box.t, 0), r: Math.min(box.r, innerWidth), b: Math.min(box.b, innerHeight) };
    return box.r - box.l > 0 && box.b - box.t > 0;
  }
  const textNodesOf = (root, stopAt) => {
    const out = [];
    const visit = (el) => {
      if (SKIP.has(el.tagName)) return;
      if (stopAt && el !== root && stopAt(el)) return;
      if (el.shadowRoot) {
        // A component's own words come first, then what its shadow root adds, then its slotted children.
        for (const n of el.childNodes) if (n.nodeType === 3 && n.data.trim()) out.push(n);
        for (const c of el.shadowRoot.children) visit(c);
        for (const c of el.children) visit(c);
        return;
      }
      // Document order: a phrase that crosses a mark («Nora llegó») reads as the author wrote it.
      for (const n of el.childNodes) {
        if (n.nodeType === 3) {
          if (n.data.trim()) out.push(n);
        } else if (n.nodeType === 1) visit(n);
      }
    };
    visit(root);
    return out;
  };
  const shownTextOf = (root, stopAt) =>
    norm(textNodesOf(root, stopAt).filter((n) => shown(n.parentElement)).map((n) => n.data).join(' '));
  const labelsOf = (el) =>
    ['aria-label', 'label', 'title', 'alt', 'placeholder', 'heading'].map((a) => el.getAttribute(a)).filter((v) => v && v.trim());
  // A menu item's own words, apart from the shortcut hint its shadow root adds.
  const ownLabel = (el) => (el.localName.endsWith('menu-item') ? norm(el.textContent) : null);
  const describe = (el) => (el ? `<${el.localName}${el.id ? '#' + el.id : ''}> "${norm(el.textContent).slice(0, 60)}"` : 'nothing');
  // A ki-dialog is the question as a whole (its footer buttons are slotted outside the native dialog in its shadow root).
  const inKiDialog = (e) => e.getRootNode().host?.localName === 'ki-dialog';
  const isQuestion = (e) =>
    (['dialog', 'alertdialog'].includes(e.getAttribute('role')) && !inKiDialog(e)) ||
    (e.localName === 'dialog' && e.open && !inKiDialog(e)) ||
    (e.localName === 'ki-dialog' && e.hasAttribute('open'));
  const region = (name, any = false) => {
    const finders = {
      library: (e) => e.localName === 'vv-library',
      titleBar: (e) => e.localName === 'header',
      navigator: (e) => e.localName === 'nav' && e.getAttribute('aria-label') === 'Navegador del árbol',
      editor: (e) => e.localName === 'main',
      panel: (e) => e.localName === 'aside' && e.getAttribute('aria-label') === 'Panel',
      // The right-hand panel whatever it shows, as the design draws it: the first <aside> on screen.
      sidePanel: (e) => e.localName === 'aside',
      statusBar: (e) => e.localName === 'footer',
      // A question put to the author: an element with the dialog roles, or an open <dialog>.
      dialog: isQuestion,
      // The question laid over the others: the last one in the document.
      topDialog: isQuestion,
    };
    // A ki-dialog host has no box of its own: it is on screen when the native dialog in its shadow root is.
    const visible = (e) => shown(e.localName === 'ki-dialog' ? e.shadowRoot?.querySelector('dialog') : e);
    const hits = all().filter((e) => finders[name](e) && (any || visible(e)));
    return (name === 'topDialog' ? hits[hits.length - 1] : hits[0]) || null;
  };
  const scopeOf = (name) => (name ? region(name) : document.documentElement);

  // The prose editor: the outermost shown contenteditable inside the editor region.
  const editorRoot = () => {
    const main = region('editor');
    if (!main) return null;
    return all(main).find((e) => (e.getAttribute('contenteditable') === 'true' || (e.classList.contains('ProseMirror') && e.getAttribute('contenteditable') === 'false')) && shown(e) && !(up(e) && up(e).isContentEditable)) || null;
  };
  const blocksOf = (ed) => [...ed.children].filter((c) => shown(c) || c.getClientRects().length);
  const isTreeitem = (el) => el.getAttribute('role') === 'treeitem' || el.localName.endsWith('tree-item');

  const rowElements = () => {
    const nav = region('navigator') || document.documentElement;
    const items = all(nav).filter((e) => isTreeitem(e) && shown(e));
    const hosts = items.filter((e) => e.localName.endsWith('tree-item'));
    return items.filter((e) => e.localName.endsWith('tree-item') || !hosts.some((h) => h !== e && h.shadowRoot && h.shadowRoot.contains(e)));
  };
  const rowTexts = (row) => textNodesOf(row, isTreeitem).filter((n) => shown(n.parentElement));

  // The last level of the title bar's trail is the place the author is in: it is not a link, so a click never aims at it.
  const isCurrentPlace = (e) => e.localName === 'span' && e.getAttribute('aria-current') === 'page';

  const H = {
    shownText(scope) {
      const root = scopeOf(scope);
      return root ? shownTextOf(root) : null;
    },
    // Every piece of text and every accessible label on screen, one entry each.
    shownWords(scope) {
      const root = scopeOf(scope);
      if (!root) return null;
      const out = [];
      for (const el of all(root)) {
        if (SKIP.has(el.tagName) || !shown(el)) continue;
        for (const n of el.childNodes) if (n.nodeType === 3 && n.data.trim()) out.push(norm(n.data));
        out.push(...labelsOf(el).map(norm));
      }
      return out;
    },
    // The first moment the author may choose: once a question is on screen, says whether it already shows
    // `text` anywhere on the page; if not, presses the button called `label` in it, as an author who is quick would.
    chooseIfNotShown(text, label) {
      if (!region('dialog')) return { asked: false };
      const words = H.shownWords(null) || [];
      if (words.some((w) => w.includes(text))) return { asked: true, shown: true, clicked: false };
      try {
        H.click(label, 'dialog');
        return { asked: true, shown: false, clicked: true };
      } catch {
        return { asked: true, shown: false, clicked: false };
      }
    },
    // The markup of block `index` of the editor (negative from the end): what the author's bold and italic look like.
    blockHtml(index) {
      const ed = editorRoot();
      if (!ed) throw new Error('no editor on screen');
      const blocks = blocksOf(ed);
      const block = blocks[index < 0 ? blocks.length + index : index];
      if (!block) throw new Error(`the editor has no block ${index}`);
      return block.innerHTML;
    },
    // Presses a keyboard shortcut in the editor as the author does: Command with `key` (b is bold, i is italic).
    shortcut(key) {
      const ed = editorRoot();
      if (!ed) throw new Error('no editor on screen');
      ed.focus();
      const event = (type) => new KeyboardEvent(type, { key, code: 'Key' + key.toUpperCase(), metaKey: true, bubbles: true, cancelable: true });
      ed.dispatchEvent(event('keydown'));
      ed.dispatchEvent(event('keyup'));
      return true;
    },
    regionExists(name) {
      return Boolean(region(name));
    },
    // Shown elements whose whole text, or accessible label, is exactly `text`: the innermost ones.
    find(text, scope, { labels = true } = {}) {
      const root = scopeOf(scope);
      if (!root) return [];
      const hits = all(root).filter(
        (e) => !SKIP.has(e.tagName) && shown(e) && (shownTextOf(e) === text || ownLabel(e) === text || (labels && labelsOf(e).map(norm).includes(text))),
      );
      return hits.filter((e) => !hits.some((o) => o !== e && contains(e, o))).map(describe);
    },
    // Whether the control called `text` is unavailable: a Kimen button's own disabled state, or a native one's.
    isDisabled(text, scope) {
      const root = scopeOf(scope);
      if (!root) return null;
      const hits = all(root).filter((e) => !SKIP.has(e.tagName) && shown(e) && (shownTextOf(e) === text || labelsOf(e).map(norm).includes(text)));
      const el = hits.find((e) => e.localName === 'ki-button' || e.localName === 'ki-icon-button' || e.localName === 'button');
      return el ? el.hasAttribute('disabled') || el.disabled === true : null;
    },
    click(text, scope, nth = 0) {
      const root = scopeOf(scope);
      if (!root) throw new Error(`no ${scope} on screen`);
      const hits = all(root).filter(
        (e) => !SKIP.has(e.tagName) && shown(e) && !isCurrentPlace(e) && (shownTextOf(e) === text || ownLabel(e) === text || labelsOf(e).map(norm).includes(text)),
      );
      let innermost = hits.filter((e) => !hits.some((o) => o !== e && contains(e, o)));
      // A tab of the panel carries a small count after its name («Comentarios 2»): it is still the tab of that name.
      if (!innermost.length) {
        const counted = all(root).filter((e) => e.getAttribute('role') === 'tab' && shown(e) && shownTextOf(e).replace(/\s*\d+$/, '') === text);
        innermost = counted;
      }
      const el = innermost[nth];
      if (!el) throw new Error(`nothing on screen reads "${text}"${scope ? ' in the ' + scope : ''}`);
      H.clickElement(el);
      return describe(el);
    },
    clickElement(el) {
      el.scrollIntoView({ block: 'center', inline: 'nearest' });
      const r = el.getBoundingClientRect();
      const x = r.left + r.width / 2;
      const y = r.top + r.height / 2;
      let target = document.elementFromPoint(x, y);
      while (target && target.shadowRoot) {
        const inner = target.shadowRoot.elementFromPoint(x, y);
        if (!inner || inner === target) break;
        target = inner;
      }
      if (!target || !(contains(el, target) || contains(target, el))) {
        throw new Error(`${describe(el)} is covered by ${describe(target)}`);
      }
      // A segment answers to the button inside it: its words are not in that button's own tree.
      if (target.localName === 'ki-segment') target = target.shadowRoot.querySelector('button');
      // A Kimen button that is available again tells the button inside it a frame later: a click before that is lost.
      let kimen = target;
      while (kimen && !/^ki-(icon-)?button$/.test(kimen.localName)) kimen = up(kimen);
      if (kimen && !kimen.disabled && kimen.shadowRoot?.querySelector('button')?.disabled) throw new Error(`${describe(el)} does not take a click yet`);
      const base = { bubbles: true, composed: true, cancelable: true, clientX: x, clientY: y, button: 0, view: window };
      const pointer = { ...base, pointerId: 1, pointerType: 'mouse', isPrimary: true };
      target.dispatchEvent(new PointerEvent('pointerdown', { ...pointer, buttons: 1 }));
      target.dispatchEvent(new MouseEvent('mousedown', { ...base, buttons: 1 }));
      for (let f = target; f; f = up(f)) {
        if (f.tabIndex >= 0 || f.isContentEditable) {
          f.focus();
          break;
        }
      }
      target.dispatchEvent(new PointerEvent('pointerup', pointer));
      target.dispatchEvent(new MouseEvent('mouseup', base));
      // An icon's <svg> has no click(): the click goes to the nearest element that has one.
      let clickable = target;
      while (clickable && typeof clickable.click !== 'function') clickable = up(clickable);
      (clickable || el).click();
    },
    // The navigator's rows in screen order: label, status, how far right the row's first visible mark
    // starts (its chevron or its text: the drawing lines up a chapter's label, after its chevron, with
    // its parts' labels, so the indent is read from the leftmost mark), and expansion.
    rows() {
      return rowElements().map((row) => {
        const nodes = rowTexts(row);
        const text = norm(nodes.map((n) => n.data).join(' '));
        const m = /^(.*?)\s*(publicada|publicado|borrador|vacía|vacío|aprobada|aprobado|programada|programado)?$/.exec(text);
        let left = Infinity;
        for (const n of nodes) {
          const range = document.createRange();
          range.selectNodeContents(n);
          left = Math.min(left, range.getBoundingClientRect().left);
        }
        const isIcon = (e) => ['svg', 'img'].includes(e.localName) || e.localName.endsWith('-icon') || e.localName === 'ki-icon';
        const ownRow = (e) => {
          for (let n = up(e); n; n = up(n)) if (isTreeitem(n)) return n;
          return null;
        };
        for (const e of all(row)) if (e !== row && isIcon(e) && ownRow(e) === row && shown(e)) left = Math.min(left, e.getBoundingClientRect().left);
        const x = Number.isFinite(left) ? Math.round(left) : null;
        const inner = row.querySelector('[aria-expanded]') || (row.shadowRoot && row.shadowRoot.querySelector('[aria-expanded]'));
        const expanded = row.getAttribute('aria-expanded') ?? (inner ? inner.getAttribute('aria-expanded') : null);
        return { text, label: m[1], status: m[2] || null, x, expanded };
      });
    },
    // Clicks row `index` of the navigator (as listed by rows()) on its label.
    clickRowAt(index) {
      const row = rowElements()[index];
      if (!row) throw new Error(`the navigator has no row ${index}`);
      const nodes = rowTexts(row);
      H.clickElement(nodes.length ? nodes[0].parentElement : row);
      return H.rows()[index].label;
    },
    /** Finds the `nth` row under `label` and presses it at once: a list read in one call may be another by the next. */
    clickRowNamed(label, nth) {
      const index = H.rows().flatMap((row, at) => (row.label === label ? [at] : []))[nth];
      if (index === undefined) return false;
      H.clickRowAt(index);
      return true;
    },
    /** Finds the row `label` inside the row `parent` and presses it at once, for a tree that may still be growing. */
    clickRowInside(parent, label) {
      const rows = H.rows();
      const at = rows.findIndex((row) => row.label === parent);
      if (at === -1) return false;
      for (let i = at + 1; i < rows.length && rows[i].x > rows[at].x; i++) {
        if (rows[i].label !== label) continue;
        H.clickRowAt(i);
        return true;
      }
      return false;
    },
    /** Presses the first row that is folded, and says which; null once none is. */
    unfoldNext() {
      const rows = H.rows();
      const at = rows.findIndex((row) => row.expanded === 'false');
      if (at === -1) return null;
      H.clickRowAt(at);
      return { at, label: rows[at].label };
    },
    editor() {
      const main = region('editor');
      const ed = editorRoot();
      const title = main ? all(main).find((e) => e.localName === 'h1' && shown(e)) : null;
      const active = (() => {
        let a = document.activeElement;
        while (a && a.shadowRoot && a.shadowRoot.activeElement) a = a.shadowRoot.activeElement;
        return a;
      })();
      return {
        exists: Boolean(ed),
        title: title ? shownTextOf(title) : null,
        text: ed ? norm(ed.textContent) : null,
        focused: Boolean(ed && active && contains(ed, active)),
        blocks: ed
          ? blocksOf(ed).map((b) => ({ tag: b.localName, text: norm(b.textContent), editable: b.isContentEditable, hr: b.localName === 'hr' || Boolean(b.querySelector('hr')) }))
          : [],
      };
    },
    // Puts the caret in block `index` of the editor (negative counts from the end): at its end, or
    // just before its last character.
    caret(index, where) {
      const ed = editorRoot();
      if (!ed) throw new Error('no editor on screen');
      const blocks = blocksOf(ed);
      const block = blocks[index < 0 ? blocks.length + index : index];
      if (!block) throw new Error(`the editor has no block ${index}`);
      block.scrollIntoView({ block: 'center' });
      ed.focus();
      const texts = textNodesOf(block).filter((n) => n.data.length);
      const range = document.createRange();
      if (!texts.length) {
        range.setStart(block, 0);
      } else {
        const last = texts[texts.length - 1];
        const trimmed = last.data.replace(/\s+$/, '').length;
        range.setStart(last, where === 'beforeLast' ? trimmed - 1 : trimmed);
      }
      range.collapse(true);
      const selection = getSelection();
      selection.removeAllRanges();
      selection.addRange(range);
      return norm(block.textContent);
    },
    // Tries to type `text` inside the editor block whose text contains `part`, the way an author
    // would (caret inside it, then input); returns the block's text afterwards.
    typeInsideBlock(part, text) {
      const ed = editorRoot();
      if (!ed) throw new Error('no editor on screen');
      const block = blocksOf(ed).find((b) => norm(b.textContent).includes(part));
      if (!block) throw new Error(`no editor block contains "${part}"`);
      const texts = textNodesOf(block).filter((n) => n.data.length);
      ed.focus();
      const range = document.createRange();
      if (texts.length) range.setStart(texts[0], Math.min(1, texts[0].data.length));
      else range.setStart(block, 0);
      range.collapse(true);
      getSelection().removeAllRanges();
      getSelection().addRange(range);
      document.execCommand('insertText', false, text);
      return norm(block.textContent);
    },
    // Puts the caret in the editor block whose text is `wanted` (compared in NFC): at its end, or
    // just before its last character. Returns the block's index.
    caretInBlock(wanted, where) {
      const ed = editorRoot();
      if (!ed) throw new Error('no editor on screen');
      const blocks = blocksOf(ed);
      const index = blocks.findIndex((b) => norm(b.textContent).normalize('NFC') === norm(wanted).normalize('NFC'));
      if (index === -1) throw new Error(`no editor block reads "${wanted}"; blocks: ${blocks.map((b) => norm(b.textContent)).join(' | ')}`);
      H.caret(index, where);
      return index;
    },
    // Puts the caret where `before` ends inside the block that contains it.
    caretAfterText(blockIndex, offsetInBlock) {
      const ed = editorRoot();
      const blocks = blocksOf(ed);
      const block = blocks[blockIndex < 0 ? blocks.length + blockIndex : blockIndex];
      ed.focus();
      let left = offsetInBlock;
      for (const n of textNodesOf(block)) {
        if (left <= n.data.length) {
          const range = document.createRange();
          range.setStart(n, left);
          range.collapse(true);
          getSelection().removeAllRanges();
          getSelection().addRange(range);
          return true;
        }
        left -= n.data.length;
      }
      throw new Error(`block ${blockIndex} is shorter than ${offsetInBlock}`);
    },
    insert(text) {
      return document.execCommand('insertText', false, text);
    },
    selectWord(index, word) {
      const ed = editorRoot();
      const block = blocksOf(ed)[index];
      const walker = document.createTreeWalker(block, NodeFilter.SHOW_TEXT);
      const nodes = [];
      for (let node = walker.nextNode(); node; node = walker.nextNode()) nodes.push(node);
      // review-4b selects a phrase that can start inside a mention decoration.
      const at = nodes.map((node) => node.data).join('').indexOf(word);
      if (at < 0) return false;
      const pointAt = (offset) => {
        for (const node of nodes) {
          if (offset <= node.data.length) return [node, offset];
          offset -= node.data.length;
        }
        throw new Error('The selection extends beyond its block');
      };
      const range = document.createRange();
      range.setStart(...pointAt(at));
      range.setEnd(...pointAt(at + word.length));
      ed.focus();
      getSelection().removeAllRanges();
      getSelection().addRange(range);
      document.dispatchEvent(new Event('selectionchange'));
      return true;
    },
    // Elements of the prose that draw a line under text: an underline, or a bottom border.
    underlinesInProse() {
      const ed = editorRoot();
      if (!ed) return null;
      const out = [];
      for (const el of all(ed)) {
        if (!shown(el)) continue;
        const cs = getComputedStyle(el);
        const underline = /underline/.test(cs.textDecorationLine) || (cs.borderBottomStyle !== 'none' && parseFloat(cs.borderBottomWidth) > 0 && cs.display.startsWith('inline'));
        if (underline) out.push(describe(el));
      }
      return out;
    },
    // Selects, as an author dragging across the page would, from `delta` characters after where `startPart`
    // starts to `delta` characters after where `endPart` starts: each part is a piece of the text of some
    // block of the editor, and the two blocks may be several blocks apart (a fixed block may lie between).
    selectBetween(startPart, startDelta, endPart, endDelta) {
      const ed = editorRoot();
      if (!ed) throw new Error('no editor on screen');
      const pointOf = (part, delta) => {
        for (const block of blocksOf(ed)) {
          for (const n of textNodesOf(block)) {
            const at = n.data.normalize('NFC').indexOf(part);
            if (at >= 0) return [n, at + delta];
          }
        }
        throw new Error(`no editor block holds "${part}"`);
      };
      const [startNode, startAt] = pointOf(startPart, startDelta);
      const [endNode, endAt] = pointOf(endPart, endDelta);
      ed.focus();
      const range = document.createRange();
      range.setStart(startNode, startAt);
      range.setEnd(endNode, endAt);
      getSelection().removeAllRanges();
      getSelection().addRange(range);
      document.dispatchEvent(new Event('selectionchange'));
      return norm(String(getSelection()));
    },
    // Where a region and each piece of text in it lie, in points of the window, and how big the window is.
    // The region is found even when the window clips it away, which is the case this is asked about.
    regionBox(name) {
      const el = region(name, true);
      if (!el) return null;
      const box = (r) => ({ top: Math.round(r.top * 10) / 10, bottom: Math.round(r.bottom * 10) / 10, left: Math.round(r.left * 10) / 10, right: Math.round(r.right * 10) / 10 });
      const texts = textNodesOf(el).map((n) => {
        const range = document.createRange();
        range.selectNodeContents(n);
        return { text: norm(n.data), ...box(range.getBoundingClientRect()) };
      });
      return { ...box(el.getBoundingClientRect()), texts, window: { width: innerWidth, height: innerHeight } };
    },
    // The actions of the menu on screen, one text each, in the order they are shown.
    menuItems() {
      return all()
        .filter((e) => (e.getAttribute('role') === 'menuitem' || e.localName.endsWith('menu-item')) && shown(e))
        .map((e) => norm(e.textContent));
    },
    viewport() {
      return { width: innerWidth, height: innerHeight };
    },
  };
  return H;
}

// Fast-forwards every finite animation on the page (in shadow roots too) to its end before anything is
// read, as Playwright's `animations: 'disabled'` does: WebKit pauses animations in a window it
// considers hidden (document.visibilityState), and an entrance animation stopped at opacity 0 would
// otherwise hide what the author sees once it ends. Infinite animations are left as they are.
export function finishAnimations() {
  const roots = [document];
  for (let i = 0; i < roots.length; i++) {
    for (const el of roots[i].querySelectorAll('*')) if (el.shadowRoot) roots.push(el.shadowRoot);
  }
  for (const root of roots) {
    for (const animation of root.getAnimations ? root.getAnimations() : []) {
      const end = animation.effect && animation.effect.getComputedTiming().endTime;
      if (Number.isFinite(end)) animation.finish();
    }
  }
}

const SOURCE = `(${pageHelpers.toString()})()`;
const FINISH = `(${finishAnimations.toString()})();`;

/** How long a wait goes on before it takes the app for hung. */
const HUNG_MS = 30_000;

/** Runs one page helper in the app and returns its result. */
const run = (browser, name, args) =>
  browser.execute(`${FINISH} const H = ${SOURCE}; return H[${JSON.stringify(name)}].apply(null, arguments);`, ...args);

// A click that finds nothing to press (or finds it covered, or not available yet) throws before it touches the page, so it is
// safe to try again: the screen was between two states (a menu opening, a list drawn again after a file event), which
// under load can last longer than the gap between the check that saw the control and the click on it.
const NOT_YET = /nothing on screen reads|\bno \w+ on screen|is covered by|does not take a click yet/;

/** Like `page`, but a click that finds nothing throws at once: for a caller that takes the failure as its answer. */
export const pageOnce = (browser, name, ...args) => run(browser, name, args);

export async function page(browser, name, ...args) {
  if (name !== 'click') return run(browser, name, args);
  const giveUpAt = Date.now() + HUNG_MS;
  for (;;) {
    try {
      return await run(browser, name, args);
    } catch (error) {
      if (!NOT_YET.test(String(error && error.message)) || Date.now() > giveUpAt) throw error;
      await sleep(100);
    }
  }
}

/**
 * Polls `read()` until `ok(value)` holds; fails with `message` and the last value once it takes the app for hung. The wait is
 * for a state, never for a speed: on a Mac that runs several apps at once a fact that takes a moment can take many seconds,
 * so a `timeout` may ask to wait longer than HUNG_MS, never less.
 */
export async function eventually(read, ok, { timeout = HUNG_MS, interval = 200, message = 'condition' } = {}) {
  const limit = Math.max(timeout, HUNG_MS);
  const deadline = Date.now() + limit;
  let value;
  let error;
  while (Date.now() < deadline) {
    try {
      value = await read();
      error = undefined;
      if (ok(value)) return value;
    } catch (e) {
      error = e;
    }
    await sleep(interval);
  }
  throw new Error(`${message} did not happen within ${limit} ms; last seen: ${error ? error.message : JSON.stringify(value)}`);
}

export const cycleCloseGone = (browser) => browser.execute(() => document.querySelector('vv-cycle-close') === null);

/**
 * «Ahora no» on the close of a cycle, which may still be on its way to the screen: pressed once, and the close leaves. A close
 * that was never there is not one that left.
 */
export async function dismissCycleClose(browser) {
  await page(browser, 'click', 'Ahora no');
  await eventually(() => cycleCloseGone(browser), Boolean, { interval: 50, message: '«Ahora no» taking the close off the screen' });
}

/** The library is on screen when it lists the work. */
export async function waitForLibrary(browser, work = 'Tidewater') {
  return eventually(
    () => page(browser, 'find', work, 'library'),
    (matches) => matches.length > 0,
    { timeout: 30_000, message: `the library listing "${work}"` },
  );
}

/** Opens the work from the library, as the author does, and waits for the navigator's rows. */
export async function openWork(browser, work = 'Tidewater') {
  await waitForLibrary(browser, work);
  await page(browser, 'click', work, 'library');
  return eventually(() => page(browser, 'rows'), (rows) => rows.length > 0, { message: `the navigator of "${work}"` });
}

/** Opens a branch from the navigator and waits until the editor shows it under its label. */
export async function openBranch(browser, label, nth = 0) {
  await eventually(() => page(browser, 'clickRowNamed', label, nth), Boolean, { message: `the navigator showing a row "${label}"` });
  return eventually(() => page(browser, 'editor'), (e) => e.exists && e.title === label, {
    message: `the editor showing "${label}"`,
  });
}

/** Opens the menu of the author space at the foot of the lateral and chooses «Biblioteca», which leads back to the library. */
export function pressSpaceCrumb(browser) {
  return chooseFromSpaceMenu(browser, 'Biblioteca');
}

/** Closes the work: the author space's menu leads back to the library. */
export async function closeWork(browser, work = 'Tidewater') {
  await pressSpaceCrumb(browser);
  return waitForLibrary(browser, work);
}

/** Chooses an entry of the author space menu at the foot of the lateral (Biblioteca, Tu voz, Guía de práctica, Ajustes). */
export async function chooseFromSpaceMenu(browser, entry) {
  await eventually(() => browser.execute(() => {
    const menu = document.querySelector('#space-menu');
    menu?.click();
    return Boolean(menu);
  }), Boolean, { message: 'the author space menu at the foot of the lateral' });
  await eventually(() => pageOnce(browser, 'click', entry).then(() => true, () => false), Boolean, { message: `the «${entry}» entry of the space menu` });
}

/** The tab of the lateral each page of the Cuaderno is found in. */
const MODE_OF = { Decisiones: 'Cuaderno', Revisiones: 'Cuaderno' };
/** The views that join branches and roots, in the line «Vistas» of the Árbol (E167). */
const TREE_VIEWS = ['Cronología', 'Descubrimientos', 'Canon', 'Material', 'Calendario'];
/** The views of the title bar, at hand in every tab of the lateral (E60). */
const BAR_VIEWS = ['Mapa', 'Métricas'];

/** Opens the line «Vistas» of the Árbol when it is folded, once the work has said which views it has. */
export async function openVistas(browser) {
  await eventually(() => browser.execute(() => {
    const line = document.querySelector('nav [data-vistas]');
    if (line && line.getAttribute('aria-expanded') !== 'true') line.click();
    return line?.getAttribute('aria-expanded') === 'true';
  }), Boolean, { message: 'the views of the Árbol, open' });
  // That the line stands open is kept in the space: a check that looks at the files takes them after it.
  await sleep(300);
}

/**
 * Opens a view of the work as the author does: «Mapa» and «Métricas» from the title bar; a page of the Árbol or one of its
 * views from the top of the lateral, whatever tab is chosen; the rest from the tab that lists it.
 */
export async function openView(browser, name, { days = false } = {}) {
  const entry = name;
  if (BAR_VIEWS.includes(entry)) return pressBarView(browser, entry);
  if (MODE_OF[entry]) {
    await page(browser, 'click', MODE_OF[entry], 'navigator');
    await sleep(150);
  }
  if (TREE_VIEWS.includes(entry)) await openVistas(browser);
  await page(browser, 'click', entry, 'navigator');
  // Cronología opens on the days of the story; the checks that read its parts, events and scenes in the order they are told
  // ask for the telling, unless they come for the days.
  if (entry === 'Cronología' && !days) {
    await eventually(() => pageOnce(browser, 'click', 'Por orden de lectura', 'editor').then(() => true, () => false), Boolean, { message: 'the order of the telling in Cronología' });
  }
}

/** Presses «Mapa» or «Métricas» in the title bar; the one that is open already stays open. */
export const pressBarView = (browser, name) => eventually(() => browser.execute((wanted) => {
  const button = [...document.querySelectorAll('vv-title-views [data-view]')].find((item) => item.textContent.trim() === wanted);
  if (button && button.getAttribute('aria-pressed') !== 'true') button.click();
  return Boolean(button);
}, name), Boolean, { message: `«${name}» in the title bar` });

/** Goes back from a view of the work to the part that was in the editor, as the author does: «Atrás» in the bar. */
export async function backToEditor(browser, label = 'Parte (II)') {
  await page(browser, 'click', 'Atrás', 'titleBar');
  return eventually(() => page(browser, 'editor'), (editor) => editor.exists && editor.title === label, { message: `the editor showing "${label}"` });
}

/** Shows or hides the right-hand panel with the button of the title bar, whichever label it has now. */
export async function togglePanel(browser) {
  await browser.execute(() => {
    const button = [...document.querySelectorAll('header button, header ki-icon-button')].find((item) => /el panel \(⌥⌘0\)/.test(item.getAttribute('aria-label') || item.getAttribute('label') || ''));
    if (!button) throw new Error('no button for the panel in the title bar');
    button.click();
  });
}

/**
 * Types `text` one character at a time where the caret is, `gap` ms apart, then checks that the
 * editor really received it (so a failure later is about saving, not about typing).
 */
export async function type(browser, text, { gap = 40 } = {}) {
  for (const ch of text) {
    await page(browser, 'insert', ch);
    if (gap) await sleep(gap);
  }
  const shown = await page(browser, 'editor');
  if (!shown.text || !shown.text.includes(text)) {
    throw new Error(`the editor did not take the typed text "${text}"; it shows: ${shown.text}`);
  }
  return Date.now();
}

/**
 * The page records the moment of every edit it receives (the author's keys as the app saw them, not as a slow
 * WebDriver round trip reports them). `edits(browser)` reads back the last moment and the longest pause between
 * two edits, so a pause is measured from what the app saw, whatever load the machine is under.
 */
export async function watchEdits(browser) {
  await browser.execute(`
    window.__edits = { last: 0, longestGap: 0 };
    document.addEventListener('input', () => {
      const now = Date.now();
      if (window.__edits.last) window.__edits.longestGap = Math.max(window.__edits.longestGap, now - window.__edits.last);
      window.__edits.last = now;
    }, true);
  `);
  return { read: () => browser.execute('return window.__edits') };
}

/**
 * Selects `word` in block `index` and keeps it selected: marks that draw after the editor opens (mentions, spelling)
 * split the text nodes and drop a selection made just before them, so the selection is made again until it holds.
 * Returns true once the page still reports the word as selected after a short settle; false if the word is not there.
 */
export async function selectWordSteady(browser, index, word) {
  let found = false;
  await eventually(async () => {
    found = await page(browser, 'selectWord', index, word);
    if (!found) return true;
    await sleep(250);
    return browser.execute(() => getSelection().toString());
  }, (held) => held === true || String(held).replace(/\s+/g, ' ').trim() === word.replace(/\s+/g, ' ').trim(), { interval: 50, message: `"${word}" staying selected` });
  return found;
}

/** Places the caret at the end of block `index` (negative from the end) and types `text`. */
export async function typeAtEnd(browser, index, text, options) {
  await eventually(() => page(browser, 'editor'), (editor) => editor.blocks.some((block) => block.editable), { message: 'a text that can be typed in' });
  // A text that takes another place leaves the screen for a moment, which may be now.
  await eventually(() => page(browser, 'caret', index, 'end').then(() => true), Boolean, { message: 'the caret in the text' });
  await sleep(100);
  return type(browser, text, options);
}

/** Places the caret before the last character of block `index` and types `text`. */
export async function typeBeforeLast(browser, index, text, options) {
  await page(browser, 'caret', index, 'beforeLast');
  await sleep(100);
  return type(browser, text, options);
}

/** A phrase is on screen when it appears as a whole word (or words) in some shown text or label. */
export function showsPhrase(words, phrase) {
  const escaped = phrase.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
  const re = new RegExp(`(^|[^\\p{L}\\p{N}])${escaped}($|[^\\p{L}\\p{N}])`, 'u');
  return words.some((w) => re.test(w));
}

/** Expands every collapsed row of the navigator once, as the author would, and returns the rows. */
export async function expandAll(browser) {
  // Far more than any fixture has: what is left folded after these is a row that does not unfold.
  for (let round = 0; round < 100; round++) {
    const pressed = await page(browser, 'unfoldNext');
    if (!pressed) return page(browser, 'rows');
    await eventually(() => page(browser, 'rows'), (now) => now[pressed.at] && now[pressed.at].expanded !== 'false', {
      message: `row "${pressed.label}" expanding`,
    });
  }
  throw new Error('rows of the navigator stay folded');
}

/** Clicks row `index` and waits until the editor shows a branch under that row's label. */
export async function openRow(browser, index) {
  const label = await page(browser, 'clickRowAt', index);
  return eventually(() => page(browser, 'editor'), (e) => e.exists && e.title === label, {
    message: `the editor showing row ${index} ("${label}")`,
  });
}

/** The rows inside the row labelled `parent` (its children and their descendants), in screen order. */
export function rowsInside(rows, parent, nth = 0) {
  const at = rows.map((r, i) => [r, i]).filter(([r]) => r.label === parent)[nth]?.[1];
  if (at === undefined) throw new Error(`the navigator has no row "${parent}" (rows: ${rows.map((r) => r.text).join(' | ')})`);
  const inside = [];
  for (let i = at + 1; i < rows.length && rows[i].x > rows[at].x; i++) inside.push({ ...rows[i], index: i });
  return inside;
}

/**
 * Adds a part to chapter 5 from the navigator, as drawn in design/canvas/EstadosNavegador.dc.html:
 * with part 2 open, the «+» "Añadir rama" opens a menu that proposes first what goes next to where
 * the author is, "Nueva parte en el capítulo 5".
 */
export async function addPartToChapter5(browser) {
  const rows = await expandAll(browser);
  // Chapter 5's own part 2: another chapter may have a "Parte (II)" too.
  const part2 = rowsInside(rows, 'Capítulo 5').find((r) => r.label === 'Parte (II)');
  if (!part2) throw new Error(`chapter 5 shows no "Parte (II)" (rows: ${rows.map((r) => r.text).join(' | ')})`);
  await openRow(browser, part2.index);
  await page(browser, 'click', 'Añadir rama', 'navigator');
  await eventually(() => page(browser, 'find', 'Nueva parte en el capítulo 5', null), (hits) => hits.length > 0, {
    message: 'the menu of «Añadir rama» offering "Nueva parte en el capítulo 5"',
  });
  await page(browser, 'click', 'Nueva parte en el capítulo 5', null);
}

/** What the status bar says, as one line of shown text. */
export function statusBar(browser) {
  return page(browser, 'shownText', 'statusBar');
}
