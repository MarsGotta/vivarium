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
import { EditorState, type Transaction } from '@tiptap/pm/state';
import { DocAttrStep } from '@tiptap/pm/transform';
import { DecorationSet } from '@tiptap/pm/view';
import type { Block, BlockEdit, DraftCursor, CommentCard, CommentEditState, CommentPlacement, CommentRange, MentionDraft, MentionParagraph, MentionRow, NormSlip, SpellingRange } from '../engine/bindings';
import { textOffset } from '../engine/offsets';
import { BLOCK_ID, FIXED, PARAGRAPH, type DocJson, blockKey, blockOfEdit, docTexts, knownFixedOf, knownIdsOf, toDocJson, toEdits } from '../rules/blocks';
import { joinDictation } from '../rules/dictation';
import { tidyRanges } from '../rules/quote';
import { newBlockId } from '../rules/ids';
import { HeldParagraph, type ParagraphChange, type ParagraphPlace } from '../rules/held-paragraph';
import { DRAFT_SLOT, DraftSlot, afterBlockWidget, draftWidget } from './draft-slot';
import { type CanonRunOptions, CanonRuns } from './canon-runs';
import { CHAT_SELECTION, ChatSelection } from './chat-selection';
import { blockwise } from './blockwise';
import { ENGINE_BLOCKS, FixedBlock, IdentifiedParagraph, KeepFixedBlocks, UniqueBlockIds } from './nodes';
import { BlockKeys, type BlockKeysOptions } from './block-keys';
import { BlockHandles, type BlockHandlesOptions } from './block-handles';
import type { HandleHooks } from './block-handle-view';
import { richExtensions } from './rich-nodes';
import { richWords } from '../rules/rich';
import { MediaBlock } from './media-block';
import { MediaFiles, pickMedia, sayQuietly } from './media-files';
import { mediaUrl } from '../engine/media';
import { VerseMode } from './verse';
import { NoteMarks } from './note-marks';
import { SlashMenu, type SlashOptions } from './slash-menu';
import { TableTools } from './table-tools';
import { LISTEN_KEY, ListenMarks, type ListenMarksState, type Sentence, hasListenText, sentencesOf } from './listen-marks';
import { OUTLINE_KEY, OutlineMarks, type BlockLink, outlineDecorations, textBlocks, type TextBlock } from './outline-marks';
import { MENTION_KEY, MentionMarks, type MentionGroup, mentionBlocks, mentionDecoration, mentionDecorations, replaceMentions, undrawnBlocks } from './mention-marks';
import { NORM_KEY, NormMarks, fixTransaction, normChange, normDecorations } from './norm-marks';
import { closeHistory, undoDepth } from '@tiptap/pm/history';
import { COMMENT_KEY, CommentMarks, mapAnchor, placementsOf, positionOf, quoteIn, rangesOf, readAnchors } from './comment-marks';
import { hasWords, positionOfOffset, wordsOf } from './block-text';
import type { EditorWords } from '../rules/screen';
import { editorWords, markQuote, selectQuote } from './screen-words';
import { PassageMark } from './passage-mark';

import { UNKNOWN_NAME_KEY, UnknownNameMarks, unknownNameDecorations } from './unknown-name-marks';
import { SPELLING_KEY, SpellingChanges, SpellingMarks, spellingTargets, type PositionedParagraph, type SpellingTarget } from './spelling-marks';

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
  /** Called by «Cambio de escena» of the «/» menu. */
  newScene?: () => void;
  /** Whether the part shown holds scenes: its scene break is a rule, so the «/» menu does not offer a second one. */
  hasScenes?: () => boolean;
  /**
   * What the «/» menu offers beyond the blocks: whether the text is a part's prose (PropEstados: text, quote, scene, comment and
   * a draft) rather than a document (every block), what comments a line, and the draft asked for here with whether it can be.
   */
  slash?: { prose: () => boolean; comment?: () => void; draft?: { run: () => void; can: () => boolean } };
  /**
   * Pictures, sounds and films: the work the text is in (none for a document of the space), the document it is, whether the text
   * takes them (a part of the novel does not), and how a file is copied in beside the document.
   */
  media?: { workId: () => string | null; owner: () => string | null; allowed: () => boolean; add: (name: string, bytes: Uint8Array) => Promise<string> };
  /** The handle of each block, its «+» and its menu: on by default; `false` for a text that has none; `lockedWhy` says why the text cannot be moved now. */
  blocks?: false | { lockedWhy?: () => string | null; escapeBusy?: () => boolean; across?: HandleHooks['across'] };
  /** A document that keeps dated notes: a paragraph all in italics is drawn as a note, in the third ink. */
  notes?: boolean;
  /** Undoes or redoes a scene the editor's history knows nothing of; whether there was one. */
  sceneHistory?: (redo: boolean, depth: number) => boolean;
  spelling?: {
    open: (target: SpellingTarget) => void;
    edited: (loaded?: boolean) => void;
    /** A touch screen: pressing a marked word opens the menu, as a right click does on the Mac. */
    tap?: boolean;
  };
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

/** The «/» menu's options from what the screen that holds the editor says of its text. */
function slashOptions(options: ProseEditorOptions): Partial<SlashOptions> {
  const { slash } = options;
  return {
    scene: options.newScene ?? (() => undefined),
    context: () => ({
      scenes: options.hasScenes?.() ?? false,
      prose: slash?.prose() ?? false,
      comment: Boolean(slash?.comment),
      draft: slash?.draft ? slash.draft.can() : null,
      media: options.media?.allowed() === true,
    }),
    comment: slash?.comment ?? (() => undefined),
    draft: slash?.draft?.run ?? (() => undefined),
  };
}

/** The keys of a block: how a scene break is taken away and whether the scene's history holds it. */
function blockKeysOptions(options: ProseEditorOptions): Partial<BlockKeysOptions> {
  return { removeBreak: options.removeScene ?? (() => undefined), sceneHistory: options.sceneHistory ?? (() => false) };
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
    convertKinds: () => ((options.slash?.prose() ?? false) ? ['text', 'quote'] : ['text', 'h1', 'bullet', 'quote']),
  };
}

/** The small editor in which a paragraph of this document is being written, in the document's Vista. */
export interface ParagraphWriter {
  /** The document can, or cannot, be typed into now: neither can the paragraph. */
  editable: (on: boolean) => void;
  /** The paragraph is no longer in the document, or its place is not sure: there is nothing to write it into. */
  lost: () => void;
}

export class ProseEditor {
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
  }

  private extensions(options: ProseEditorOptions): AnyExtension[] {
    const { listen, spelling } = options;
    return [
      ProseDocument,
      Text,
      IdentifiedParagraph,
      FixedBlock.configure({ open: options.scene ?? null }),
      ...this.mediaExtensions(options),
      Bold,
      Italic,
      ...richExtensions(),
      UndoRedo,
      VerseMode,
      BlockKeys.configure(blockKeysOptions(options)),
      SlashMenu.configure(slashOptions(options)),
      BlockHandles.configure(blockHandlesOptions(options)),
      TableTools,
      UniqueBlockIds,
      KeepFixedBlocks,
      NormMarks,
      UnknownNameMarks,
      ...(spelling ? [SpellingMarks.configure({ open: spelling.open, ...(spelling.tap ? { tap: true } : {}) })] : []),
      ...(options.mentionsChanged ? [MentionMarks] : []),
      ...(options.notes ? [NoteMarks] : []),
      OutlineMarks,
      ...(listen ? [ListenMarks.configure({ jump: listen.jump })] : []),
      ChatSelection,
      PassageMark,
      DraftSlot,
      ...(options.canonRuns ? [CanonRuns.configure({ run: options.canonRuns })] : []),
      CommentMarks.configure({ select: options.onComment }),
      Placeholder.configure({ placeholder: options.placeholder }),
    ];
  }

  /** The block of a picture, sound or film, and the files that reach the text: where the text can say what its document is. */
  private mediaExtensions(options: ProseEditorOptions): AnyExtension[] {
    const media = options.media;
    if (!media) return [];
    const url = (path: string): string | null => {
      const owner = media.owner();
      return owner === null ? null : mediaUrl(media.workId(), owner, path);
    };
    return [MediaBlock.configure({ url }), MediaFiles.configure({ allowed: media.allowed, add: media.add, say: sayQuietly, owner: media.owner })];
  }

  /** Opens the file picker of «/» «Imagen o archivo»: what is chosen goes where the caret is. */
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
    const { $head } = this.editor.state.selection;
    if (!$head.depth) return null;
    const doc = this.editor.state.doc;
    const at = $head.index(0);
    const block = doc.child(at);
    const id: unknown = block.attrs[BLOCK_ID];
    // A line the author just opened is not in the file yet: the scene starts after the block before it.
    const fresh = typeof id === 'string' && !this.known.has(id) && block.content.size === 0;
    const chosen = fresh && at > 0 ? doc.child(at - 1) : block;
    const chosenId: unknown = chosen.attrs[BLOCK_ID];
    return chosen.type.name !== FIXED && typeof chosenId === 'string' ? chosenId : null;
  }

  /** Whether a scene break stands right after the block the cursor is in: a second one would touch it. */
  breakFollowsCaret(): boolean {
    const { $head } = this.editor.state.selection;
    if (!$head.depth) return false;
    const next = this.editor.state.doc.maybeChild($head.index(0) + 1);
    return next?.type.name === FIXED && next.attrs['rule'] === true;
  }

  /** Scrolls the divider of a scene into view; the first scene has its place at the top of the text. */
  revealScene(index: number): void {
    const divider = this.element.querySelector<HTMLElement>(`.vv-scene[data-scene="${index}"]`);
    (divider ?? this.element).scrollIntoView({ block: 'start' });
  }

  draftCursor(): DraftCursor | null {
    const { $head } = this.editor.state.selection;
    const block = $head.depth ? $head.node(1) : $head.nodeAfter ?? $head.nodeBefore;
    const id: unknown = block?.attrs[BLOCK_ID];
    if (typeof id !== 'string') return null;
    return { blockId: id, offset: $head.depth ? textOffset($head.before(1), $head.pos) : 0 };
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
    const [edit] = toEdits({ type: 'doc', content: [node] }, known, newBlockId);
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

  selectionPoint(): { top: number; left: number } | null {
    const selection = this.listenSelection();
    return selection ? this.editor.view.coordsAtPos(selection.from) : null;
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

  commentSelection(): { ranges: CommentRange[]; quote: string; top: number; left: number } | null {
    if (!this.editor.isEditable) return null;
    const { doc, selection } = this.editor.state;
    const { from, to } = selection;
    const ranges = rangesOf(doc, from, to);
    if (!ranges.length) return null;
    const point = this.editor.view.coordsAtPos(from);
    return { ranges, quote: quoteIn(doc, from, to), top: point.top, left: point.left };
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

  focusCaret(): void {
    this.editor.view.focus();
  }

  /** Bold or italic on the selection, as the shortcuts do, leaving the selection where it is. */
  toggleMark(mark: 'bold' | 'italic'): void {
    const chain = this.editor.chain();
    (mark === 'bold' ? chain.toggleBold() : chain.toggleItalic()).run();
  }

  /** Draws a check's slips as wavy underlines, the one `current` names (by position in the list) apart and in view. A decoration, not an edit: nothing is saved or undone. */
  markNorm(slips: readonly NormSlip[], current: number | null = null): void {
    const set = normDecorations(this.editor.state.doc, slips, current);
    this.editor.view.dispatch(this.editor.state.tr.setMeta(NORM_KEY, set));
    if (current !== null) this.element.querySelector('.vv-norm-current')?.scrollIntoView({ block: 'center' });
  }

  /** Takes the underlines away. */
  clearNorm(): void {
    this.editor.view.dispatch(this.editor.state.tr.setMeta(NORM_KEY, DecorationSet.empty));
  }

  /** The slip as it reads and as its fix would make it read. */
  normChange(slip: NormSlip): { before: string; after: string } | null {
    return normChange(this.editor.state.doc, slip);
  }

  normCommentPlacements(slips: readonly NormSlip[]): CommentPlacement[] {
    const { state } = this.editor;
    const anchors = COMMENT_KEY.getState(state)?.anchors ?? [];
    if (!anchors.length) return [];
    const tr = fixTransaction(state, slips);
    return placementsOf(tr.doc, anchors.map((anchor) => mapAnchor(anchor, tr)));
  }

  /** Applies a fix as one undo step. The file is already written, so this is not a new edit to save.
   * The undo group is closed right after so a later keystroke starts its own — one undo never takes
   * back what the author typed after a fix. */
  applyNormFix(slips: readonly NormSlip[]): void {
    const tr = fixTransaction(this.editor.state, slips);
    this.suppressEdit = true;
    this.editor.view.dispatch(tr);
    this.editor.view.dispatch(closeHistory(this.editor.state.tr));
    this.suppressEdit = false;
    this.setMentionBase(this.edits());
    // The fix button is gone now; give the editor the focus back so the author's Command-Z reaches
    // its undo handler instead of falling on whatever held the button.
    this.editor.view.focus();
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
