// The two versions of a passage, in the passage's own place (P25, E124): two boxes, each with its text and what differs marked,
// and the answers under them. All of it is decoration. The blocks the boxes stand for stay in the document as they are, out of
// sight and closed to changes, so nothing here is ever saved and nothing of hers changes without her seeing it.
import { Extension } from '@tiptap/core';
import { DOMSerializer, type Node as ProseNode, type Schema } from '@tiptap/pm/model';
import { Plugin, PluginKey, Selection, type EditorState, type Transaction } from '@tiptap/pm/state';
import { Decoration, DecorationSet, type EditorView } from '@tiptap/pm/view';
import type { Block } from '../engine/bindings';
import { toDocJson } from '../rules/writing/blocks';
import { newBlockId } from '../rules/ids';
import { MARK } from '../rules/writing/release';
import { differing, type Span, type VersionBox, type VersionPlace } from '../rules/writing/two-versions';

export type VersionChoice = 'first' | 'second' | 'both' | 'later';

/** What the screen draws the boxes with: its own words, buttons and icons. */
export interface VersionScreen {
  readonly pick: string;
  /** None when only one of the two can stay. */
  readonly both: string | null;
  readonly later: string;
  button(label: string, quiet: boolean, press: () => void): HTMLElement;
  icon(name: string): Node;
  choose(choice: VersionChoice): void;
}

/** The nodes of the document a pair of boxes stands for. */
interface Held {
  readonly from: number;
  readonly to: number;
  readonly place: VersionPlace;
}

interface Shown {
  readonly held: readonly Held[];
  readonly screen: VersionScreen;
  readonly set: DecorationSet;
}

const KEY = new PluginKey<Shown | null>('vivarium-two-versions');

const docOf = (schema: Schema, blocks: readonly Block[]): ProseNode => schema.nodeFromJSON(toDocJson(blocks, newBlockId));

/** The nodes of `doc` that hold the blocks `from` to `to` of the file. A node with a mark over it stands for two. */
function rangeOf(doc: ProseNode, from: number, to: number): { from: number; to: number } | null {
  let [block, start, end] = [0, -1, -1];
  doc.forEach((node, offset) => {
    const next = block + (node.attrs[MARK] ? 2 : 1);
    if (start < 0 && next > from) start = offset;
    if (block < to) end = offset + node.nodeSize;
    block = next;
  });
  if (from === to) {
    const at = start < 0 ? doc.content.size : start;
    return from <= block ? { from: at, to: at } : null;
  }
  return start < 0 || to > block ? null : { from: start, to: end };
}

const texts = (doc: ProseNode): string => {
  const found: string[] = [];
  doc.forEach((node) => found.push(`${node.type.name}:${node.textBetween(0, node.content.size, '\n', '\ufffc')}:${String(node.attrs['text'] ?? '')}`));
  return found.join('\n');
};

/** The stretch of the document a place stands for, only when it says exactly what the box that shows it says. */
function heldBy(doc: ProseNode, place: VersionPlace): Held | null {
  const range = rangeOf(doc, place.from, place.to);
  if (!range) return null;
  const blocks = place.boxes[place.held].blocks;
  const here = doc.cut(range.from, range.to);
  const agrees = range.from === range.to ? blocks.length === 0 : texts(here) === texts(docOf(doc.type.schema, blocks));
  return agrees ? { ...range, place } : null;
}

/** The text nodes of a box, with what stands between two blocks, so that what differs can be found across them. */
function textsOf(root: HTMLElement): { node: Text; from: number }[] & { text: string } {
  const found = Object.assign([] as { node: Text; from: number }[], { text: '' });
  const walker = document.createTreeWalker(root, NodeFilter.SHOW_TEXT);
  let block: Element | null = null;
  for (let node = walker.nextNode() as Text | null; node; node = walker.nextNode() as Text | null) {
    const holder = node.parentElement?.closest('p, h1, h2, h3, h4, li, td, th, pre, blockquote') ?? root;
    if (block && holder !== block) found.text += '\n';
    block = holder;
    found.push({ node, from: found.text.length });
    found.text += node.data;
  }
  return found;
}

/** Wraps the stretches of a box's text that the other box does not say. */
function mark(held: { node: Text; from: number }[], spans: readonly Span[]): void {
  for (const { node, from } of held) {
    const to = from + node.data.length;
    const inside = spans.filter((span) => span.from < to && span.to > from).reverse();
    for (const span of inside) {
      const range = document.createRange();
      range.setStart(node, Math.max(span.from - from, 0));
      range.setEnd(node, Math.min(span.to - from, node.data.length));
      const marked = document.createElement('span');
      marked.className = 'vv-add';
      range.surroundContents(marked);
    }
  }
}

const made = (tag: string, className: string): HTMLElement => Object.assign(document.createElement(tag), { className });

/** The text of a box, in the typeface of the text. A picture with no words of its own says its path. */
function textOf(schema: Schema, blocks: readonly Block[]): HTMLElement {
  const text = made('div', 'vv-versions-text');
  if (blocks.length === 0) return text;
  const doc = docOf(schema, blocks);
  text.append(DOMSerializer.fromSchema(schema).serializeFragment(doc.content));
  const bare = text.querySelectorAll('.vv-media:empty');
  let next = 0;
  doc.forEach((node) => {
    const media = node.type.name === 'media' && !node.attrs['text'] ? bare[next++] : undefined;
    if (media) media.textContent = String(node.attrs['path']);
  });
  return text;
}

function boxOf(schema: Schema, box: VersionBox, screen: VersionScreen, choice: VersionChoice): { box: HTMLElement; text: HTMLElement } {
  const section = made('section', 'vv-versions-box');
  const head = made('div', 'vv-versions-head');
  const name = document.createElement('b');
  name.textContent = box.name;
  head.append(screen.icon(box.icon), name, ` ${box.when}`);
  const text = textOf(schema, box.blocks);
  const gone = box.blocks.length === 0 ? made('p', 'vv-versions-none') : null;
  if (gone) gone.textContent = box.none;
  section.append(head, gone ?? text, screen.button(screen.pick, false, () => screen.choose(choice)));
  return { box: section, text };
}

function pairOf(schema: Schema, place: VersionPlace, screen: VersionScreen): HTMLElement {
  const pair = made('div', 'vv-versions');
  const [first, second] = [boxOf(schema, place.boxes[0], screen, 'first'), boxOf(schema, place.boxes[1], screen, 'second')];
  const [a, b] = [textsOf(first.text), textsOf(second.text)];
  const [inA, inB] = differing(a.text, b.text);
  mark(a, inA);
  mark(b, inB);
  pair.append(first.box, second.box);
  return pair;
}

function actionsOf(screen: VersionScreen): HTMLElement {
  const row = made('div', 'vv-versions-acts');
  if (screen.both !== null) row.append(screen.button(screen.both, true, () => screen.choose('both')));
  row.append(screen.button(screen.later, true, () => screen.choose('later')));
  return row;
}

const widget = (at: number, key: string, draw: () => HTMLElement): Decoration =>
  Decoration.widget(at, () => {
    const element = draw();
    element.contentEditable = 'false';
    return element;
  }, { side: -1, key, stopEvent: () => true, ignoreSelection: true });

function decorations(doc: ProseNode, held: readonly Held[], screen: VersionScreen): DecorationSet {
  const found = held.flatMap(({ from, to, place }, at) => {
    const hidden: Decoration[] = [];
    doc.nodesBetween(from, to, (node, pos) => {
      if (pos >= from && pos < to) hidden.push(Decoration.node(pos, pos + node.nodeSize, { class: 'vv-versions-held' }));
      return false;
    });
    return [...hidden, widget(from, `pair-${at}-${from}`, () => pairOf(doc.type.schema, place, screen))];
  });
  const last = held.at(-1);
  if (last) found.push(widget(last.to, `acts-${last.to}`, () => actionsOf(screen)));
  return DecorationSet.create(doc, found);
}

/** Whether a change leaves every node she cannot see as it was. Its attributes may change: an identifier is no word of hers. */
function leavesHeld(transaction: Transaction, state: EditorState, held: readonly Held[]): boolean {
  return held.every(({ from, to }) => {
    if (from === to) return true;
    const [start, end] = [transaction.mapping.map(from, 1), transaction.mapping.map(to, -1)];
    const was = state.doc.slice(from, to);
    const now = transaction.doc.slice(start, end);
    if (now.openStart !== 0 || now.openEnd !== 0 || now.content.childCount !== was.content.childCount) return false;
    return Array.from({ length: was.content.childCount }, (_, at) => at)
      .every((at) => now.content.child(at).type === was.content.child(at).type && now.content.child(at).content.eq(was.content.child(at).content));
  });
}

function follow(transaction: Transaction, old: Shown | null): Shown | null {
  const set = transaction.getMeta(KEY) as Shown | null | undefined;
  if (set !== undefined) return set;
  if (!old || !transaction.docChanged) return old;
  const held = old.held.map((one) => ({ ...one, from: transaction.mapping.map(one.from, 1), to: Math.max(transaction.mapping.map(one.from, 1), transaction.mapping.map(one.to, -1)) }));
  return { ...old, held, set: old.set.map(transaction.mapping, transaction.doc) };
}

function plugin(): Plugin<Shown | null> {
  return new Plugin<Shown | null>({
    key: KEY,
    state: { init: () => null, apply: follow },
    filterTransaction: (transaction, state) => {
      const shown = KEY.getState(state);
      return !shown || !transaction.docChanged || transaction.getMeta(KEY) !== undefined || leavesHeld(transaction, state, shown.held);
    },
    props: {
      decorations: (state) => KEY.getState(state)?.set,
      attributes: (state): Record<string, string> => (KEY.getState(state) ? { class: 'vv-versions-open' } : {}),
    },
  });
}

export const TwoVersionsMarks = Extension.create({ name: 'twoVersionsMarks', addProseMirrorPlugins: () => [plugin()] });

/** Puts the boxes in their places. False, and nothing shown, when a place does not hold what its box says. */
export function showVersions(view: EditorView, places: readonly VersionPlace[], screen: VersionScreen): boolean {
  const { doc } = view.state;
  const held = places.map((place) => heldBy(doc, place));
  if (held.length === 0 || !held.every((one): one is Held => one !== null)) return false;
  const transaction = view.state.tr.setMeta(KEY, { held, screen, set: decorations(doc, held, screen) }).setMeta('addToHistory', false);
  const { from, to } = view.state.selection;
  const inside = held.find((one) => from < one.to && to > one.from);
  if (inside) transaction.setSelection(Selection.near(doc.resolve(inside.to), 1));
  view.dispatch(transaction);
  // The answers under the two, then the two: where all do not fit, the text is shown from the boxes.
  view.dom.querySelector('.vv-versions-acts')?.scrollIntoView({ block: 'nearest' });
  view.dom.querySelector('.vv-versions')?.scrollIntoView({ block: 'nearest' });
  return true;
}

export function hideVersions(view: EditorView): void {
  if (KEY.getState(view.state)) view.dispatch(view.state.tr.setMeta(KEY, null).setMeta('addToHistory', false));
}

export const versionsShown = (view: EditorView): boolean => Boolean(KEY.getState(view.state));
