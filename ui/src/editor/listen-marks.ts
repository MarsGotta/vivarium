import { Extension } from '@tiptap/core';
import type { Node as ProseNode } from '@tiptap/pm/model';
import { Plugin, PluginKey, type Transaction } from '@tiptap/pm/state';
import { Decoration, DecorationSet } from '@tiptap/pm/view';
import { textPosition } from '../engine/offsets';
import { BLOCK_ID, FIXED } from '../rules/blocks';

export interface Range {
  from: number;
  to: number;
}

export interface Sentence extends Range {
  blockId: string;
  text: string;
  fixed?: Range;
}

export interface ListenMarksState {
  selection: Range | null;
  sentence: Sentence | null;
  highlight: boolean;
}

interface ListenState extends ListenMarksState {
  sentences: readonly Sentence[];
  current: number;
}

export interface FixedListenMark extends Range {
  className: string;
}

export const LISTEN_KEY = new PluginKey<ListenState | null>('vivarium-listen');
const segmenter = typeof Intl.Segmenter === 'function'
  ? new Intl.Segmenter('es', { granularity: 'sentence' })
  : null;

export const ListenMarks = Extension.create<{ jump: (position: number, fixedOffset?: number) => void }>({
  name: 'listenMarks',
  addOptions() {
    return { jump: () => undefined };
  },
  addProseMirrorPlugins() {
    return [new Plugin<ListenState | null>({
      key: LISTEN_KEY,
      state: {
        init: () => null,
        apply: updateListenState,
      },
      props: {
        decorations: (state) => draw(state.doc, LISTEN_KEY.getState(state)),
        handleDOMEvents: {
          click: (view, event) => {
            if (!LISTEN_KEY.getState(view.state) || !view.dom.ownerDocument.getSelection()?.isCollapsed) return false;
            const click = view.posAtCoords({ left: event.clientX, top: event.clientY });
            if (!click) return false;
            const node = click.inside >= 0 ? view.state.doc.nodeAt(click.inside) : null;
            if (node?.type.name === FIXED) {
              const offset = fixedOffset(view.nodeDOM(click.inside), event);
              if (offset !== null) this.options.jump(click.inside, offset);
            } else {
              this.options.jump(click.pos);
            }
            return false;
          },
        },
      },
    })];
  },
});

function fixedOffset(node: Node | null, event: MouseEvent): number | null {
  const hit = document.caretRangeFromPoint(event.clientX, event.clientY);
  if (!node || !hit || !node.contains(hit.startContainer)) return null;
  const prefix = document.createRange();
  prefix.selectNodeContents(node);
  prefix.setEnd(hit.startContainer, hit.startOffset);
  return prefix.toString().length;
}

function mapRange(tr: Transaction, range: Range): Range {
  const from = tr.mapping.map(range.from, 1);
  return { from, to: Math.max(from, tr.mapping.map(range.to, -1)) };
}

function mapSentence(tr: Transaction, sentence: Sentence): Sentence {
  // At a collapsed cursor, later typing belongs to the replacement at this spot.
  const start = tr.mapping.mapResult(sentence.from, sentence.from === sentence.to ? -1 : 1);
  // When the spoken beginning was removed, keep the cursor at the start of its replacement.
  const from = start.deleted ? tr.mapping.map(sentence.from, -1) : start.pos;
  return { ...sentence, from, to: Math.max(from, tr.mapping.map(sentence.to, -1)) };
}

function updateListenState(tr: Transaction, old: ListenState | null): ListenState | null {
  let marks = tr.getMeta(LISTEN_KEY) as ListenMarksState | null | undefined;
  if (marks === undefined) {
    if (!old || !tr.docChanged) return old;
    marks = {
      ...old,
      selection: old.selection && mapRange(tr, old.selection),
      sentence: old.sentence && mapSentence(tr, old.sentence),
    };
  }
  if (!marks) return null;
  const sentences = old && !tr.docChanged && marks.selection === old.selection
    ? old.sentences
    : sentencesOf(tr.doc, marks.selection);
  return { ...marks, sentences, current: matchingSentence(sentences, marks.sentence) };
}

function matchingSentence(sentences: readonly Sentence[], spoken: Sentence | null): number {
  return spoken ? sentences.findIndex((sentence) => isSameSentence(sentence, spoken)) : -1;
}

function isSameSentence(first: Sentence, second: Sentence): boolean {
  return first.blockId === second.blockId && sameRange(first, second) && first.text === second.text
    && (first.fixed && second.fixed ? sameRange(first.fixed, second.fixed) : first.fixed === second.fixed);
}

export function hasListenText(doc: ProseNode): boolean {
  for (let index = 0; index < doc.childCount; index += 1) {
    const node = doc.child(index);
    const text = isReadableFixed(node) ? fixedText(node) : node.textContent;
    if (text.trim()) return true;
  }
  return false;
}

/** Split what the editor displays, preserving its UTF-16 offsets through inline formatting. */
export function sentencesOf(doc: ProseNode, selection: Range | null): Sentence[] {
  const sentences: Sentence[] = [];
  doc.forEach((node, pos) => {
    const fixed = isReadableFixed(node);
    if (!node.isTextblock && !fixed) return;
    const bounds = blockBounds(node, pos, fixed);
    const range = selection ? intersect(bounds, selection) : bounds;
    if (range.from >= range.to || (fixed && !sameRange(bounds, range))) return;
    const text = fixed ? fixedText(node) : node.textContent.slice(range.from - bounds.from, range.to - bounds.from);
    sentences.push(...segment(text, range, fixed, String(node.attrs[BLOCK_ID])));
  });
  return sentences;
}

function blockBounds(node: ProseNode, pos: number, fixed: boolean): Range {
  return fixed
    ? { from: pos, to: pos + node.nodeSize }
    : { from: textPosition(pos, 0), to: textPosition(pos, node.content.size) };
}

function intersect(first: Range, second: Range): Range {
  return { from: Math.max(first.from, second.from), to: Math.min(first.to, second.to) };
}

function sameRange(first: Range, second: Range): boolean {
  return first.from === second.from && first.to === second.to;
}

function isReadableFixed(node: ProseNode): boolean {
  return node.type.name === FIXED && node.attrs['rule'] !== true;
}

function fixedText(node: ProseNode): string {
  return String(node.attrs['text'] ?? '');
}

function segment(text: string, range: Range, fixed: boolean, blockId: string): Sentence[] {
  const sentences: Sentence[] = [];
  for (const { segment: part, index } of sentenceSegments(text)) {
    const spoken = part.trim();
    if (!spoken) continue;
    const from = index + part.length - part.trimStart().length;
    const to = from + spoken.length;
    sentences.push(fixed
      ? { ...range, blockId, text: spoken, fixed: { from, to } }
      : { from: range.from + from, to: range.from + to, blockId, text: spoken });
  }
  return sentences;
}

function sentenceSegments(text: string): Iterable<{ segment: string; index: number }> {
  if (segmenter) return segmenter.segment(text);
  // Older WebKit versions can still follow sentence punctuation and keep UTF-16 offsets.
  return Array.from(text.matchAll(/.+?(?:[.!?…]+[»”"'’)\]]*(?=\s|$)|$)/gsu),
    (match) => ({ segment: match[0], index: match.index }));
}

function draw(doc: ProseNode, state: ListenState | null | undefined): DecorationSet {
  const current = state?.sentences[state.current];
  if (!state?.highlight || !current) return DecorationSet.empty;
  const decorations: Decoration[] = [];
  const start = state.selection?.from ?? 0;
  doc.nodesBetween(start, current.to, (node, pos) => {
    if (isReadableFixed(node)) decorations.push(drawFixed(node, pos, current));
    else if (node.isTextblock) drawProse(decorations, pos, node.content.size, { start, current });
    return false;
  });
  return DecorationSet.create(doc, decorations);
}

function drawFixed(node: ProseNode, pos: number, current: Sentence): Decoration {
  const fixed = current.from === pos ? current.fixed : undefined;
  const pastEnd = fixed?.from ?? (pos < current.from ? fixedText(node).length : 0);
  const listen: FixedListenMark[] = [{ from: 0, to: pastEnd, className: 'vv-read-done' }];
  if (fixed) listen.push({ ...fixed, className: 'vv-reading' });
  return Decoration.node(pos, pos + node.nodeSize, {}, { listen });
}

function drawProse(decorations: Decoration[], pos: number, size: number, { start, current }: { start: number; current: Sentence }): void {
  const from = Math.max(start, textPosition(pos, 0));
  const end = textPosition(pos, size);
  const past = Math.min(end, current.from);
  const to = Math.min(end, current.to);
  if (past > from) decorations.push(Decoration.inline(from, past, { class: 'vv-read-done' }));
  if (to > Math.max(from, past)) decorations.push(Decoration.inline(Math.max(from, past), to, { class: 'vv-reading' }));
}
