// The prose editor: TipTap with paragraphs, headings, lists, quotes, tables, code, marks and read-only
// blocks. It never parses or serializes Markdown; it hands blocks and runs of text to the engine and
// takes them back.
import { type AnyExtension, Editor } from '@tiptap/core';
import Bold from '@tiptap/extension-bold';
import Document from '@tiptap/extension-document';
import Italic from '@tiptap/extension-italic';
import Text from '@tiptap/extension-text';
import { Placeholder, UndoRedo } from '@tiptap/extensions';
import { Node as ProseNode } from '@tiptap/pm/model';
import { EditorState, TextSelection, type Transaction } from '@tiptap/pm/state';
import { DocAttrStep } from '@tiptap/pm/transform';
import { DecorationSet } from '@tiptap/pm/view';
import type { Block, BlockEdit, DraftCursor, CommentCard, CommentEditState, CommentPlacement, CommentRange, MentionDraft, MentionParagraph, MentionRow, NormSlip, SpellingRange } from '../engine/bindings';
import { textOffset } from '../engine/offsets';
import { BLOCK_ID, FIXED, PARAGRAPH, type DocJson, blockKey, blockOfEdit, docTexts, knownFixedOf, knownIdsOf, shownIdsOf, toDocJson, toEdits } from '../rules/blocks';
import { joinDictation } from '../rules/dictation';
import type { PassagePiece } from '../rules/passage';
import { tidyRanges } from '../rules/quote';
import { newBlockId } from '../rules/ids';
import { HeldParagraph, type ParagraphChange, type ParagraphPlace } from '../rules/held-paragraph';
import { scrollArea } from './insert-view';
import { DRAFT_SLOT, DraftSlot, afterBlockWidget, draftWidget } from './draft-slot';
import { type CanonRunOptions, CanonRuns } from './canon-runs';
import { CHAT_SELECTION, ChatSelection } from './chat-selection';
import { KeptElsewhereExtension, showElsewhere } from './kept-elsewhere';
import { type RootMark, type RootSelection, RootMarksExtension, rootSelection, showRootMarks } from './root-marks';
import { blockwise } from './blockwise';
import { ENGINE_BLOCKS, FixedBlock, IdentifiedParagraph, KeepFixedBlocks, UniqueBlockIds } from './nodes';
import { BlockKeys, type BlockKeysOptions } from './block-keys';
import { SceneBreaks } from './scene-breaks';
import { HalfWritten } from './half-written';
import { BlockHandles, type BlockHandlesOptions } from './block-handles';
import type { HandleHooks } from './block-handle-view';
import { BlockMarks } from './block-mark';
import { richExtensions } from './rich-nodes';
import { richWords } from '../rules/rich';
import { MediaBlock } from './media-block';
import { MediaFiles, pickMedia, sayQuietly } from './media-files';
import { mediaUrl } from '../engine/media';
import { VerseMode } from './verse';
import { NoteMarks } from './note-marks';
import { InsertBlocks, type InsertOptions } from './insert-menu';
import { type InsertHooks, insertBlock, runInsert } from './insert-run';
import { openLine } from './open-line';
import type { InsertId } from '../rules/insert';
import { MediaWaiting } from './media-waiting';
import { Asks } from './asks';
import { Cards } from './cards';
import type { DrawnBlockOptions } from './drawn-node';
import { WorkMarks } from './work-marks';
import { LISTEN_KEY, ListenMarks, type ListenMarksState, type Sentence, hasListenText, sentencesOf } from './listen-marks';
import { OUTLINE_KEY, OutlineMarks, type BlockLink, outlineDecorations, textBlocks, type TextBlock } from './outline-marks';
import { MENTION_KEY, MentionMarks, type MentionGroup, mentionBlocks, mentionDecoration, mentionDecorations, replaceMentions, undrawnBlocks } from './mention-marks';
import { NORM_KEY, NormMarks, fixTransaction, normDecorations } from './norm-marks';
import { normPassage, spelledPassage } from './slip-passage';
import { closeHistory, undoDepth } from '@tiptap/pm/history';
import { COMMENT_KEY, CommentMarks, mapAnchor, placementsOf, positionOf, quoteIn, rangesOf, readAnchors } from './comment-marks';
import { hasWords, positionOfOffset, wordsOf } from './block-text';
import type { EditorWords } from '../rules/screen';
import { editorWords, markQuote, selectQuote } from './screen-words';
import { PassageMark } from './passage-mark';
import { OutsideMarks, markOutside } from './outside-marks';
import { TwoVersionsMarks, type VersionScreen, hideVersions, showVersions, versionsShown } from './two-versions-marks';
import type { VersionPlace } from '../rules/two-versions';

import { markedBy } from './typed-marks';
import { UNKNOWN_NAME_KEY, UnknownNameMarks, unknownNameDecorations } from './unknown-name-marks';
import { type PointedAt, type TextAt, textAt } from './text-at';
import { SPELLING_KEY, SpellingChanges, SpellingMarks, spellingTargets, type PositionedParagraph, type SpellingTarget } from './spelling-marks';

/** The air left under the line she writes when something takes the foot of the text. */
const CARET_AIR = 16;
const CHECKPOINT = 'commentCheckpoint';
const ProseDocument = Document.extend({
  addAttributes: () => ({ [CHECKPOINT]: { default: null, rendered: false } }),
});

export interface ProseEditorOptions {
  element: HTMLElement;
  label: string;
  placeholder: string;
  /** Called when the author changes the text, never when a branch is loaded. */
  onEdit: () => void;
  onSelection: () => void;
  onComment: (id: string) => void;
  /** Called when the author opens the data of a scene from its divider. */
  scene?: (blockId: string, anchor: HTMLElement) => void;
  /** Called when the author asks to take a scene break away, with Backspace or Delete beside it. */
  removeScene?: (breakBlockId: string) => void;
  /** Whether the part shown holds scenes: its scene breaks are taken away by joining the scenes. */
  hasScenes?: () => boolean;
  /**
   * What the menu that inserts a block offers in this text, and what it does beyond the editor. Without it, a text with
   * handles offers the blocks that need nothing else, and one without them has no menu.
   */
  insert?: Partial<InsertOptions>;
  /** Whether the text is a part of the tree and not a document: what is not published says so there. */
  /** Whether only the text of this work goes out when it is published. */
  textOnly?: () => boolean;
  part?: () => boolean;
  /** Whether a hyphen at the start of a line is a line of dialogue, which its kind of writing opens with a dash. */
  dash?: () => boolean;
  /**
   * Pictures, sounds and films: the work the text is in (none for a document of the space), the document it is, whether the text
   * takes them, and how a file is copied in beside the document.
   */
  /** A page that loads no file of the work (the phone's) still draws each one's place, with its name. */
  mediaBoxes?: boolean;
  media?: {
    workId: () => string | null;
    owner: () => string | null;
    allowed: () => boolean;
    add: (name: string, bytes: Uint8Array) => Promise<string>;
    /** As `add`, for a file of any format, which is linked and never shown. */
    attach?: (name: string, bytes: Uint8Array) => Promise<string>;
  };
  /**
   * What draws the blocks Vivarium draws (P20): the fences, the cards of links and files and the galleries. Without it they stay
   * as words, as on the phone.
   */
  drawn?: { drawers: DrawnBlockOptions['drawers']; size: (workId: string | null, owner: string, path: string) => Promise<number> };
  /** The handle of each block, its «+» and its menu: on by default; `false` for a text that has none; `lockedWhy` says why the text cannot be moved now. */
  blocks?: false | { lockedWhy?: () => string | null; escapeBusy?: () => boolean; across?: HandleHooks['across']; addToRoot?: HandleHooks['addToRoot'] };
  /** Draws the fences Vivarium draws where there are no cards: the phone, which shows their reading form. */
  drawers?: DrawnBlockOptions['drawers'];
  /** A document that keeps dated notes: a paragraph all in italics is drawn as a note, in the third ink. */
  notes?: boolean;
  /** Undoes or redoes a scene the editor's history knows nothing of; whether there was one. */
  sceneHistory?: (redo: boolean, depth: number) => boolean;
  spelling?: {
    /** The phone's own menu of a marked word. On the Mac the menu of the right button takes the word itself. */
    open?: (target: SpellingTarget) => void;
    edited: (loaded?: boolean) => void;
    /** A touch screen: pressing a marked word opens the menu, as a right click does on the Mac. */
    tap?: boolean;
  };
  /** What the menu of the right button offers over a name: the roots it may be. */
  rootsAt?: (mark: HTMLElement) => Promise<readonly RootChoice[]>;
  /** Whether the menu of the right button keeps to what every text has, as it does while only the text is on screen. */
  plain?: () => boolean;
  mentionsChanged?: () => void;
  /** A root's page: how a run of links to the canon's scenes is said in one line, and what the line opens. */
  canonRuns?: CanonRunOptions;
  listen?: {
    reset: () => void;
    edited: () => void;
    jump: (position: number, fixedOffset?: number) => void;
    viewport: () => { scroller: HTMLElement; player: Element | null };
  };
}

/** One of the roots a name in the text may be, with what the menu of the right button does with it. */
export interface RootChoice {
  readonly name: string;
  readonly open: () => void;
  /** Nothing when there is no AI to ask. */
  readonly ask: (() => void) | null;
  readonly dismiss: () => void;
}

/** The menu that inserts a block, and the mark of the blocks that are not published in a part. */
function insertExtensions({ insert, blocks, part, textOnly }: ProseEditorOptions): AnyExtension[] {
  const menu = insert || blocks !== false ? [InsertBlocks.configure(insert ?? {})] : [];
  const asks = menu.length > 0 ? [...menu, Asks] : menu;
  return part ? [...asks, WorkMarks.configure({ part, textOnly: textOnly ?? (() => true) })] : asks;
}

/** The cards of links and files and the galleries, where the screen draws them. */
function cardExtensions(drawn: ProseEditorOptions['drawn'], media: NonNullable<ProseEditorOptions['media']>, url: (path: string) => string | null): AnyExtension[] {
  if (!drawn) return [];
  const size = (path: string): Promise<number> => {
    const owner = media.owner();
    return owner === null ? Promise.reject(new Error('no document')) : drawn.size(media.workId(), owner, path);
  };
  return [Cards.configure({ url, size })];
}

/** The keys of a block: how a scene break is taken away and whether the scene's history holds it. */
function blockKeysOptions(options: ProseEditorOptions): Partial<BlockKeysOptions> {
  return { removeBreak: options.removeScene ?? (() => undefined), sceneHistory: options.sceneHistory ?? (() => false), dash: options.dash ?? (() => false) };
}

/** The handles of the blocks from what the screen that holds the editor says of them. */
function blockHandlesOptions(options: ProseEditorOptions): Partial<BlockHandlesOptions> {
  return {
    enabled: options.blocks !== false,
    lockedWhy: () => (options.blocks ? options.blocks.lockedWhy?.() ?? null : null),
    escapeBusy: () => (options.blocks ? options.blocks.escapeBusy?.() ?? false : false),
    hasScenes: () => (options.hasScenes?.() ?? false) && options.removeScene !== undefined,
    removeBreak: (id) => options.removeScene?.(id),
    across: options.blocks ? options.blocks.across : undefined,
    addToRoot: options.blocks ? options.blocks.addToRoot : undefined,
    comment: options.insert?.comment,
    release: () => (options.part?.() ? options.textOnly?.() ?? true : null),
  };
}

/** The small editor in which a paragraph of this document is being written, in the document's Vista. */
export interface ParagraphWriter {
  /** The document can, or cannot, be typed into now: neither can the paragraph. */
  editable: (on: boolean) => void;
  /** The paragraph is no longer in the document, or its place is not sure: there is nothing to write it into. */
  lost: () => void;
}

/** The editor each text on screen belongs to, for what acts on whichever one is under the pointer. */
const HELD = new WeakMap<Element, ProseEditor>();

/** Who draws the fences Vivarium draws: the cards' own, or what a screen without cards gives. */
const drawersOf = ({ drawn, drawers }: ProseEditorOptions): DrawnBlockOptions['drawers'] | undefined => drawn?.drawers ?? drawers;

export class ProseEditor {
  /** The editor an element of the page is in, if any. */
  static at(element: Element): ProseEditor | null {
    const text = element.closest('.ProseMirror');
    return text ? HELD.get(text) ?? null : null;
  }

  private readonly editor: Editor;
  private readonly element: HTMLElement;
  private known = new Set<string>();
  /** The read-only blocks the engine sent: one that is no longer in the text was taken away from its menu. */
  private knownFixed = new Set<string>();
  private suppressEdit = false;
  /** How many times the author has changed the text itself, by typing or pasting: not undone, redone, loaded or applied for them. */
  private typed = 0;
  /** Whether the branch shown is verse: a newline in a paragraph is a line of the poem. */
  private verse = false;
  private readonly selectionChanged: () => void;
  private readonly mentionBase: Map<string, string> | null;
  private readonly mentionsChanged: (() => void) | undefined;
  private readonly listen: ProseEditorOptions['listen'];
  private readonly spelling: ProseEditorOptions['spelling'];
  private readonly spellingChanges = new SpellingChanges();
  private readonly menu: Pick<ProseEditorOptions, 'rootsAt' | 'plain'> & { files?: () => boolean };
  private underlined = true;
  /** The paragraph being written where the Vista draws it, and the small editor it is written in. */
  private paragraph: { held: HeldParagraph; writer: ParagraphWriter } | null = null;
  /** The blocks as the file held them when they were read or last saved. */
  private inFile: readonly (Block | BlockEdit)[] = [];

  constructor(options: ProseEditorOptions) {
    this.element = options.element;
    this.selectionChanged = options.onSelection;
    const listen = options.listen;
    this.listen = listen;
    this.spelling = options.spelling;
    this.mentionBase = options.mentionsChanged ? new Map() : null;
    this.mentionsChanged = options.mentionsChanged;
    this.editor = new Editor({
      element: options.element,
      injectCSS: false,
      extensions: this.extensions(options),
      editorProps: {
        attributes: {
          class: 'vv-prose',
          'aria-label': options.label,
          'aria-multiline': 'true',
          spellcheck: 'false',
          autocorrect: 'off',
          autocapitalize: 'off',
        },
      },
      onSelectionUpdate: options.onSelection,
      onTransaction: ({ transaction }) => this.trackTransaction(transaction, options.mentionsChanged),
      onUpdate: () => {
        if (!this.suppressEdit) options.onEdit();
      },
    });
    this.menu = { rootsAt: options.rootsAt, plain: options.plain, files: options.media?.allowed };
    HELD.set(this.editor.view.dom, this);
  }

  private extensions(options: ProseEditorOptions): AnyExtension[] {
    const { listen, spelling } = options;
    return [
      ProseDocument,
      Text,
      HalfWritten,
      IdentifiedParagraph,
      BlockMarks,
      FixedBlock.configure({ open: options.scene ?? null }),
      ...this.mediaExtensions(options),
      markedBy(Bold, '**', '__'),
      markedBy(Italic, '*', '_'),
      ...richExtensions(drawersOf(options)),
      UndoRedo,
      VerseMode,
      BlockKeys.configure(blockKeysOptions(options)),
      SceneBreaks,
      ...insertExtensions(options),
      BlockHandles.configure(blockHandlesOptions(options)),
      UniqueBlockIds,
      KeepFixedBlocks,
      NormMarks,
      UnknownNameMarks,
      ...(spelling ? [SpellingMarks.configure({ open: spelling.open ?? null, ...(spelling.tap ? { tap: true } : {}) })] : []),
      ...(options.mentionsChanged ? [MentionMarks] : []),
      ...(options.notes ? [NoteMarks] : []),
      OutlineMarks,
      ...(listen ? [ListenMarks.configure({ jump: listen.jump })] : []),
      ChatSelection,
      RootMarksExtension,
      KeptElsewhereExtension,
      PassageMark,
      OutsideMarks,
      TwoVersionsMarks,
      DraftSlot,
      ...(options.canonRuns ? [CanonRuns.configure({ run: options.canonRuns })] : []),
      CommentMarks.configure({ select: options.onComment }),
      Placeholder.configure({ placeholder: options.placeholder }),
    ];
  }

  /** The block of a picture, sound or film, and the files that reach the text: where the text can say what its document is. */
  private mediaExtensions(options: ProseEditorOptions): AnyExtension[] {
    const media = options.media;
    if (!media) return options.mediaBoxes ? [MediaBlock] : [];
    const url = (path: string): string | null => {
      const owner = media.owner();
      return owner === null ? null : mediaUrl(media.workId(), owner, path);
    };
    const files = MediaFiles.configure({ allowed: media.allowed, add: media.add, attach: media.attach, say: sayQuietly, owner: media.owner });
    return [MediaBlock.configure({ url }), files, MediaWaiting, ...cardExtensions(options.drawn, media, url)];
  }

  /**
   * Puts the block `id` on a line of its own, for a screen that offers the blocks outside the text (the phone): the empty line the
   * caret is on, or a new one after its block. A scene break is the line `***`, which undo takes back as any other edit.
   */
  insertChosen(id: InsertId, hooks: InsertHooks): boolean {
    if (!this.editor.isEditable || (id === 'scene' && this.breakFollowsCaret())) return false;
    openLine(this.editor);
    if (id === 'scene') insertBlock(this.editor, this.editor.schema.nodes[FIXED]!.create({ [BLOCK_ID]: newBlockId(), text: '***', rule: true }), 'after');
    else runInsert(this.editor, id, hooks);
    return true;
  }

  /** A link with these words where the caret is, to what `href` names: what «Enlazar a una parte» writes. */
  insertLink(label: string, href: string): boolean {
    if (!this.editor.isEditable) return false;
    return this.editor.chain().focus().insertContent({ type: 'text', text: label, marks: [{ type: 'link', attrs: { href } }] }).unsetMark('link').run();
  }

  /** Opens the picker of files: what is chosen goes where the caret is. */
  chooseMedia(): void {
    pickMedia(this.editor);
  }

  private trackTransaction(transaction: Transaction, mentionsChanged?: () => void): void {
    if (!transaction.docChanged) return;
    if (!this.suppressEdit && transaction.getMeta('history$') === undefined && transaction.getMeta('addToHistory') !== false) this.typed += 1;
    this.listen?.edited();
    if (this.spelling && transaction.changedRange()) {
      this.spellingChanges.edited(transaction);
      this.spelling.edited();
    }
    mentionsChanged?.();
  }

  /** The paragraphs, headings, lists, quotes and tables, whose names the text marks. */
  mentionBlocks(): MentionParagraph[] {
    return mentionBlocks(this.editor.state.doc);
  }

  mentionDraft(branchId: string, revision: string): MentionDraft {
    const order: (string | null)[] = [];
    const changed: MentionParagraph[] = [];
    for (const paragraph of this.mentionBlocks()) {
      while (order.length < paragraph.index) order.push(null);
      order.push(paragraph.blockId);
      if (this.mentionBase?.get(paragraph.blockId) !== paragraph.text) changed.push(paragraph);
    }
    while (order.length < this.editor.state.doc.childCount) order.push(null);
    return { branchId, revision, order, changed };
  }

  goToMention(row: MentionRow): void {
    this.editor.state.doc.forEach((node, pos, index) => {
      if (row.paragraph !== index) return;
      if (node.type.name === FIXED && row.formerName !== null) {
        const block = this.editor.view.nodeDOM(pos);
        if (block instanceof HTMLElement) block.scrollIntoView({ block: 'nearest' });
        return;
      }
      if (!hasWords(node)) return;
      const [start, end, whole] = mentionRange(row, wordsOf(node).text);
      if (end > wordsOf(node).text.length) return;
      this.editor.commands.setTextSelection(whole
        ? { from: positionOfOffset(node, pos, start), to: positionOfOffset(node, pos, end) }
        : positionOfOffset(node, pos, start));
      this.editor.view.focus();
      this.editor.view.dispatch(this.editor.state.tr.scrollIntoView());
    });
  }

  /** Her words on the screen, for the team: what she has selected and where she is. */
  screenWords(): EditorWords | null {
    return editorWords(this.editor, this.element);
  }

  /** Takes her to a quote: selected at her click; only marked when the screen moves `byItself`. */
  goToQuote(quote: string, byItself: boolean): boolean {
    return byItself ? markQuote(this.editor, quote) : selectQuote(this.editor, quote);
  }

  showMentions(groups: readonly MentionGroup[]): void {
    const { state, view } = this.editor;
    view.dispatch(state.tr.setMeta(MENTION_KEY, mentionDecorations(state.doc, groups)));
  }

  /** The blocks of `known` whose links the editor no longer shows, however the text came to be as it is now. */
  undrawnMentions(known: ReadonlySet<string>): Set<string> {
    const { state } = this.editor;
    return undrawnBlocks(state.doc, MENTION_KEY.getState(state) ?? DecorationSet.empty, known);
  }

  /** Draws the links of the blocks that changed and leaves those of every other block as they are. */
  updateMentions(blocks: ReadonlySet<string>, groups: readonly MentionGroup[]): void {
    const { state, view } = this.editor;
    const current = MENTION_KEY.getState(state) ?? DecorationSet.empty;
    view.dispatch(state.tr.setMeta(MENTION_KEY, replaceMentions(state.doc, current, blocks, groups)));
  }

  /** The text of every block that holds any, for the engine to say which words of it name a branch. */
  outlineTexts(): TextBlock[] {
    return textBlocks(this.editor.state.doc);
  }

  /** Underlines the words that name a branch; nothing of it reaches the document. */
  showOutlineLinks(blocks: readonly TextBlock[], links: readonly (readonly BlockLink[])[]): void {
    const { state, view } = this.editor;
    view.dispatch(state.tr.setMeta(OUTLINE_KEY, outlineDecorations(state.doc, blocks, links)));
  }

  /** The link of the outline the caret sits in, when the selection is only a caret. */
  outlineLinkAtCaret(): HTMLElement | null {
    const { selection } = this.editor.state;
    if (!selection.empty || !this.editor.isFocused) return null;
    const { node } = this.editor.view.domAtPos(selection.head);
    const element = node instanceof Element ? node : node.parentElement;
    return element?.closest<HTMLElement>('[data-outline-target]') ?? null;
  }

  focusMention(element: HTMLElement, key: string, active: boolean): void {
    const { state, view } = this.editor;
    const decorations = MENTION_KEY.getState(state);
    if (!decorations || !view.dom.contains(element)) return;
    const position = view.posAtDOM(element, 0);
    const marks = decorations.find(position, position, (spec) => spec['key'] === key);
    if (!marks.length) return;
    const replacement = marks.map(({ from, to }) => mentionDecoration(from, to, key, active));
    const updated = decorations.remove(marks).add(state.doc, replacement);
    view.dispatch(state.tr.setMeta(MENTION_KEY, updated));
  }

  /** Takes the editor off the screen at once, so what is shown is never a branch the author has left. */
  hide(): void {
    this.listen?.reset();
    this.element.hidden = true;
  }

  /** Puts the editor back on the screen as it was. */
  reveal(): void {
    this.element.hidden = false;
  }

  /** The document as it stands, for a screen with no handles on its blocks, and one change of the author's made to it. */
  held(): EditorState {
    return this.editor.state;
  }

  change(tr: Transaction): void {
    this.editor.view.dispatch(tr);
  }

  /** Reads the branch as verse or as prose from now on: its paragraphs keep their line breaks, or do not. */
  private setVerse(on: boolean): void {
    this.verse = on;
    this.editor.storage.verse.on = on;
    this.element.querySelector('.vv-prose')?.classList.toggle('vv-verse', on);
  }

  /** Shows a branch's blocks, as verse when the branch is a poem. Neither an edit nor an undo step: the history starts again. */
  load(blocks: readonly Block[], verse = this.verse): void {
    // Whatever the handle's menu was for belongs to the text that is going.
    this.element.dispatchEvent(new CustomEvent('vv-editor-load'));
    this.setVerse(verse);
    this.listen?.reset();
    const doc = ProseNode.fromJSON(this.editor.schema, toDocJson(blocks, newBlockId));
    const state = EditorState.create({ schema: this.editor.schema, doc, plugins: this.editor.state.plugins });
    this.editor.view.updateState(state);
    this.known = knownIdsOf(blocks);
    this.knownFixed = knownFixedOf(blocks);
    this.setMentionBase(blocks);
    this.reveal();
    this.spellingChanges.reset();
    this.spelling?.edited(true);
    this.selectionChanged();
    this.mentionsChanged?.();
    this.followParagraph(blocks);
  }

  /** Shows blocks she was writing as edits of `base`, the blocks the file holds: what a note keeps while she is away. */
  restore(base: readonly Block[], held: readonly Block[]): void {
    this.load(held);
    this.known = knownIdsOf(base);
    this.knownFixed = knownFixedOf(base);
  }

  /**
   * Puts the blocks the engine now holds in place of the document's, changing only the stretch that differs, and leaves the
   * undo history as it was: what the author typed before can still be undone. Used after the engine itself changed the part
   * (a scene started or joined). It is not an edit to save and not a step of the editor's history.
   */
  refresh(blocks: readonly Block[]): void {
    const { state, view } = this.editor;
    const next = ProseNode.fromJSON(this.editor.schema, toDocJson(blocks, newBlockId));
    const tr = blockwise(state.tr, state.doc, next);
    if (tr.docChanged) {
      // What the engine changed may be under the boxes: they go, and the screen puts them back over the text as it is now.
      hideVersions(view);
      this.suppressEdit = true;
      try {
        view.dispatch(tr.setMeta('addToHistory', false).setMeta(ENGINE_BLOCKS, true));
      } finally {
        this.suppressEdit = false;
      }
      if (!this.editor.state.doc.content.eq(next.content)) {
        this.load(blocks);
        return;
      }
    }
    this.known = knownIdsOf(blocks);
    this.knownFixed = knownFixedOf(blocks);
    this.setMentionBase(blocks);
    this.selectionChanged();
    this.followParagraph(blocks);
  }

  /** Takes in what another program left in the text: the caret stays where it is and what is new is marked for a while. Whether anything is. */
  followOutside(blocks: readonly Block[]): boolean {
    const before = this.editor.state.doc;
    this.refresh(blocks);
    return markOutside(this.editor.view, before);
  }

  /** The two versions of each passage, in its place; false when the text does not hold what a box says. */
  showVersions(places: readonly VersionPlace[], screen: VersionScreen): boolean {
    return showVersions(this.editor.view, places, screen);
  }

  hideVersions(): void {
    hideVersions(this.editor.view);
  }

  versionsShown(): boolean {
    return versionsShown(this.editor.view);
  }

  /** Undoes or redoes the editor's own history, with the focus in the text; whether there was a step. */
  stepHistory(redo: boolean): boolean {
    this.editor.view.focus();
    return redo ? this.editor.commands.redo() : this.editor.commands.undo();
  }

  /** How many edits of their own the author has made: it moves when they type, never when the history or the engine changes the text. */
  typedCount(): number {
    return this.typed;
  }

  /** The plain text of each block. */
  texts(): string[] {
    return docTexts(this.json());
  }

  /** The text of the first block when it is a heading of the first level, else null. */
  firstHeading(): string | null {
    const first = this.editor.state.doc.firstChild;
    return first?.type.name === 'heading' && first.attrs['level'] === 1 ? first.textContent : null;
  }

  /** Whether the author's caret is in the text. */
  hasFocus(): boolean {
    return this.editor.view.hasFocus();
  }

  /** How many steps the editor's history can undo. */
  undoDepth(): number {
    return undoDepth(this.editor.state);
  }

  /** The block the cursor is in, when it is one the author writes in: where «Nueva escena» starts a scene after. */
  caretBlockId(): string | null {
    const block = this.writtenBlock();
    const id: unknown = block?.attrs[BLOCK_ID];
    return block && block.type.name !== FIXED && !emptyLine(block) && typeof id === 'string' ? id : null;
  }

  /**
   * The block the caret is in or, from an empty line, the one above it. An empty line is never in the file: one the author just
   * opened has not reached it, and one that held words, as the ones the «/» menu takes, leaves it with the next save.
   */
  private writtenBlock(): ProseNode | null {
    const { $head } = this.editor.state.selection;
    if (!$head.depth) return null;
    const { doc } = this.editor.state;
    let at = $head.index(0);
    while (at > 0 && emptyLine(doc.child(at))) at -= 1;
    return doc.child(at);
  }

  /** The blocks as the text has them now, in order, and whether the author writes in each. */
  blockOrder(): { id: string; written: boolean }[] {
    const order: { id: string; written: boolean }[] = [];
    this.editor.state.doc.forEach((node) => order.push({ id: String(node.attrs[BLOCK_ID]), written: node.type.name !== FIXED && !emptyLine(node) }));
    return order;
  }

  /**
   * Puts the caret in an empty line under the scene break `blockId`, which the engine has just written, for the author to go on
   * in the new scene. The line is no edit and no step to undo until there are words in it.
   */
  goOnUnder(blockId: string): void {
    const { state, view } = this.editor;
    let under = -1;
    state.doc.forEach((node, at) => { if (node.attrs[BLOCK_ID] === blockId) under = at + node.nodeSize; });
    if (under < 0) return;
    const next = state.doc.nodeAt(under);
    const tr = state.tr;
    if (!next || !emptyLine(next)) tr.insert(under, state.schema.nodes[PARAGRAPH]!.create({ [BLOCK_ID]: newBlockId() }));
    this.suppressEdit = true;
    try {
      view.dispatch(tr.setSelection(TextSelection.create(tr.doc, under + 1)).setMeta('addToHistory', false).scrollIntoView());
    } finally {
      this.suppressEdit = false;
    }
    view.focus();
  }

  /** Whether a scene break stands right after the block the cursor is in: a second one would touch it. */
  breakFollowsCaret(): boolean {
    const { $head } = this.editor.state.selection;
    if (!$head.depth) return false;
    const { doc } = this.editor.state;
    let at = $head.index(0) + 1;
    while (at < doc.childCount && emptyLine(doc.child(at))) at += 1;
    const next = doc.maybeChild(at);
    return next?.type.name === FIXED && next.attrs['rule'] === true;
  }

  /** Scrolls the divider of a scene into view; the first scene has its place at the top of the text. */
  revealScene(index: number): void {
    const divider = this.element.querySelector<HTMLElement>(`.vv-scene[data-scene="${index}"]`);
    (divider ?? this.element).scrollIntoView({ block: 'start' });
  }

  draftCursor(): DraftCursor | null {
    const { $head } = this.editor.state.selection;
    const above = this.writtenBlock();
    if (above && above !== $head.node(1)) return cursorAt(above, afterBlock(above));
    const block = $head.depth ? $head.node(1) : $head.nodeAfter ?? $head.nodeBefore;
    // Nothing is written above an empty first line: the draft goes before what comes next.
    if (block && emptyLine(block)) return cursorAt(firstWritten(this.editor.state.doc) ?? block, 0);
    return block && cursorAt(block, $head.depth ? textOffset($head.before(1), $head.pos) : 0);
  }

  showDraft(element: HTMLElement | null, cursor: DraftCursor | null, stale = false): void {
    const { state, view } = this.editor;
    view.dispatch(state.tr.setMeta(DRAFT_SLOT, draftWidget(state.doc, element, cursor, stale)));
  }

  /** Puts a section of the page right after a block of the text (a relationship's scenes after its drawing); it is never saved. */
  showAfter(element: HTMLElement, blockId: string | null): void {
    const { state, view } = this.editor;
    view.dispatch(state.tr.setMeta(DRAFT_SLOT, afterBlockWidget(state.doc, element, blockId)));
  }

  /** Leaves out of sight what the page draws elsewhere: the blocks whose footnotes are `labels`. Only the view changes. */
  showElsewhere(labels: ReadonlySet<string>): void {
    this.suppressEdit = true;
    try {
      showElsewhere(this.editor, labels);
    } finally {
      this.suppressEdit = false;
    }
  }

  /** The blocks as the engine saves them. */
  edits(): BlockEdit[] {
    return toEdits(this.json(), this.known, newBlockId, this.knownFixed);
  }

  /**
   * The block with this id as the engine names blocks, as the editor holds it now: what a paragraph edited in its place in a
   * document's Vista starts from. Null when the text has no such block.
   */
  blockOf(blockId: string): Block | null {
    const node = this.json().content.find((child) => child.attrs?.[BLOCK_ID] === blockId);
    if (!node) return null;
    const known = new Set([blockId]);
    const edit = toEdits({ type: 'doc', content: [node] }, known, newBlockId).at(-1);
    return edit ? blockOfEdit(edit, newBlockId) : null;
  }

  /** Every block as the editor holds it now, as the engine names blocks: what a paragraph edited in place hands back. */
  heldBlocks(): Block[] {
    return this.edits().flatMap((edit) => {
      const block = blockOfEdit(edit, newBlockId);
      return block ? [block] : [];
    });
  }

  /**
   * Opens the paragraph at `place` to be written in the small editor of the document's Vista. What is written there is an edit of
   * this document at once, so it is saved as typing is. False when the text has no such block, or another one is open.
   */
  openParagraph(place: ParagraphPlace, writer: ParagraphWriter): boolean {
    const held = this.paragraph ? null : HeldParagraph.at(this.heldBlocks(), place, newBlockId);
    if (held) this.paragraph = { held, writer };
    return held !== null;
  }

  /** What the small editor holds now, or null while it reads as it did when it opened. */
  writeParagraph(words: readonly Block[] | null): void {
    this.changeParagraph(this.paragraph?.held.write(words) ?? null);
  }

  /** The small editor closed: what it wrote is the document's. */
  closeParagraph(): void {
    this.paragraph = null;
  }

  /** The author let what she wrote go: the small editor closes with it. */
  letParagraphGo(): void {
    const writer = this.paragraph?.writer;
    this.paragraph = null;
    writer?.lost();
  }

  /** Whether the author wrote something in the paragraph that is open in the Vista. */
  paragraphWritten(): boolean {
    return this.paragraph?.held.written ?? false;
  }

  /**
   * Whether the paragraph open in the Vista is all that this document has over the file, and has one sure place in `blocks`,
   * what the file holds since another program changed it: its words can go there with no question.
   */
  paragraphFits(blocks: readonly Block[]): boolean {
    const held = this.paragraph?.held;
    if (!held?.fits(blocks)) return false;
    const rest = (all: readonly (Block | BlockEdit)[]): string => JSON.stringify(all.flatMap((one) => {
      if (one.kind === 'removed') return [one.id];
      const block = blockOfEdit(one, newBlockId);
      return block && !held.owns(block.id) ? [block.id, blockKey(block)] : [];
    }));
    return rest(this.edits()) === rest(this.inFile);
  }

  /** The document was read again: the open paragraph is found in it by what it said, and gets what was written over it back. */
  private followParagraph(blocks: readonly Block[]): void {
    const held = this.paragraph?.held;
    if (!held) return;
    if (held.follow(blocks)) this.changeParagraph(held.again());
    else this.letParagraphGo();
  }

  private changeParagraph(change: ParagraphChange | null): void {
    if (!change) return;
    const { state, view } = this.editor;
    const at = changeRange(state.doc, change);
    if (!at) return;
    if (!change.blocks.length) {
      view.dispatch(state.tr.delete(at.from, at.to));
      return;
    }
    const content = ProseNode.fromJSON(this.editor.schema, toDocJson(change.blocks, newBlockId)).content;
    view.dispatch(state.tr.replaceWith(at.from, at.to, content));
  }

  /** The engine now knows these blocks. */
  acknowledge(edits: readonly BlockEdit[]): void {
    for (const edit of edits) {
      if (edit.kind === 'removed') {
        this.known.delete(edit.id);
        this.knownFixed.delete(edit.id);
        continue;
      }
      this.known.add(edit.id ?? '');
      if (edit.kind === 'fixed' || edit.kind === 'newFixed') this.knownFixed.add(edit.id);
    }
    this.setMentionBase(edits);
    this.paragraph?.held.wasSaved(edits);
  }

  private setMentionBase(blocks: readonly (Block | BlockEdit)[]): void {
    this.inFile = blocks;
    if (!this.mentionBase) return;
    this.mentionBase.clear();
    for (const block of blocks) {
      if (block.kind === 'paragraph' && block.id) this.mentionBase.set(block.id, block.runs.map((run) => run.text).join(''));
      else if (block.kind === 'rich' && block.id) this.mentionBase.set(block.id, richWords(block.node));
    }
  }

  /** Places the panel's saved comments without adding editor marks or an undo step. */
  showComments(cards: readonly CommentCard[], active: string | null): void {
    const { state, view } = this.editor;
    const anchors = readAnchors(state.doc, cards);
    view.dispatch(state.tr.setMeta(COMMENT_KEY, { anchors, active }));
  }

  activateComment(id: string | null): void {
    const { state, view } = this.editor;
    const marks = COMMENT_KEY.getState(state);
    if (marks) view.dispatch(state.tr.setMeta(COMMENT_KEY, { ...marks, active: id }));
  }

  commentPlacements(): CommentPlacement[] {
    const { state } = this.editor;
    return placementsOf(state.doc, COMMENT_KEY.getState(state)?.anchors ?? []);
  }

  reviewEdits(): CommentEditState {
    const checkpoint: unknown = this.editor.state.doc.attrs[CHECKPOINT];
    return { placements: this.commentPlacements(), checkpoint: typeof checkpoint === 'string' ? checkpoint : null };
  }

  listenMarks(): ReturnType<typeof LISTEN_KEY.getState> {
    return LISTEN_KEY.getState(this.editor.state) ?? null;
  }

  showListen(marks: ListenMarksState | null): void {
    this.editor.view.dispatch(this.editor.state.tr.setMeta(LISTEN_KEY, marks));
  }

  hasListenText(): boolean {
    return hasListenText(this.editor.state.doc);
  }

  listenSentences(selection = this.listenMarks()?.selection ?? null): Sentence[] {
    return sentencesOf(this.editor.state.doc, selection);
  }

  listenSelection(): { from: number; to: number } | null {
    const { from, to } = this.editor.state.selection;
    return from < to ? { from, to } : null;
  }

  /** Where the selection begins on the screen, and how far down it ends. */
  selectionPoint(): { top: number; left: number; bottom: number } | null {
    const selection = this.listenSelection();
    if (!selection) return null;
    const { top, left } = this.editor.view.coordsAtPos(selection.from);
    return { top, left, bottom: this.editor.view.coordsAtPos(selection.to, -1).bottom };
  }

  revealListenSentence(): void {
    if (this.editor.view.hasFocus()) return;
    const targets = this.listen?.viewport();
    if (!targets?.player) return;
    const { scroller, player } = targets;
    const marked = Array.from(this.element.querySelectorAll('.vv-reading'), (node) => Array.from(node.getClientRects())).flat();
    if (!marked.length) return;
    const viewport = scroller.getBoundingClientRect();
    const top = Math.min(...marked.map((rect) => rect.top));
    const bottom = Math.max(...marked.map((rect) => rect.bottom));
    const visibleBottom = Math.min(viewport.bottom, player.getBoundingClientRect().top);
    if (top < viewport.top || bottom - top > visibleBottom - viewport.top) {
      scroller.scrollTop += top - viewport.top;
    } else if (bottom > visibleBottom) {
      scroller.scrollTop += Math.ceil(bottom - visibleBottom);
    }
  }

  paragraphNumber(blockId: string): number | null {
    let count = 0;
    let found: number | null = null;
    this.editor.state.doc.forEach((node) => {
      if (found !== null || node.type.name !== PARAGRAPH) return;
      count += 1;
      if (node.attrs[BLOCK_ID] === blockId) found = count;
    });
    return found;
  }

  /** What is selected, for «Añadir a una raíz»; a protected text gives it too. */
  rootSelection(): RootSelection | null {
    return rootSelection(this.editor, BLOCK_ID);
  }

  /** The caret's own place takes the keyboard again, with its selection as it was. */
  refocus(): void {
    this.editor.view.focus();
  }

  /** The words selected are let go, with the caret where they end. */
  dropSelection(): void {
    this.editor.commands.setTextSelection(this.editor.state.selection.to);
  }

  showRootMarks(marks: readonly RootMark[]): void {
    showRootMarks(this.editor, marks);
  }

  showChatSelection(ranges: readonly CommentRange[]): void {
    const { state, view } = this.editor;
    const first = ranges[0];
    const last = ranges.at(-1);
    const from = first ? positionOf(state.doc, first.blockId, first.start) : null;
    const to = last ? positionOf(state.doc, last.blockId, last.end) : null;
    const bounds = from !== null && to !== null && from < to ? { from, to } : null;
    view.dispatch(state.tr.setMeta(CHAT_SELECTION, bounds));
  }

  reviewSelection(): CommentRange[] | null {
    const { doc, selection } = this.editor.state;
    return selection.empty ? null : rangesOf(doc, selection.from, selection.to);
  }

  commentSelection(): { ranges: CommentRange[]; quote: string; top: number; left: number; bottom: number } | null {
    if (!this.editor.isEditable) return null;
    const { doc, selection } = this.editor.state;
    const { from, to } = selection;
    const ranges = rangesOf(doc, from, to);
    if (!ranges.length) return null;
    const point = this.editor.view.coordsAtPos(from);
    return { ranges, quote: quoteIn(doc, from, to), top: point.top, left: point.left, bottom: this.editor.view.coordsAtPos(to).bottom };
  }

  /** The ranges a question to the chat quotes: without the stray edges the composer takes off its quote, so the highlight matches it. */
  tidyQuoted(ranges: CommentRange[]): CommentRange[] {
    const { doc } = this.editor.state;
    return tidyRanges(ranges, (id) => textOfBlock(doc, id));
  }

  /** A local store operation keeps its editor revision still until the receipt arrives. */
  setEditable(editable: boolean): void {
    this.editor.setEditable(editable, false);
    this.paragraph?.writer.editable(editable);
  }

  /** Mirrors one accepted splice as one history transaction; the store already saved it. */
  applyCommentBlocks(blocks: readonly Block[], replaced: readonly CommentRange[], before: string, after: string): void {
    const { state, view } = this.editor;
    const next = ProseNode.fromJSON(this.editor.schema, toDocJson(blocks, newBlockId));
    // An acceptance that only changes the Markdown source (`_luz_` for `*luz*`) leaves the text the editor shows as it is:
    // it still gets its step, so that undo takes the source back.
    const sameText = state.doc.content.eq(next.content);
    const tr = sameText ? null : commentTransaction(state, next, replaced);
    if (!sameText && (!tr || !tr.doc.content.eq(next.content))) {
      this.load(blocks);
      view.focus();
      return;
    }
    this.suppressEdit = true;
    // The change and its checkpoint are undone together. Saving can recover the source even
    // when several undo steps or more typing happen before the next autosave.
    view.dispatch(state.tr.step(new DocAttrStep(CHECKPOINT, before)).setMeta('addToHistory', false));
    const accepted = closeHistory(this.editor.state.tr);
    for (const step of tr?.steps ?? []) accepted.step(step);
    view.dispatch(accepted.step(new DocAttrStep(CHECKPOINT, after)));
    view.dispatch(closeHistory(this.editor.state.tr));
    this.suppressEdit = false;
    this.known = knownIdsOf(blocks);
    this.knownFixed = knownFixedOf(blocks);
    this.setMentionBase(blocks);
    this.followParagraph(blocks);
    view.focus();
  }

  /** The words the spelling check marks right now, one entry per mark. */
  spellingWords(): string[] {
    const marks = SPELLING_KEY.getState(this.editor.state)?.decorations.find() ?? [];
    return marks.flatMap((mark) => typeof mark.spec['word'] === 'string' ? [mark.spec['word'] as string] : []);
  }

  /** Where each marked word sits, in the order of the text: the list of misspellings and where the menu of one opens. */
  spellingTargets(): SpellingTarget[] {
    return spellingTargets(this.editor.view);
  }

  /** Brings the nth marked word into view and says where it ended up, for its menu; null when there is no such mark. */
  revealSpelled(index: number): SpellingTarget | null {
    const target = this.spellingTargets()[index];
    if (!target) return null;
    const { node } = this.editor.view.domAtPos(target.from);
    (node instanceof Element ? node : node.parentElement)?.scrollIntoView({ block: 'center' });
    return this.spellingTargets()[index] ?? target;
  }

  /** Replaces a marked word with the author's choice, as one undoable step; false when the text has moved on. */
  replaceSpelled(target: SpellingTarget, text: string): boolean {
    const { state, view } = this.editor;
    if (target.to > state.doc.content.size || state.doc.textBetween(target.from, target.to) !== target.word) return false;
    view.dispatch(state.tr.insertText(text, target.from, target.to));
    view.focus();
    return true;
  }

  spellingParagraphs(whole: boolean): { whole: boolean; paragraphs: PositionedParagraph[] } {
    return this.spellingChanges.collect(this.editor.state.doc, whole);
  }

  showSpelling(whole: boolean, paragraphs: readonly PositionedParagraph[], ranges: ReadonlyMap<string, SpellingRange[]>): number {
    const { state, view } = this.editor;
    view.dispatch(state.tr.setMeta(SPELLING_KEY, { whole, paragraphs, ranges }));
    this.spellingChanges.reset(false);
    return SPELLING_KEY.getState(this.editor.state)?.count ?? 0;
  }

  /** Underlines, dashed, the names the check says look like a root's and are not one. Only a decoration: no byte of the text changes. */
  showUnknownNames(words: readonly string[]): void {
    const { state, view } = this.editor;
    view.dispatch(state.tr.setMeta(UNKNOWN_NAME_KEY, unknownNameDecorations(state.doc, words)));
  }

  /** The text has just lost `taken` points of room at its foot: the line she is writing comes up with it, if it was in sight. */
  keepCaret(taken: number): void {
    const { view } = this.editor;
    const area = scrollArea(view.dom);
    if (!area) return;
    const hidden = Math.ceil(view.coordsAtPos(view.state.selection.head).bottom + CARET_AIR - area.getBoundingClientRect().bottom);
    if (hidden > 0 && hidden <= taken + CARET_AIR) area.scrollTop += hidden;
  }

  focusCaret(): void {
    this.editor.view.focus();
  }

  /** Bold or italic on the selection, as the shortcuts do, leaving the selection where it is. */
  toggleMark(mark: 'bold' | 'italic'): void {
    const chain = this.editor.chain();
    (mark === 'bold' ? chain.toggleBold() : chain.toggleItalic()).run();
  }

  /** The bulleted list on the selection, or out of it. */
  toggleList(): void {
    this.editor.chain().focus().toggleBulletList().run();
  }

  /** Links the selection to `href`; an empty one takes the link away. */
  setLink(href: string): void {
    const chain = this.editor.chain().focus().extendMarkRange('link');
    (href ? chain.setLink({ href }) : chain.unsetLink()).run();
  }

  /** Whether some words are selected. */
  hasSelection(): boolean {
    return !this.editor.state.selection.empty;
  }

  /**
   * Gives the blocks the names the engine has for them after a save, when they are the same blocks: the next save then edits
   * them and not new ones. The text, the caret and the undo history stay as they are.
   */
  renumber(blocks: readonly Block[]): void {
    const { state, view } = this.editor;
    const ids = shownIdsOf(blocks);
    if (ids.length !== state.doc.childCount) return;
    const tr = state.tr;
    state.doc.forEach((node, offset, index) => {
      const id = ids[index];
      if (id && node.attrs[BLOCK_ID] !== id) tr.setNodeMarkup(offset, undefined, { ...node.attrs, [BLOCK_ID]: id });
    });
    this.suppressEdit = true;
    try {
      view.dispatch(tr.setMeta('addToHistory', false).setMeta(ENGINE_BLOCKS, true));
    } finally {
      this.suppressEdit = false;
    }
    this.known = knownIdsOf(blocks);
    this.knownFixed = knownFixedOf(blocks);
  }

  /** Draws a check's slips as wavy underlines, and `current`, a slip or a marked word, apart and in view. A decoration, not an edit: nothing is saved or undone. */
  markNorm(slips: readonly NormSlip[], current: NormSlip | SpellingTarget | null = null): void {
    const set = normDecorations(this.editor.state.doc, slips, current);
    this.editor.view.dispatch(this.editor.state.tr.setMeta(NORM_KEY, set));
    if (current !== null) this.element.querySelector('.vv-norm-current')?.scrollIntoView({ block: 'center' });
  }

  /** Takes the underlines away. */
  clearNorm(): void {
    this.editor.view.dispatch(this.editor.state.tr.setMeta(NORM_KEY, DecorationSet.empty));
  }

  /** The sentence of a slip, with what its fix takes out and puts in. */
  normPassage(slip: NormSlip): PassagePiece[] | null {
    return normPassage(this.editor.state.doc, slip);
  }

  /** The sentence of a marked word, with a correction in its place. */
  spelledPassage(target: SpellingTarget, correction: string): PassagePiece[] | null {
    return spelledPassage(this.editor.state.doc, target, correction);
  }

  normCommentPlacements(slips: readonly NormSlip[]): CommentPlacement[] {
    const { state } = this.editor;
    const anchors = COMMENT_KEY.getState(state)?.anchors ?? [];
    if (!anchors.length) return [];
    const tr = fixTransaction(state, slips);
    return placementsOf(tr.doc, anchors.map((anchor) => mapAnchor(anchor, tr)));
  }

  /** Applies a fix as one undo step. What the norm changes is in the file already, so by itself it is not a new edit to save;
   * the corrected `words` are the editor's own, and with them the change is saved as typing is.
   * The undo group is closed right after so a later keystroke starts its own — one undo never takes
   * back what the author typed after a fix. */
  applyNormFix(slips: readonly NormSlip[], words: readonly { target: SpellingTarget; correction: string }[] = []): void {
    const { state } = this.editor;
    const said = words.filter(({ target }) => target.to <= state.doc.content.size && state.doc.textBetween(target.from, target.to) === target.word);
    const tr = fixTransaction(state, slips, said.map(({ target, correction }) => ({ from: target.from, to: target.to, text: correction })));
    this.suppressEdit = said.length === 0;
    this.editor.view.dispatch(tr.setMeta(NORM_KEY, DecorationSet.empty));
    this.suppressEdit = true;
    this.editor.view.dispatch(closeHistory(this.editor.state.tr));
    this.suppressEdit = false;
    if (!said.length) this.setMentionBase(this.edits());
    // The fix button is gone now; give the editor the focus back so the author's Command-Z reaches
    // its undo handler instead of falling on whatever held the button.
    this.editor.view.focus();
  }

  /** The text where the right button was pressed, or where the caret is when nothing was: the menu of the text opens on it. */
  textAt(at: PointedAt | null): TextAt {
    const found = textAt(this.editor.view, at);
    if (this.menu.plain?.()) return { ...found, spelled: null, mention: null };
    return this.underlined ? found : { ...found, spelled: null };
  }

  /** The roots a name of the text may be, as the screen that holds the editor knows them. */
  rootsAt(mark: HTMLElement): Promise<readonly RootChoice[]> {
    return this.menu.rootsAt?.(mark) ?? Promise.resolve([]);
  }

  /** Whether pictures and files can be put in the text now. */
  takesFiles(): boolean {
    return this.menu.files?.() ?? false;
  }

  isEditable(): boolean {
    return this.editor.isEditable;
  }

  /** Whether the misspellings are underlined. They stay marked either way, for what lists them. */
  underlineSpelling(on: boolean): void {
    this.underlined = on;
    this.element.classList.toggle('vv-no-underlines', !on);
  }

  /** The element the author types in. */
  dom(): HTMLElement {
    return this.editor.view.dom;
  }

  /** Writes dictated text at the caret, in place of the selection: an edit like typing, which saves the same way. */
  insertDictation(text: string): boolean {
    if (!this.editor.isEditable) return false;
    const { from, to } = this.editor.state.selection;
    const before = this.editor.state.doc.textBetween(Math.max(0, from - 1), from, '\n', '\n');
    const joined = joinDictation(before, text);
    if (!joined) return false;
    return this.editor.chain().focus().insertContentAt({ from, to }, joined).run();
  }

  /**
   * Puts a quote with its source below it after the block the caret is in, so no sentence is split; an empty paragraph
   * gives way to it.
   */
  insertQuote(words: string, source: string, href: string): boolean {
    if (!this.editor.isEditable) return false;
    const { $from } = this.editor.state.selection;
    const top = $from.depth ? $from.node(1) : null;
    const empty = top?.type.name === 'paragraph' && !top.content.size;
    const at = empty ? { from: $from.before(1), to: $from.after(1) } : { from: $from.depth ? $from.after(1) : $from.pos, to: $from.depth ? $from.after(1) : $from.pos };
    const paragraph = (content: object): object => ({ type: 'paragraph', content: [content] });
    const content = [paragraph({ type: 'text', text: words }), paragraph({ type: 'text', text: source, marks: [{ type: 'link', attrs: { href } }] })];
    return this.editor.chain().focus().insertContentAt(at, { type: 'blockquote', content }).run();
  }

  /** Puts the caret at the end of the text and takes the focus now, as the author expects of a new part. */
  focus(): void {
    this.editor.commands.focus('end');
    // TipTap gives the focus on the next animation frame, which a window that is not on screen never
    // runs: the editor takes it here as well, so the caret is where the author will type either way.
    this.editor.view.focus();
  }

  destroy(): void {
    this.editor.destroy();
  }

  private json(): DocJson {
    return this.editor.getJSON() as DocJson;
  }
}

/** Where the top-level block with this id stands in the document, or null. */
/** A paragraph with nothing in it: the file never holds one. */
function emptyLine(node: ProseNode): boolean {
  return node.type.name === PARAGRAPH && node.content.size === 0;
}

function firstWritten(doc: ProseNode): ProseNode | null {
  let first: ProseNode | null = null;
  doc.forEach((node) => { if (!emptyLine(node)) first ??= node; });
  return first;
}

function cursorAt(block: ProseNode, offset: number): DraftCursor | null {
  const id: unknown = block.attrs[BLOCK_ID];
  return typeof id === 'string' ? { blockId: id, offset } : null;
}

/** The place right after a block: the end of its words, or 1 for one that has none to be in, as a scene break. */
function afterBlock(block: ProseNode): number {
  return Math.max(block.content.size, 1);
}

function blockRange(doc: ProseNode, blockId: string): { from: number; to: number } | null {
  let found: { from: number; to: number } | null = null;
  doc.forEach((node, offset) => {
    if (!found && node.attrs[BLOCK_ID] === blockId) found = { from: offset, to: offset + node.nodeSize };
  });
  return found;
}

/** Where a change to the paragraph written in the Vista goes in the document: over the blocks it had, or after the one it follows. */
function changeRange(doc: ProseNode, change: ParagraphChange): { from: number; to: number } | null {
  const { before, replaced } = change;
  if (replaced.length > 0) {
    const [first, last] = [replaced[0], replaced.at(-1)].map((id) => blockRange(doc, id ?? ''));
    return first && last ? { from: first.from, to: last.to } : null;
  }
  const at = before === 'start' ? 0 : before === 'end' ? doc.content.size : blockRange(doc, before.id)?.to;
  return at === undefined ? null : { from: at, to: at };
}

/** The text of the top-level block with this id. */
function textOfBlock(doc: ProseNode, blockId: string): string {
  let text = '';
  doc.forEach((node) => {
    if (node.attrs[BLOCK_ID] === blockId) text = hasWords(node) ? wordsOf(node).text : node.textContent;
  });
  return text;
}

function commentTransaction(state: EditorState, next: ProseNode, replaced: readonly CommentRange[]) {
  const first = replaced[0];
  const last = replaced.at(-1);
  if (!first || !last) return null;
  const { doc } = state;
  const start = positionOf(doc, first.blockId, first.start);
  const end = positionOf(doc, last.blockId, last.end);
  if (start === null || end === null) return null;
  const delta = next.content.size - doc.content.size;
  const replacementEnd = end + delta;
  if (replacementEnd >= start) {
    const splice = state.tr.replace(start, end, next.slice(start, replacementEnd));
    if (splice.doc.content.eq(next.content)) return splice;
  }
  // When the splice also changes paragraph structure, widen it only as far as the nodes differ.
  // Keep the accepted occurrence inside the step even when identical text makes the diff shorter.
  const diffStart = doc.content.findDiffStart(next.content);
  const diffEnd = doc.content.findDiffEnd(next.content);
  if (diffStart === null || !diffEnd) return null;
  const from = Math.min(start, diffStart);
  const to = Math.max(end, diffEnd.a, from - delta);
  return state.tr.replace(from, to, next.slice(from, to + delta));
}

/** Where a mention row points in its paragraph: its own range, or, for a row that only names a sentence (a retired
 *  phrase's place), that sentence where the paragraph tells it. The last item says the range is to be selected whole. */
function mentionRange(row: MentionRow, text: string): [number, number, boolean] {
  const told = row.start === 0 && row.end === 0 && row.sentence ? text.indexOf(row.sentence) : -1;
  return told >= 0 ? [told, told + row.sentence.length, true] : [row.start, row.end, false];
}
