// The prose editor: TipTap with paragraphs, headings, lists, quotes, tables, code, marks and read-only
// blocks. It never parses or serializes Markdown; it hands blocks and runs of text to the engine and
// takes them back.
import { type AnyExtension, Editor } from '@tiptap/core';
import Bold from '@tiptap/extension-bold';
import Italic from '@tiptap/extension-italic';
import Text from '@tiptap/extension-text';
import { Placeholder, UndoRedo } from '@tiptap/extensions';
import { Node as ProseNode } from '@tiptap/pm/model';
import { EditorState, type Transaction } from '@tiptap/pm/state';
import type { Block, BlockEdit } from '../engine/bindings';
import { BLOCK_ID, PARAGRAPH, type DocJson, blockOfEdit, docTexts, knownFixedOf, knownIdsOf, toDocJson, toEdits } from '../rules/writing/blocks';
import { newBlockId } from '../rules/ids';
import { scrollArea } from './insert-view';
import { DraftSlot } from './draft-slot';
import { type CanonRunOptions, CanonRuns } from './canon-runs';
import { ChatSelection } from './chat-selection';
import { KeptElsewhereExtension } from './kept-elsewhere';
import { RootMarksExtension } from './root-marks';
import { blockwise, renamed } from './blockwise';
import { ENGINE_BLOCKS, FixedBlock, IdentifiedParagraph, KeepFixedBlocks, UniqueBlockIds } from './nodes';
import { BlockKeys, type BlockKeysOptions } from './block-keys';
import { SceneBreaks } from './scene-breaks';
import { HalfWritten } from './half-written';
import { BlockHandles, type BlockHandlesOptions } from './block-handles';
import type { HandleHooks } from './block-handle-view';
import { BlockMarks } from './block-mark';
import { richExtensions } from './rich-nodes';
import { type MediaOptions, mediaExtensions } from './media-extensions';
import { VerseMode } from './verse';
import { NoteMarks } from './note-marks';
import { InsertBlocks, type InsertOptions } from './insert-menu';
import { EndsHere } from './ends-here';
import { Asks } from './asks';
import type { DrawnBlockOptions } from './drawn-node';
import { WorkMarks } from './work-marks';
import { ListenMarks } from './listen-marks';
import { type ListenHooks, ProseListening } from './prose-listening';
import { OutlineMarks } from './outline-marks';
import { ProseOutline } from './prose-outline';
import { MentionMarks } from './mention-marks';
import { ProseMentions } from './prose-mentions';
import { NormMarks } from './norm-marks';
import { ProseNorm } from './prose-norm';
import { undoDepth } from '@tiptap/pm/history';
import { ProseScenes } from './prose-scenes';
import { ProseSlots } from './prose-slots';
import { ProseParagraph } from './prose-paragraph';
import { ProseSelection } from './prose-selection';
import { ProseWriting } from './prose-writing';
import { type MenuHooks, ProseMenu } from './prose-menu';
import { CommentMarks } from './comment-marks';
import { ProseComments } from './prose-comments';
import { ProseDocument, ProseProposals } from './prose-proposals';
import { PassageMark } from './passage-mark';
import { OutsideMarks, markOutside } from './outside-marks';
import { TwoVersionsMarks, type VersionScreen, hideVersions, showVersions, versionsShown } from './two-versions-marks';
import type { VersionPlace } from '../rules/writing/two-versions';
import { markedBy } from './typed-marks';
import { UnknownNameMarks } from './unknown-name-marks';
import { SpellingMarks } from './spelling-marks';
import { ProseSpelling, type SpellingHooks } from './prose-spelling';

/** The air left under the line she writes when something takes the foot of the text. */
const CARET_AIR = 16;

export interface ProseEditorOptions extends MediaOptions, Omit<MenuHooks, 'files'> {
  element: HTMLElement;
  label: string;
  placeholder: string;
  /** Called when the author changes the text, never when a branch is loaded. */
  onEdit: () => void;
  onSelection: () => void;
  onComment: (id: string) => void;
  /** Called when the author ends a paragraph written in its place, with ↵ or, among lines, ⌘↵. Without it ↵ is a new line. */
  onEnd?: () => void;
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
  /** Whether only the text of this work goes out when it is published. */
  textOnly?: () => boolean;
  /** Whether the text is a part of the tree and not a document: what is not published says so there. */
  part?: () => boolean;
  /** Whether a hyphen at the start of a line is a line of dialogue, which its kind of writing opens with a dash. */
  dash?: () => boolean;
  /** The handle of each block, its «+» and its menu: on by default; `false` for a text that has none; `lockedWhy` says why the text cannot be moved now. */
  blocks?: false | { lockedWhy?: () => string | null; escapeBusy?: () => boolean; across?: HandleHooks['across']; addToRoot?: HandleHooks['addToRoot'] };
  /** Draws the fences Vivarium draws where there are no cards: the phone, which shows their reading form. */
  drawers?: DrawnBlockOptions['drawers'];
  /** A document that keeps dated notes: a paragraph all in italics is drawn as a note, in the third ink. */
  notes?: boolean;
  /** Undoes or redoes a scene the editor's history knows nothing of; whether there was one. */
  sceneHistory?: (redo: boolean, depth: number) => boolean;
  spelling?: SpellingHooks;
  mentionsChanged?: () => void;
  /** A root's page: how a run of links to the canon's scenes is said in one line, and what the line opens. */
  canonRuns?: CanonRunOptions;
  listen?: ListenHooks;
}

/** The menu that inserts a block, and the mark of the blocks that are not published in a part. */
function insertExtensions({ insert, blocks, part, textOnly }: ProseEditorOptions): AnyExtension[] {
  const menu = insert || blocks !== false ? [InsertBlocks.configure(insert ?? {})] : [];
  const asks = menu.length > 0 ? [...menu, Asks] : menu;
  return part ? [...asks, WorkMarks.configure({ part, textOnly: textOnly ?? (() => true) })] : asks;
}

/** Whether a change of scene of this text is taken away by joining its two scenes. */
function joinsScenes({ hasScenes, removeScene }: ProseEditorOptions): boolean {
  return (hasScenes?.() ?? false) && removeScene !== undefined;
}

/** The keys of a block: how a scene break is taken away and whether the scene's history holds it. */
function blockKeysOptions(options: ProseEditorOptions): Partial<BlockKeysOptions> {
  const removeBreak = (id: string): boolean => {
    const joins = joinsScenes(options);
    if (joins) options.removeScene?.(id);
    return joins;
  };
  return { removeBreak, sceneHistory: options.sceneHistory ?? (() => false), dash: options.dash ?? (() => false) };
}

/** The handles of the blocks from what the screen that holds the editor says of them. */
function blockHandlesOptions(options: ProseEditorOptions): Partial<BlockHandlesOptions> {
  return {
    enabled: options.blocks !== false,
    lockedWhy: () => (options.blocks ? options.blocks.lockedWhy?.() ?? null : null),
    escapeBusy: () => (options.blocks ? options.blocks.escapeBusy?.() ?? false : false),
    hasScenes: () => joinsScenes(options),
    removeBreak: (id) => options.removeScene?.(id),
    across: options.blocks ? options.blocks.across : undefined,
    addToRoot: options.blocks ? options.blocks.addToRoot : undefined,
    comment: options.insert?.comment,
    release: () => (options.part?.() ? options.textOnly?.() ?? true : null),
  };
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

  readonly comments: ProseComments;
  readonly listening: ProseListening;
  readonly mentions: ProseMentions;
  readonly menu: ProseMenu;
  readonly norm: ProseNorm;
  readonly outline: ProseOutline;
  readonly paragraph: ProseParagraph;
  readonly proposals: ProseProposals;
  readonly scenes: ProseScenes;
  readonly selection: ProseSelection;
  readonly slots: ProseSlots;
  readonly spelling: ProseSpelling;
  readonly writing: ProseWriting;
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
  private readonly mentionsChanged: (() => void) | undefined;
  private readonly listen: ProseEditorOptions['listen'];
  /** The blocks as the file held them when they were read or last saved. */
  private inFile: readonly (Block | BlockEdit)[] = [];

  constructor(options: ProseEditorOptions) {
    this.element = options.element;
    this.selectionChanged = options.onSelection;
    this.listen = options.listen;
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
      onTransaction: ({ transaction }) => this.trackTransaction(transaction),
      onUpdate: () => {
        if (!this.suppressEdit) options.onEdit();
      },
    });
    this.norm = new ProseNorm(this.editor, this.element, { quietly: (edit) => this.quietly(edit), held: () => this.nowInFile(this.edits()) });
    this.comments = new ProseComments(this.editor);
    this.outline = new ProseOutline(this.editor);
    this.paragraph = new ProseParagraph(this.editor, { blocks: () => this.heldBlocks(), edits: () => this.edits(), inFile: () => this.inFile });
    this.proposals = this.proposalsPart();
    this.listening = new ProseListening(this.editor, this.element, options.listen);
    this.mentions = new ProseMentions(this.editor, options.mentionsChanged !== undefined);
    this.scenes = new ProseScenes(this.editor, this.element, (edit) => this.quietly(edit));
    this.selection = new ProseSelection(this.editor, this.element);
    this.slots = new ProseSlots(this.editor, (edit) => this.quietly(edit));
    this.spelling = new ProseSpelling(this.editor, this.element, options.spelling);
    this.writing = new ProseWriting(this.editor, this.scenes);
    this.menu = new ProseMenu(this.editor, this.spelling, { rootsAt: options.rootsAt, plain: options.plain, files: options.media?.allowed });
    HELD.set(this.editor.view.dom, this);
  }

  private proposalsPart(): ProseProposals {
    return new ProseProposals(this.editor, {
      quietly: (edit) => this.quietly(edit),
      load: (blocks) => this.load(blocks),
      spliced: (blocks) => {
        this.fileHolds(blocks);
        this.paragraph.follow(blocks);
      },
      placements: () => this.comments.placements(),
    });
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
      ...mediaExtensions(options),
      markedBy(Bold, '**', '__'),
      markedBy(Italic, '*', '_'),
      ...richExtensions(drawersOf(options)),
      UndoRedo,
      VerseMode,
      BlockKeys.configure(blockKeysOptions(options)),
      SceneBreaks,
      ...insertExtensions(options),
      ...(options.onEnd ? [EndsHere.configure({ ends: options.onEnd })] : []),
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

  /** Makes an edit of the app's own, which is neither saved as the author's nor counted as typed, even when it fails halfway. */
  private quietly(edit: () => void): void {
    this.suppressEdit = true;
    try {
      edit();
    } finally {
      this.suppressEdit = false;
    }
  }

  private trackTransaction(transaction: Transaction): void {
    if (!transaction.docChanged) return;
    if (!this.suppressEdit && transaction.getMeta('history$') === undefined && transaction.getMeta('addToHistory') !== false) this.typed += 1;
    this.listen?.edited();
    this.spelling.edited(transaction);
    this.mentionsChanged?.();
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
    this.fileHolds(blocks);
    this.reveal();
    this.spelling.loaded();
    this.selectionChanged();
    this.mentionsChanged?.();
    this.paragraph.follow(blocks);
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
      this.quietly(() => view.dispatch(tr.setMeta('addToHistory', false).setMeta(ENGINE_BLOCKS, true)));
      if (!this.editor.state.doc.content.eq(next.content)) {
        this.load(blocks);
        return;
      }
    }
    this.fileHolds(blocks);
    this.selectionChanged();
    this.paragraph.follow(blocks);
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
    this.nowInFile(edits);
    this.paragraph.saved(edits);
  }

  private fileHolds(blocks: readonly Block[]): void {
    this.known = knownIdsOf(blocks);
    this.knownFixed = knownFixedOf(blocks);
    this.nowInFile(blocks);
  }

  private nowInFile(blocks: readonly (Block | BlockEdit)[]): void {
    this.inFile = blocks;
    this.mentions.rebase(blocks);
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

  /** A local store operation keeps its editor revision still until the receipt arrives. */
  setEditable(editable: boolean): void {
    this.editor.setEditable(editable, false);
    this.paragraph.editable(editable);
  }

  /** The text has just lost `taken` points of room at its foot: the line she is writing comes up with it, if it was in sight. */
  keepCaret(taken: number): void {
    const { view } = this.editor;
    const area = scrollArea(view.dom);
    if (!area) return;
    const hidden = Math.ceil(view.coordsAtPos(view.state.selection.head).bottom + CARET_AIR - area.getBoundingClientRect().bottom);
    if (hidden > 0 && hidden <= taken + CARET_AIR) area.scrollTop += hidden;
  }

  /** The caret's own place takes the keyboard again, with its selection as it was. */
  focusCaret(): void {
    this.editor.view.focus();
  }

  /**
   * Gives the blocks the names the engine has for them now that it has read the file again: `blocks` is what the file holds, and
   * the next save writes what the editor holds over it. The text, the caret and the undo history stay as they are.
   */
  renumber(blocks: readonly Block[]): void {
    const { state, view } = this.editor;
    const file = ProseNode.fromJSON(this.editor.schema, toDocJson(blocks, newBlockId));
    this.quietly(() => view.dispatch(renamed(state.tr, state.doc, file, newBlockId).setMeta('addToHistory', false).setMeta(ENGINE_BLOCKS, true)));
    this.fileHolds(blocks);
  }

  isEditable(): boolean {
    return this.editor.isEditable;
  }

  /** The element the author types in. */
  dom(): HTMLElement {
    return this.editor.view.dom;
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
