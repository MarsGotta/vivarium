import { Extension } from '@tiptap/core';
import type { Node as ProseNode } from '@tiptap/pm/model';
import { type EditorState, Plugin, PluginKey, type Transaction } from '@tiptap/pm/state';
import { Decoration, DecorationSet, type EditorProps, type EditorView } from '@tiptap/pm/view';
import type { SpellingParagraph, SpellingRange } from '../engine/bindings';
import { textPosition } from '../engine/offsets';
import { BLOCK_ID, PARAGRAPH } from '../rules/writing/blocks';
import { HEADING } from '../rules/writing/rich';
import { MENTION_KEY } from './mention-marks';
import { onceWhole } from './half-written';

interface Marks {
  decorations: DecorationSet;
  count: number;
}

export interface PositionedParagraph extends SpellingParagraph {
  position: number;
  size: number;
}

interface Draw {
  whole: boolean;
  paragraphs: readonly PositionedParagraph[];
  ranges: ReadonlyMap<string, SpellingRange[]>;
}

const EMPTY: Marks = { decorations: DecorationSet.empty, count: 0 };
export const SPELLING_KEY = new PluginKey<Marks>('vivarium-spelling');

export interface SpellingTarget {
  word: string;
  top: number;
  left: number;
  /** Where the marked word sits in the editor's document, to replace it. */
  from: number;
  to: number;
}

export const SpellingMarks = Extension.create<{
  /** Opens the phone's menu of a marked word; none on the Mac, where the menu of the text takes the word itself. */
  open: ((target: SpellingTarget) => void) | null;
  /** A touch screen has no right click: pressing a marked word opens the menu as well. The desktop leaves it off. */
  tap?: boolean;
}>({
  name: 'spellingMarks',
  addProseMirrorPlugins() {
    const { open, tap } = this.options;
    return [
      new Plugin({
        key: SPELLING_KEY,
        state: {
          init: () => EMPTY,
          apply: updateMarks,
        },
        props: {
          decorations: onceWhole((state) => SPELLING_KEY.getState(state)?.decorations),
          ...(open ? opening(open, tap ?? false) : {}),
        },
      }),
    ];
  },
});

/** What opens the phone's menu of a marked word: a press on it, or the keyboard with the caret in it. */
function opening(open: (target: SpellingTarget) => void, tap: boolean): EditorProps {
  return {
    handleDOMEvents: {
      contextmenu: (view, event) => openFromMark(view, event, open),
      ...(tap ? { click: (view: EditorView, event: MouseEvent) => openFromMark(view, event, open) } : {}),
    },
    handleKeyDown: (view, event) => openAtCaret(view, event, open),
  };
}

function openFromMark(view: EditorView, event: MouseEvent, open: (target: SpellingTarget) => void): boolean {
  const mark = event.target instanceof Element ? event.target.closest<HTMLElement>('[data-spelling]') : null;
  const word = mark?.dataset['spelling'];
  if (!view.editable || !word || !mark) return false;
  event.preventDefault();
  const { left, bottom } = mark.getBoundingClientRect();
  const from = view.posAtDOM(mark, 0);
  open({ word, left, top: bottom, from, to: from + word.length });
  return true;
}

function openAtCaret(view: EditorView, event: KeyboardEvent, open: (target: SpellingTarget) => void): boolean {
  if (!view.editable || !(event.key === 'ContextMenu' || (event.shiftKey && event.key === 'F10'))) return false;
  const { from, to } = view.state.selection;
  const mark = SPELLING_KEY.getState(view.state)?.decorations.find(from, to)[0];
  const word: unknown = mark?.spec['word'];
  if (!mark || typeof word !== 'string') return false;
  const { left, bottom } = view.coordsAtPos(mark.from);
  open({ word, left, top: bottom, from: mark.from, to: mark.to });
  return true;
}

function updateMarks(tr: Transaction, old: Marks, state: EditorState): Marks {
  const draw = tr.getMeta(SPELLING_KEY) as Draw | undefined;
  if (draw) return drawMarks(tr.doc, draw.whole ? EMPTY : old, draw, MENTION_KEY.getState(state));
  const mentions = tr.getMeta(MENTION_KEY) as DecorationSet | undefined;
  if (mentions && mentions !== DecorationSet.empty && old.count) return removeCovered(old, mentions);
  if (!tr.mapping.maps.length) return old;
  let count = old.count;
  const mapped = old.decorations.map(tr.mapping, tr.doc, { onRemove: () => count-- });
  const changed = tr.changedRange();
  if (!changed) return { decorations: mapped, count };
  const stale = mapped.find(changed.from, changed.to).filter(({ from, to, spec }) =>
    !tr.doc.resolve(from).sameParent(tr.doc.resolve(to)) || tr.doc.textBetween(from, to) !== spec['word']);
  return { decorations: mapped.remove(stale), count: count - stale.length };
}

// A root can gain a mention while previously checked spelling ranges are still on screen.
function removeCovered(old: Marks, mentions: DecorationSet): Marks {
  const covered = old.decorations.find().filter(({ from, to }) => overlapsMention(mentions, from, to));
  return covered.length ? { decorations: old.decorations.remove(covered), count: old.count - covered.length } : old;
}

function overlapsMention(mentions: DecorationSet | undefined, from: number, to: number): boolean {
  return mentions?.find(from, to).some((mark) => mark.from < to && from < mark.to) ?? false;
}

function drawMarks(doc: ProseNode, old: Marks, draw: Draw, mentions: DecorationSet | undefined): Marks {
  const add: Decoration[] = [];
  const remove: Decoration[] = [];
  for (const { id, position, size } of draw.paragraphs) {
    remove.push(...old.decorations.find(position + 1, position + size - 1));
    for (const { start, end, word } of draw.ranges.get(id) ?? []) {
      const from = textPosition(position, start);
      const to = textPosition(position, end);
      if (!overlapsMention(mentions, from, to)) {
        add.push(Decoration.inline(from, to, { class: 'vv-spell', 'data-spelling': word }, { word }));
      }
    }
  }
  return { decorations: old.decorations.remove(remove).add(doc, add), count: old.count + add.length - remove.length };
}

/** Every mark the check draws now, in the order of the text, with where each one sits: what a list of the misspellings needs. */
export function spellingTargets(view: EditorView): SpellingTarget[] {
  const marks = SPELLING_KEY.getState(view.state)?.decorations.find() ?? [];
  return marks
    .flatMap(({ from, to, spec }) => (typeof spec['word'] === 'string' ? [{ from, to, word: spec['word'] }] : []))
    .sort((a, b) => a.from - b.from)
    .map(({ from, to, word }) => {
      const { left, bottom } = view.coordsAtPos(from);
      return { word, left, top: bottom, from, to };
    });
}

/** Whether a node holds text the author writes: a paragraph or a heading, at the top of the document or inside a list item, a quote or a table cell. Code is not prose. */
function isProse(node: ProseNode): boolean {
  return node.type.name === PARAGRAPH || node.type.name === HEADING;
}

/**
 * What the check calls a stretch of text: the block's own id, or, inside a list item, a quote or a table cell, the id of the block
 * it is in and its place in the document at the moment of the check, which no two stretches share.
 */
function proseId(node: ProseNode, position: number): string {
  const id: unknown = node.attrs[BLOCK_ID];
  return typeof id === 'string' ? id : `nested@${position}`;
}

/** Tracks edited paragraphs by position. Text is read only after the spelling debounce.
 * Interrupted checks leave their paragraphs pending for the next check. */
export class SpellingChanges {
  private whole = true;
  private dirty = DecorationSet.empty;

  edited(tr: Transaction): void {
    if (this.whole) return;
    this.dirty = this.dirty.map(tr.mapping, tr.doc);
    const changed = new Map<number, Decoration>();
    tr.mapping.maps.forEach((step, index) => {
      const after = tr.mapping.slice(index + 1);
      step.forEach((_oldStart, _oldEnd, from, to) => {
        tr.doc.nodesBetween(after.map(from, -1), Math.min(after.map(to) + 1, tr.doc.content.size), (node, pos) => {
          if (isProse(node) && !this.dirty.find(pos, pos).some(({ from }) => from === pos)) {
            changed.set(pos, Decoration.node(pos, pos + node.nodeSize, {}));
          }
          // A list, a quote or a table holds the text one level further in.
          return !node.isTextblock;
        });
      });
    });
    this.dirty = this.dirty.add(tr.doc, [...changed.values()]);
  }

  collect(doc: ProseNode, whole: boolean): { whole: boolean; paragraphs: PositionedParagraph[] } {
    this.whole ||= whole;
    const paragraphs: PositionedParagraph[] = [];
    const add = (node: ProseNode, position: number): void => {
      if (isProse(node)) paragraphs.push({ id: proseId(node, position), position, size: node.nodeSize, text: node.textContent });
    };
    if (this.whole) doc.descendants((node, position) => {
      add(node, position);
      return !node.isTextblock;
    });
    else for (const { from } of this.dirty.find()) {
      const node = doc.nodeAt(from);
      if (node) add(node, from);
    }
    return { whole: this.whole, paragraphs };
  }

  reset(whole = true): void {
    this.whole = whole;
    this.dirty = DecorationSet.empty;
  }
}
