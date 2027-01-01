import { es, fill } from '../../copy/es';
import type { EditAction, PasteOffer } from '../../engine/bindings';

/** The five actions every text has, always all of them and in this order (E81). */
export type TextAction = EditAction | 'lookUp' | 'spelling';

/** What the menu needs to know of the text it opens on. */
export interface TextState {
  /** Whether the text can be typed into now: a published part cannot. */
  readonly editable: boolean;
  /** Whether it takes pictures and files, as a text with blocks does and a field does not. */
  readonly blocks: boolean;
  /** The words selected, or '' when there are none. */
  readonly selected: string;
  /** The word under the pointer, or where the caret is. */
  readonly word: string | null;
  readonly offer: PasteOffer;
  /** Whether the tree underlines its misspellings; null when no tree is open. */
  readonly underlined: boolean | null;
}

/** One line of the menu. What cannot be used now is dimmed, never taken away. */
export interface TextRow {
  readonly action: TextAction;
  readonly label: string;
  readonly keys: string;
  readonly off: boolean;
}

const WORD = /[\p{L}\p{M}\p{N}]+(?:['’·-][\p{L}\p{M}\p{N}]+)*/gu;

/** A word of a text, with where it starts and ends. */
export interface PlacedWord {
  readonly word: string;
  readonly start: number;
  readonly end: number;
}

export function wordsIn(text: string): PlacedWord[] {
  return [...text.matchAll(WORD)].map(({ 0: word, index }) => ({ word, start: index, end: index + word.length }));
}

/** The word of a text that an offset is in or beside. */
export function wordAt(text: string, offset: number): PlacedWord | null {
  return wordsIn(text).find(({ start, end }) => start <= offset && offset <= end) ?? null;
}

/** The word to look up: the one selected, or the one under the pointer when nothing is. A phrase is not a word. */
export function lookUpWord({ selected, word }: Pick<TextState, 'selected' | 'word'>): string | null {
  const words = selected.trim();
  if (!words) return word;
  return wordAt(words, 0)?.word === words ? words : null;
}

/** The three groups of the menu that never change place, with a line between each two. */
export function textRows(state: TextState): readonly (readonly TextRow[])[] {
  const { keys, ...copy } = es.textMenu;
  const nothing = state.selected === '';
  const word = lookUpWord(state);
  const pastes = state.offer.words || (state.blocks && state.offer.files);
  return [
    [
      { action: 'cut', label: copy.cut, keys: keys.cut, off: nothing || !state.editable },
      { action: 'copy', label: copy.copy, keys: keys.copy, off: nothing },
      { action: 'paste', label: copy.paste, keys: keys.paste, off: !pastes || !state.editable },
    ],
    [{ action: 'lookUp', label: word ? fill(copy.lookUpWord, { word }) : copy.lookUp, keys: keys.lookUp, off: word === null }],
    [{
      action: 'spelling',
      label: state.underlined === false ? copy.showSpelling : copy.hideSpelling,
      keys: keys.spelling,
      off: state.underlined === null,
    }],
  ];
}

/** The shortcut a key press is, among those of the menu that macOS does not already give every text. */
export function textShortcut(event: KeyboardEvent): 'menu' | 'lookUp' | 'spelling' | null {
  if (event.repeat || event.isComposing) return null;
  if (event.key === 'ContextMenu' || (event.shiftKey && event.key === 'F10')) return 'menu';
  return event.metaKey ? withCommand(event) : null;
}

/** ⌃⌘D looks a word up; ⌥⌘; shows or hides the underlines. */
function withCommand(event: KeyboardEvent): 'lookUp' | 'spelling' | null {
  if (event.ctrlKey) return event.code === 'KeyD' && !event.altKey && !event.shiftKey ? 'lookUp' : null;
  return event.altKey && isSemicolon(event) ? 'spelling' : null;
}

/** «;» wherever the keyboard has it: on its own key in some, over the comma in the Spanish one. ⌥ changes what the key writes. */
function isSemicolon(event: KeyboardEvent): boolean {
  if (event.key === ';') return true;
  return event.shiftKey ? event.code === 'Comma' : event.code === 'Semicolon';
}
