import type { Node as ProseNode } from '@tiptap/pm/model';
import { TextSelection } from '@tiptap/pm/state';
import type { EditorView } from '@tiptap/pm/view';
import { wordAt } from '../rules/language/text-menu';
import { SPELLING_KEY, type SpellingTarget } from './spelling-marks';

/** Where the right button was pressed: the element and the point of the window. */
export interface PointedAt {
  readonly element: Element;
  readonly left: number;
  readonly top: number;
}

/** Where the menu opens: its corner, and the line it stays above when there is no room below. */
export interface MenuPoint {
  readonly left: number;
  readonly top: number;
  readonly above: number;
}

/** What the text of an editor has where the menu was asked for. */
export interface TextAt {
  readonly point: MenuPoint;
  readonly selected: string;
  readonly word: string | null;
  /** The misspelling there, when the text can be typed into. */
  readonly spelled: SpellingTarget | null;
  /** The mark of a root's name there. */
  readonly mention: HTMLElement | null;
}

/**
 * Reads the text at the pointer, or at the caret when the keyboard asks. A press outside what is selected moves the caret there, as
 * a click does, so that «Pegar» puts the words where she pressed; one inside the selection leaves it as it is.
 */
export function textAt(view: EditorView, at: PointedAt | null): TextAt {
  const position = at ? pointed(view, at) : view.state.selection.head;
  if (at) settleCaret(view, position);
  const { doc, selection } = view.state;
  const mention = markAt(view, at, position, '[data-mention]');
  const spelled = view.editable ? spelledAt(view, at, position) : null;
  return {
    point: pointOf(view, at, position, mention ?? markAt(view, at, position, '[data-spelling]')),
    selected: doc.textBetween(selection.from, selection.to, ' '),
    word: wordOf(view, at, position),
    spelled,
    mention,
  };
}

/** Whether the point of the window is known: a press made by a program may say none. */
const hasPoint = ({ left, top }: PointedAt): boolean => left !== 0 || top !== 0;

function pointed(view: EditorView, at: PointedAt): number {
  const hit = hasPoint(at) ? view.posAtCoords(at)?.pos : undefined;
  if (hit !== undefined) return hit;
  return at.element !== view.dom && view.dom.contains(at.element) ? view.posAtDOM(at.element, 0) : view.state.selection.head;
}

function settleCaret(view: EditorView, position: number): void {
  const { doc, selection, tr } = view.state;
  const inside = !selection.empty && selection.from <= position && position <= selection.to;
  if (!inside) view.dispatch(tr.setSelection(TextSelection.near(doc.resolve(position))));
}

function markAt(view: EditorView, at: PointedAt | null, position: number, selector: string): HTMLElement | null {
  if (at) return at.element.closest<HTMLElement>(selector);
  const { node } = view.domAtPos(position);
  return (node instanceof Element ? node : node.parentElement)?.closest<HTMLElement>(selector) ?? null;
}

function spelledAt(view: EditorView, at: PointedAt | null, position: number): SpellingTarget | null {
  const near = at ? markAt(view, at, position, '[data-spelling]') : null;
  if (at && !near) return null;
  const from = near ? view.posAtDOM(near, 0) : position;
  const mark = SPELLING_KEY.getState(view.state)?.decorations.find(from, near ? from + 1 : from)[0];
  const word: unknown = mark?.spec['word'];
  if (!mark || typeof word !== 'string') return null;
  const { left, bottom } = view.coordsAtPos(mark.from);
  return { word, left, top: bottom, from: mark.from, to: mark.to };
}

/** The word there; with a pointer, only when the pointer is over it and not beside the line. */
function wordOf(view: EditorView, at: PointedAt | null, position: number): string | null {
  const found = wordAround(view.state.doc, position);
  if (!found) return null;
  if (at && hasPoint(at) && !covers(view, found, at)) return null;
  return found.word;
}

function wordAround(doc: ProseNode, position: number): { word: string; from: number; to: number } | null {
  const place = doc.resolve(position);
  if (!place.parent.isTextblock) return null;
  // Every leaf counts one place, as it does in the document, so an offset of the text is an offset of the block.
  const text = place.parent.textBetween(0, place.parent.content.size, undefined, '\ufffc');
  const found = wordAt(text, place.parentOffset);
  return found && { word: found.word, from: place.start() + found.start, to: place.start() + found.end };
}

function covers(view: EditorView, { from, to }: { from: number; to: number }, { left, top }: PointedAt): boolean {
  const start = view.coordsAtPos(from, 1);
  const end = view.coordsAtPos(to, -1);
  // A word cut in two lines is under the pointer in either of them.
  if (end.top > start.bottom) return top >= start.top && top <= end.bottom;
  return left >= start.left && left <= end.right && top >= start.top && top <= start.bottom;
}

/** The air between a word and the menu under it. */
const AIR = 6;

/** Under the marked word, or where the pointer is; at the caret for the keyboard. */
function pointOf(view: EditorView, at: PointedAt | null, position: number, mark: HTMLElement | null): MenuPoint {
  const boxes = mark ? [...mark.getClientRects()] : [];
  const box = boxes.find(({ top, bottom }) => at !== null && at.top >= top && at.top <= bottom) ?? boxes[0];
  if (box) return under(box);
  if (at && hasPoint(at)) return { left: at.left, top: at.top, above: at.top };
  return under(view.coordsAtPos(position));
}

const under = ({ left, top, bottom }: { left: number; top: number; bottom: number }): MenuPoint =>
  ({ left, top: bottom + AIR, above: top - AIR });
