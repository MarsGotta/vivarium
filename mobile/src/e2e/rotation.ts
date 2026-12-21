// What the rotation's proof compares, kept apart from the run so Jest can read it: everything she wrote and chose must be the same
// after a turn, and only the window, and with it the layout, may change.
import type { SaveState } from '../model/part';

/** What the screen holds of her writing at one moment: the editor's blocks as JSON, how many edits she made, what is selected
 * (as JSON, or null), whether the screen calls it saved, the window's size and the shell it gives. */
export interface Held {
  readonly edits: string;
  readonly typed: number;
  readonly selection: string | null;
  readonly state: SaveState;
  readonly window: { readonly width: number; readonly height: number };
  readonly shell?: string;
}

/** Whether a turn kept her text, its count of edits, her selection and the unsaved state exactly. */
export function sameHeld(before: Held, after: Held): boolean {
  return before.edits === after.edits && before.typed === after.typed && before.selection === after.selection && before.state === after.state;
}

/** How many times `word` stands in `text`, without overlaps. */
export function occurrences(text: string, word: string): number {
  if (word === '') return 0;
  let count = 0;
  for (let at = text.indexOf(word); at >= 0; at = text.indexOf(word, at + word.length)) count += 1;
  return count;
}

/** Whether every word she typed stands in the saved text exactly once. */
export function typedOnce(saved: string, typed: readonly string[]): boolean {
  return typed.every((word) => occurrences(saved, word) === 1);
}
