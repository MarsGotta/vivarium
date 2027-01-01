// The five tools under the text, and what each can do now: Insertar puts a block or a root's name where the caret is, Comentar opens the comments
// (a note on the selection when there is one), Dictar gives the text the keyboard's own dictation, IA opens the chat with the Mac's team, and Revisar
// opens the review. A locked part is read, not typed in, so the tools that write wait until the author unlocks it.
export type ToolId = 'insert' | 'comment' | 'dictate' | 'ai' | 'review';

export type ToolState = 'ready' | 'dimmed';

export interface ToolbarInput {
  /** The part is approved, scheduled or published and not unlocked. */
  readonly locked: boolean;
  /** The part is open and the engine has read it. */
  readonly open: boolean;
}

export function toolStates(input: ToolbarInput): Record<ToolId, ToolState> {
  const writing: ToolState = input.open && !input.locked ? 'ready' : 'dimmed';
  return {
    insert: writing,
    comment: input.open ? 'ready' : 'dimmed',
    dictate: writing,
    ai: input.open ? 'ready' : 'dimmed',
    review: input.open ? 'ready' : 'dimmed',
  };
}
