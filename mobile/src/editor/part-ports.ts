// The open part as whatever reads or changes it from beside the text sees it: the review, the team, what is published of it and
// what is added to a root. They let what she typed be saved first and then work over the revision of the saved text.
import type { RefObject } from 'react';
import type { Space } from 'vivarium-bridge';
import type { CommentRange, ReviewReading } from '@engine/bindings';

import type { SaveState } from '../space/part';
import type { EditorHandle } from './EditorView';

/** What `Space.open` returns: the bridge's handle on an open author space. */
type SpaceHandle = ReturnType<typeof Space.open>;

/** What is asked of the part's saver from beside the text. */
export interface SavedText {
  readonly state: SaveState;
  /** The file changed on disk since it was read: nothing is saved until the author chooses. */
  readonly changedOutside: boolean;
  /** A token for the bytes the file holds. */
  readonly revision: string;
  flush(): Promise<void>;
  /** The file was written by something else than a save of what she typed. */
  written(revision: string, readingMinutes?: number | null): void;
}

export interface ReviewPorts {
  readonly space: SpaceHandle | null;
  readonly work: string;
  readonly part: string;
  readonly editor: RefObject<EditorHandle | null>;
  readonly saver: RefObject<SavedText | null>;
  /** The part's file was written outside a save (marked published, or the Mac's change came): what waits is saved and the screen reads it again. */
  readonly reread: () => void | Promise<void>;
  /** The words the spelling check marks now: a repeated unknown name counts as one the check found. */
  readonly flagged?: () => readonly string[];
  /** The readings the work's kit offers, which name the comments. */
  readonly readings?: readonly ReviewReading[];
}

/** The text she saved, settled: what she typed is saved first, and nothing is read or changed while she has a choice to make. */
export async function settled(saver: RefObject<SavedText | null>): Promise<string | null> {
  const current = saver.current;
  if (!current) return null;
  await current.flush();
  return current.state === 'unsaved' || current.changedOutside ? null : current.revision;
}

/** Words of the text she asks about or notes something on: what they say, where they are, and the text they were in, as its revision. */
export interface Quoted {
  readonly quote: string;
  readonly ranges: CommentRange[];
  readonly revision: string;
}

/** The words she has selected, in the text as it is saved by then. Of a text that could not be saved they have no revision, and neither
 * the chat nor a note takes them. */
export async function quotedWords({ editor, saver }: Pick<ReviewPorts, 'editor' | 'saver'>): Promise<Quoted | null> {
  const revision = await settled(saver);
  const answer = await editor.current?.ask({ kind: 'selection' });
  return answer?.selection ? { quote: answer.selection.quote, ranges: answer.selection.ranges, revision: revision ?? '' } : null;
}
