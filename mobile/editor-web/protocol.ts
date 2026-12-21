// The messages between the React Native screen and the desktop's editor running in a WebView. Both sides import this file, so
// the two ends of the bridge cannot drift. Everything that crosses is the engine's own payload: `Block[]` goes in and
// `BlockEdit[]` comes out, exactly as the desktop's `open_branch` and `save_branch` carry them. The WebView never sees or makes
// Markdown: the engine composes it (`compose_markdown` in the bridge), which is what keeps the author's bytes.
import type { Block, BlockEdit, CommentCard, DraftCursor, CommentEditState, CommentPlacement, CommentRange, MentionMark, MentionParagraph, NormSlip, SpellingParagraph, SpellingResult, TextSettings } from '../../ui/src/engine/bindings';
import type { SpellingTarget } from '../../ui/src/editor/spelling-marks';

export type { SpellingTarget };

export type Scheme = 'light' | 'dark';

/** What the screen sends to the editor. */
export type ToEditor =
  /** Shows a part: the blocks the engine sent for it. Neither an edit nor an undo step. */
  | { type: 'load'; blocks: Block[]; verse: boolean }
  /** Asks for the blocks as they stand now; answered with `edits` carrying the same `request`. */
  | { type: 'request'; request: number }
  /** The engine saved these edits: the editor now knows the blocks they name. */
  | { type: 'acknowledge'; edits: BlockEdit[] }
  | { type: 'scheme'; scheme: Scheme }
  /** How her text looks, as Ajustes keeps it: the font and the size (the desktop's `TextSettings`). */
  | { type: 'text'; text: TextSettings }
  | { type: 'focus' }
  /** Takes the keyboard where the caret is, without moving it: what dictating needs. */
  | { type: 'focusCaret' }
  /** A part whose text is locked (approved, scheduled or published) is read, not typed in, until the author unlocks it. */
  | { type: 'editable'; editable: boolean }
  | { type: 'bold' }
  | { type: 'italic' }
  /** Text from the system's dictation or the toolbar, put where the caret is. */
  | { type: 'insert'; text: string }
  /** For tests only: types `text` at the end of the block `index`, as one step of the author's own typing. */
  | { type: 'typeAtEnd'; index: number; text: string }
  /** For tests only: selects the characters `from` to `to` of the text of the block `index`, as her finger would. */
  | { type: 'selectText'; index: number; from: number; to: number }
  /** The review's comments, drawn over their words as leaves; `active` is the one the sheet is on. Not an edit. */
  | { type: 'comments'; cards: CommentCard[]; active: string | null }
  /** Marks one comment as the active one (or none) and brings it into view. */
  | { type: 'activate'; id: string | null; reveal: boolean }
  /** The engine accepted a proposal over `ranges`: the editor makes the same one change, as one step the author can undo. */
  | { type: 'applyComment'; blocks: Block[]; ranges: CommentRange[]; before: string; after: string }
  /** Where the names of the roots are in the blocks the page sent with `mentionBlocks`. */
  | { type: 'mentions'; marks: MentionMark[] }
  /** The check's slips, drawn as underlines; `current` is the one «Uno a uno» is on. */
  | { type: 'norm'; slips: NormSlip[]; current: number | null }
  /** The engine fixed these slips in the file: the editor makes the same change as one undo step. */
  | { type: 'applyNorm'; slips: NormSlip[] }
  | { type: 'unknownNames'; words: string[] }
  /** «Ir a la falta»: brings the nth marked word into view and opens its menu. */
  | { type: 'spellGo'; index: number }
  /** A question the screen asks of the page's state; answered with `answer` carrying the same `request`. */
  | { type: 'ask'; request: number; question: Question };

/** What the screen asks of the editor. */
export type Question =
  /** What is selected, for a comment on it, and the text of the blocks to look for mentions in. */
  | { kind: 'selection' }
  | { kind: 'mentionBlocks' }
  | { kind: 'normChange'; slip: NormSlip }
  | { kind: 'normPlacements'; slips: NormSlip[] }
  | { kind: 'review' }
  /** The paragraphs of the text the spelling check has not seen (all of them when `whole`), as the desktop's store collects them. */
  | { kind: 'spellParagraphs'; whole: boolean }
  /** The check's answer for the paragraphs of `token`: the page draws the underlines and says how many and which words. */
  | { kind: 'spellShow'; token: number; whole: boolean; results: SpellingResult[] }
  /** The author chose a suggestion: the page puts it in place of the marked word, as one step she can undo. */
  | { kind: 'spellReplace'; target: SpellingTarget; text: string }
  /** Where each marked word sits, in the order of the text. */
  | { kind: 'spellTargets' }
  /** Where a draft would go: the caret, as the desktop's draft request takes it. */
  | { kind: 'draftCursor' };

/** What the page answers. */
export type Answer =
  | { kind: 'selection'; selection: { ranges: CommentRange[]; quote: string } | null }
  | { kind: 'mentionBlocks'; blocks: MentionParagraph[] }
  | { kind: 'normChange'; change: { before: string; after: string } | null }
  | { kind: 'normPlacements'; placements: CommentPlacement[] }
  | { kind: 'review'; review: CommentEditState; paragraphs: number }
  | { kind: 'spellParagraphs'; token: number; whole: boolean; paragraphs: SpellingParagraph[] }
  | { kind: 'spellShow'; /** False when the text moved on since the paragraphs were collected: nothing was drawn. */ drawn: boolean; count: number; words: string[] }
  | { kind: 'spellReplace'; done: boolean }
  | { kind: 'spellTargets'; targets: SpellingTarget[] }
  | { kind: 'draftCursor'; cursor: DraftCursor | null };

/** What the editor sends to the screen. */
export type FromEditor =
  | { type: 'ready' }
  | { type: 'loaded'; blocks: number }
  /** The author changed the text; `typed` counts her own edits so far. The blocks follow when she pauses. */
  | { type: 'edit'; typed: number }
  /** The blocks as they stand, after a pause in typing (`request` is null) or when asked for. */
  | { type: 'edits'; request: number | null; edits: BlockEdit[]; typed: number; review: CommentEditState }
  | { type: 'focus'; focused: boolean }
  /** The answer to a question of the screen. */
  | { type: 'answer'; request: number; answer: Answer }
  /** The author pressed a leaf: the comment it belongs to. */
  | { type: 'leaf'; id: string }
  /** The text changed (or was loaded, `whole`): the marks of the spelling check may be out of date. */
  | { type: 'spellEdited'; whole: boolean }
  /** The author pressed a marked word: where it is, for its menu. */
  | { type: 'spellMenu'; target: SpellingTarget }
  | { type: 'error'; message: string };
