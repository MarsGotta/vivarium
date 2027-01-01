// The messages between the React Native screen and the desktop's editor running in a WebView. Both sides import this file, so
// the two ends of the bridge cannot drift. Everything that crosses is the engine's own payload: `Block[]` goes in and
// `BlockEdit[]` comes out, exactly as the desktop's `open_branch` and `save_branch` carry them. The WebView never sees or makes
// Markdown: the engine composes it (`compose_markdown` in the bridge), which is what keeps the author's bytes.
import type { Block, BlockEdit, CommentCard, DraftCursor, CommentEditState, CommentPlacement, CommentRange, MentionMark, MentionParagraph, NormSlip, SpellingParagraph, SpellingResult, TextSettings } from '../../ui/src/engine/bindings';
import type { InsertId } from '../../ui/src/rules/writing/insert';
import type { SpellingTarget } from '../../ui/src/editor/spelling-marks';
import type { PassagePiece } from '../../ui/src/rules/writing/passage';
import type { VersionPlace } from '../../ui/src/rules/writing/two-versions';
import type { VersionChoice, VersionWords } from './versions';

export type { PassagePiece, SpellingTarget };

/** A marked word with the checker's own guess for it. */
export interface SpelledWord {
  readonly target: SpellingTarget;
  readonly correction: string;
}

export type Scheme = 'light' | 'dark';

/** The words of a result of the search: the sentence, its matches and, when the engine said it, the block it was in. */
export interface FoundMark {
  readonly text: string;
  readonly matches: readonly { readonly start: number; readonly end: number }[];
  readonly block: { readonly index: number; readonly offset: number } | null;
}

/** A block she is holding, and whether it goes out when the work is published. */
export interface HeldBlock {
  readonly index: number;
  readonly words: string;
  /** She marked it «Solo para mí», it goes out, or its species keeps it; null where it has no say (a picture, a chart). */
  readonly release: 'onlyMe' | 'out' | 'kept' | null;
}

/** One place of a note that is written in: its whole text, or one message of a kept conversation. */
export interface NotePlace {
  /** Who speaks; null in a note of her own. */
  readonly speaker: string | null;
  readonly mine: boolean;
  readonly proposal: boolean;
  /** The number its first block has among those of the file, as a result of the search counts them. */
  readonly first: number;
  /** The blocks of the file, and the ones to show. */
  readonly base: readonly Block[];
  readonly held: readonly Block[];
}

export interface NoteShown {
  readonly title: string;
  readonly places: readonly NotePlace[];
  readonly labels: { readonly title: string; readonly text: string; readonly placeholder: string; readonly question: string; readonly answer: string };
  /** Words with no title of their own, as the free text of a root: the page draws no title field. */
  readonly bare?: boolean;
  /** A note with nothing in it starts in its title. */
  readonly startTitle: boolean;
  /** How much larger than usual the system draws text (Dynamic Type). */
  readonly scale: number;
}

/** What the page says under the title when her words are not in the file. */
export interface NoteFailure {
  readonly text: string;
  readonly retry: string;
}

/** What the screen sends to the editor. */
export type ToEditor =
  /**
   * Shows a part: the blocks the engine sent for it or, with `over`, hers that no file has yet, `over` being what the engine holds.
   * Neither an edit nor an undo step. Each text the page is given has a number, `text`, which its answers carry.
   */
  | { type: 'load'; text: number; blocks: Block[]; verse: boolean; over?: Block[] }
  /** The engine read the part again and names its blocks anew: the page takes the names and keeps its text. */
  | { type: 'renumber'; blocks: Block[] }
  /** Shows a note in place of everything; the messages below about words go to the place she last wrote in. */
  | { type: 'note'; note: NoteShown }
  | { type: 'failed'; failure: NoteFailure | null }
  /** The bulleted list on the selection, or out of it. */
  | { type: 'list' }
  /** The same text as it came from outside: only what differs changes, the caret stays where it is and what is new is marked. */
  | { type: 'follow'; text: number; blocks: Block[] }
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
  /** What the text is to its work: a part says which blocks are not published, and its species what a hyphen does. */
  | { type: 'release'; part: boolean; textOnly: boolean; dash: boolean }
  /** What she chose in the menu of a block she held. */
  | { type: 'blockAct'; act: 'release' | 'remove'; index: number }
  /** «Insertar»: the block chosen, on a line of its own where the caret is. */
  | { type: 'block'; id: InsertId }
  /** «Citar en …»: words of the material with their source under them, where the caret is. */
  | { type: 'quote'; words: string; source: string; href: string }
  /** Films the part links that are not on this device: their place says so. */
  | { type: 'elsewhere'; names: string[]; words: string }
  /** «Enlazar a una parte»: the part's name, linking to it. */
  | { type: 'link'; label: string; href: string }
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
  | { type: 'norm'; slips: NormSlip[]; current: NormSlip | SpellingTarget | null }
  /** The engine fixed these slips in the file: the editor makes the same change, and writes the corrected words, as one undo step. */
  | { type: 'applyNorm'; slips: NormSlip[]; words: SpelledWord[] }
  | { type: 'unknownNames'; words: string[] }
  /** The search's result she opened, marked over the text and brought into view; null takes the mark away. Not an edit. */
  | { type: 'found'; mark: FoundMark | null }
  /** The two versions of each passage, drawn in its place; no places takes them away. Not an edit. */
  | { type: 'versions'; places: VersionPlace[]; words: VersionWords }
  /** «Ir a la falta»: brings the nth marked word into view and opens its menu. */
  | { type: 'spellGo'; index: number }
  /** A question the screen asks of the page's state; answered with `answer` carrying the same `request`. */
  | { type: 'ask'; request: number; question: Question };

/** What the screen asks of the editor. */
export type Question =
  /** What is selected, for a comment on it, and the text of the blocks to look for mentions in. */
  | { kind: 'selection' }
  | { kind: 'mentionBlocks' }
  /** What «Uno a uno» goes through: each marked word the checker has a guess for, and each slip, in the sentence it is in. */
  | { kind: 'normSteps'; slips: NormSlip[]; guesses: Record<string, string> }
  /** The passage she has selected, to have only it read; null with nothing selected. */
  | { kind: 'passage' }
  | { kind: 'normPlacements'; slips: NormSlip[] }
  | { kind: 'review' }
  /** The paragraphs of the text the spelling check has not seen (all of them when `whole`), as the desktop's store collects them. */
  | { kind: 'spellParagraphs'; whole: boolean }
  /** The check's answer for the paragraphs of `token`: the page draws the underlines, unless this tree goes without them, and says how many and which words. */
  | { kind: 'spellShow'; token: number; whole: boolean; results: SpellingResult[]; underlined: boolean }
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
  | { kind: 'normSteps'; spelled: (SpelledWord & { passage: PassagePiece[] })[]; slips: { slip: NormSlip; passage: PassagePiece[] }[] }
  | { kind: 'passage'; ranges: CommentRange[] | null }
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
  /** The blocks as they stand, after a pause in typing (`request` is null) or when asked for. `text` is the text they are of. */
  | { type: 'edits'; text: number; request: number | null; edits: BlockEdit[]; typed: number; review: CommentEditState }
  | { type: 'focus'; focused: boolean }
  /** The answer to a question of the screen. */
  | { type: 'answer'; request: number; answer: Answer }
  /** The author pressed a leaf: the comment it belongs to. */
  | { type: 'leaf'; id: string }
  /** She held a block of a part: what may be done with it. */
  | { type: 'blockMenu'; block: HeldBlock }
  /** The text changed (or was loaded, `whole`): the marks of the spelling check may be out of date. */
  | { type: 'spellEdited'; whole: boolean }
  /** The author pressed a marked word: where it is, for its menu. */
  /** Words are selected, or no longer: what offers «Añadir a una raíz». */
  | { type: 'selected'; words: boolean }
  /** The note's title, as she has it. */
  | { type: 'noteTitle'; title: string }
  /** One place of the note changed: told at every change, so that nothing she typed waits in the page. */
  | { type: 'noteEdit'; at: number; edits: BlockEdit[]; held: Block[] }
  /** What the words she has selected, or her caret, are. */
  | { type: 'marks'; bold: boolean; italic: boolean; list: boolean; words: boolean }
  /** «Volver a intentarlo», pressed in the page. */
  | { type: 'retry' }
  | { type: 'spellMenu'; target: SpellingTarget }
  /** What she pressed under the two versions; `refused` when the text does not hold what a box says, and none is drawn. */
  | { type: 'version'; choice: VersionChoice | 'refused' }
  /** A message the page could not follow. `request` is the one that waits for an answer, which will not come. */
  | { type: 'error'; request: number | null; message: string };
