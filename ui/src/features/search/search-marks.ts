// Plain DOM, no framework: marks the words of a result where she reads them. The marks are drawn by the browser over the text
// that is already there (CSS custom highlights): nothing is added to what she wrote, and no file is touched.
import type { SearchRange } from '../../engine/bindings';
import { placedMatches } from '../../rules/search/search';

/** What to mark: a sentence with its matches, and the containers where it may be, the closest first. */
export interface Mark {
  readonly sentence: string;
  readonly matches: readonly SearchRange[];
  readonly within: readonly string[];
}

const HIGHLIGHT = 'vv-search';
/** A field is not text the browser can highlight: its mark is drawn over it. */
/** The colour of the marks, from the theme's tokens, which a shadow root inherits. */
const MARK = 'rgba(var(--vv-moss-rgb), var(--vv-mark-alpha, 0.24))';
const SHEET = `::highlight(${HIGHLIGHT}) { background-color: ${MARK}; }`;

/** Text that can be searched: a run of text nodes, or what a field holds. */
type Run = { readonly text: string } & ({ readonly nodes: readonly Text[] } | { readonly field: HTMLTextAreaElement | HTMLInputElement });

let shadowStyle: CSSStyleSheet | null = null;

function adopt(root: ShadowRoot): void {
  if (!shadowStyle) {
    shadowStyle = new CSSStyleSheet();
    shadowStyle.replaceSync(SHEET);
  }
  if (!root.adoptedStyleSheets.includes(shadowStyle)) root.adoptedStyleSheets = [...root.adoptedStyleSheets, shadowStyle];
}

/** Whether the text is on the screen: a view keeps what it hides, and words marked there would mark nothing. */
function drawn(text: Text): boolean {
  const range = document.createRange();
  range.selectNodeContents(text);
  return range.getClientRects().length > 0;
}

/** A component's own tree, such as a message's Markdown: it takes the mark's style with it. */
function gatherShadow(root: ShadowRoot, texts: Text[], fields: Run[]): void {
  adopt(root);
  root.childNodes.forEach((child) => gather(child, texts, fields));
}

const isField = (node: Node): node is HTMLTextAreaElement | HTMLInputElement =>
  node instanceof HTMLTextAreaElement || (node instanceof HTMLInputElement && node.type === 'text');

/** A style sheet and the mark's own painting are not words to look in. */
const skipped = (node: Node): boolean => node instanceof HTMLStyleElement || (node instanceof Element && node.hasAttribute('data-search-mark'));

function gather(node: Node, texts: Text[], fields: Run[]): void {
  if (node instanceof Text) {
    if (drawn(node)) texts.push(node);
  } else if (isField(node)) {
    if (node.getClientRects().length) fields.push({ text: node.value, field: node });
  } else if (!skipped(node)) {
    if (node instanceof Element && node.shadowRoot) gatherShadow(node.shadowRoot, texts, fields);
    node.childNodes.forEach((child) => gather(child, texts, fields));
  }
}

function runsOf(container: Element): readonly Run[] {
  const texts: Text[] = [];
  const fields: Run[] = [];
  gather(container, texts, fields);
  return [{ text: texts.map((text) => text.data).join(''), nodes: texts }, ...fields];
}

/** The position `offset` of a run of text nodes, as a node and its own offset. */
function pointAt(nodes: readonly Text[], offset: number, ending: boolean): readonly [Text, number] | null {
  let left = offset;
  for (const node of nodes) {
    if (left < node.length || (ending && left === node.length)) return [node, left];
    left -= node.length;
  }
  return null;
}

function rangesOf(nodes: readonly Text[], matches: readonly SearchRange[]): readonly Range[] {
  return matches.flatMap(({ start, end }) => {
    const [from, to] = [pointAt(nodes, start, false), pointAt(nodes, end, true)];
    if (!from || !to) return [];
    const range = document.createRange();
    range.setStart(from[0], from[1]);
    range.setEnd(to[0], to[1]);
    return [range];
  });
}

/** The same words as the field's, in its own type, with only the matches painted. */
function overField(field: HTMLTextAreaElement | HTMLInputElement, matches: readonly SearchRange[]): HTMLElement {
  const sheet = document.createElement('div');
  sheet.setAttribute('data-search-mark', '');
  sheet.setAttribute('aria-hidden', 'true');
  const style = getComputedStyle(field);
  for (const name of ['font', 'letter-spacing', 'line-height', 'padding', 'border-width', 'box-sizing', 'text-align', 'text-indent']) {
    sheet.style.setProperty(name, style.getPropertyValue(name));
  }
  Object.assign(sheet.style, {
    position: 'absolute', pointerEvents: 'none', color: 'transparent', borderStyle: 'solid', borderColor: 'transparent',
    whiteSpace: field instanceof HTMLInputElement ? 'pre' : 'pre-wrap', overflowWrap: 'break-word', overflow: 'hidden',
    left: `${field.offsetLeft}px`, top: `${field.offsetTop}px`, width: `${field.offsetWidth}px`, height: `${field.offsetHeight}px`,
  });
  let at = 0;
  for (const { start, end } of matches) {
    const hit = document.createElement('mark');
    hit.textContent = field.value.slice(start, end);
    Object.assign(hit.style, { background: MARK, color: 'transparent', borderRadius: '3px' });
    sheet.append(field.value.slice(at, start), hit);
    at = end;
  }
  sheet.append(field.value.slice(at));
  field.after(sheet);
  return sheet;
}

/** Keeps one mark on screen while its place is drawn, redrawn or scrolled, until it is cleared. */
export class SearchMarks {
  private mark: Mark | null = null;
  private watching: MutationObserver | null = null;
  private frame = 0;
  private sheets: HTMLElement[] = [];
  private shown = '';
  private scrollUntil = 0;

  show(mark: Mark): void {
    this.clear();
    this.mark = mark;
    this.scrollUntil = performance.now() + 1500;
    this.watching = new MutationObserver((changes) => {
      if (changes.some((change) => !this.own(change))) this.later();
    });
    this.watching.observe(document.body, { subtree: true, childList: true, characterData: true, attributes: true });
    this.later();
  }

  clear(): void {
    this.watching?.disconnect();
    this.watching = null;
    cancelAnimationFrame(this.frame);
    this.frame = 0;
    this.mark = null;
    this.shown = '';
    this.erase();
  }

  private own(change: MutationRecord): boolean {
    const nodes = [...change.addedNodes, ...change.removedNodes];
    return nodes.length > 0 && nodes.every((node) => node instanceof Element && node.hasAttribute('data-search-mark'));
  }

  private erase(): void {
    CSS.highlights.delete(HIGHLIGHT);
    this.sheets.forEach((sheet) => sheet.remove());
    this.sheets = [];
  }

  private later(): void {
    if (this.frame) return;
    this.frame = requestAnimationFrame(() => {
      this.frame = 0;
      this.draw();
    });
  }

  private draw(): void {
    const mark = this.mark;
    if (!mark) return;
    this.erase();
    for (const selector of mark.within) {
      const container = document.querySelector(selector);
      if (container && this.drawIn(container, mark)) return;
    }
  }

  private drawIn(container: Element, mark: Mark): boolean {
    const runs = runsOf(container);
    const run = runs.find((one) => one.text.includes(mark.sentence)) ?? runs.find((one) => placedMatches(one.text, mark.sentence, mark.matches).length > 0);
    if (!run) return false;
    const found = placedMatches(run.text, mark.sentence, mark.matches);
    if (!found.length) return false;
    if ('field' in run) {
      this.sheets.push(overField(run.field, found));
      this.reveal(run.field);
      return true;
    }
    const ranges = rangesOf(run.nodes, found);
    CSS.highlights.set(HIGHLIGHT, new Highlight(...ranges));
    this.reveal(ranges[0]?.startContainer.parentElement ?? null);
    return ranges.length > 0;
  }

  /** Brings the words into view while the place is still settling; afterwards she scrolls as she likes. */
  private reveal(element: Element | null): void {
    if (!element || performance.now() > this.scrollUntil) return;
    element.scrollIntoView({ block: 'center', inline: 'nearest' });
    if (this.shown !== 'yes') {
      this.shown = 'yes';
      setTimeout(() => this.later(), 350);
    }
  }
}
