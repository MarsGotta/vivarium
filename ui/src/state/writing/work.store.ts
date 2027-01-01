import { Injectable, effect, inject, signal, untracked } from '@angular/core';
import { es, fill } from '../../copy/es';
import type { ChatPlace, BranchNode, BranchView, MentionRow, PlaceKind, WorkView } from '../../engine/bindings';
import { Engine } from '../../engine/engine.service';
import type { ProseEditor } from '../../editor/prose-editor';
import { documentName } from '../../rules/documents/outline-views';
import { Notices } from '../base/notices.store';
import { EditorBridge } from './editor-bridge';
import { EditorSessionStore, type Loaded } from './editor-session.store';
import { ResumeStore } from './resume.store';
import { TreeStore } from './tree.store';
import { VisitStore } from './visit.store';
import { OpenWorkStore } from '../tree/open-work.store';
import { PracticeStore } from '../voice/practice.store';
import { RootStore } from '../roots/root.store';
import { NewRootStore } from '../roots/new-root.store';

/** Words quoted from the material: what they say, where they come from and the link that leads back there. */
export interface Quotation {
  readonly words: string;
  readonly source: string;
  readonly path: string;
}

/** Something to do in the editor once it shows the part it is for. */
export interface Errand {
  readonly branchId: string;
  readonly run: (editor: ProseEditor) => void;
}

/** What the workspace is asked to put in its centre: a place of the work, a root, the close of a part's cycle, or whatever holds a form she left half filled in. */
export type PlaceRequest = { place: { kind: PlaceKind; id: string } } | { rootId: string } | { close: string } | { passage: ChatPlace; byItself: boolean; missed: () => void } | { form: () => Promise<unknown> };

/** Going from place to place in the open work, and what the editor or the workspace is asked to show on arriving. */
@Injectable({ providedIn: 'root' })
export class WorkStore {
  private readonly engine = inject(Engine);
  private readonly roots = inject(RootStore);
  private readonly form = inject(NewRootStore);
  private readonly open = inject(OpenWorkStore);
  private readonly bridge = inject(EditorBridge);
  private readonly session = inject(EditorSessionStore);
  private readonly resume = inject(ResumeStore);
  private readonly tree = inject(TreeStore);
  private readonly practice = inject(PracticeStore);
  private readonly visit = inject(VisitStore);
  private readonly notices = inject(Notices);

  /** The part on its way to the editor: the one she asked for last. */
  readonly openingPart = signal<string | null>(null);
  /** The latest opening, done or on its way: the next one waits for it. */
  private opening: Promise<boolean> = Promise.resolve(true);
  /** A note of the Cuaderno she asked for is on its way. */
  readonly openingNote = signal(false);
  private readonly oldNote = signal<string | null>(null);
  /** An old note about who knows what that she asked to read, or '' for any of them; Quién sabe qué takes it. */
  readonly knowledgeRequest = this.oldNote.asReadonly();
  private readonly placeAsked = signal<PlaceRequest | null>(null);
  /** What the workspace is asked to put in its centre; it takes it once it does. */
  readonly openRequest = this.placeAsked.asReadonly();
  private readonly mention = signal<{ loaded: Loaded; row: MentionRow } | null>(null);
  readonly mentionDestination = this.mention.asReadonly();
  private readonly errand = signal<Errand | null>(null);
  /** What the editor is asked to do once it shows its part: the part's own editor may still be on its way. */
  readonly editorErrand = this.errand.asReadonly();
  private readonly words = signal<{ loaded: Loaded; quote: string; byItself: boolean; missed: () => void } | null>(null);
  /** Words the editor is asked to select once it shows the part; `missed` is told when it does not say them. */
  readonly quoteDestination = this.words.asReadonly();

  constructor() {
    this.session.standBeside({ shown: (view) => { if (view) this.clearDestinations(); } });
    this.followRootForm();
  }

  /** Takes her to the new root's form she left half filled in, when the roots are asked for it. */
  private followRootForm(): void {
    effect(() => {
      const asked = this.form.formAsked();
      if (!asked) return;
      const { kind, group, word } = asked.start;
      untracked(() => void this.openRequested(asked.work, { form: () => this.enterRoots(async () => this.form.prepare(kind, group, word)) }));
    });
  }

  private clearDestinations(): void {
    this.mentionReached();
    this.quoteReached();
    this.errandTaken();
  }

  /** The editor has taken what was asked of it. */
  errandTaken(): void {
    this.errand.set(null);
  }

  /** Asks the editor to do `run` in the part. False when another thing stands in its place. */
  private sendToEditor(branchId: string, run: Errand['run']): boolean {
    if (this.session.loaded()?.view.id !== branchId || this.roots.active()) return false;
    this.errand.set({ branchId, run });
    return true;
  }

  /** The editor is at the mention it was asked to go to. */
  mentionReached(): void {
    this.mention.set(null);
  }

  /** The editor has looked for the words it was asked to select. */
  quoteReached(): void {
    this.words.set(null);
  }

  /** Opens a part she chose in the editor, once `leave` has let go of what stood in its place. */
  async openBranch(id: string, leave = () => this.roots.leave()): Promise<void> {
    const work = this.open.work();
    if (!await this.tryOpenBranch(id, leave) && work) this.sayUnopened(work, id);
  }

  /**
   * As `openBranch`, saying nothing: false when the part cannot be read. A press while another part is on its way, or while the
   * text is being saved, waits for it; of several only the last is carried out. While a part is published it does nothing.
   */
  tryOpenBranch(id: string, leave = () => this.roots.leave()): Promise<boolean> {
    const work = this.open.work();
    if (!work || this.session.isPublishing()) return Promise.resolve(true);
    if (this.openingPart() === id) return this.opening;
    this.openingPart.set(id);
    this.opening = this.openInTurn(work.id, id, this.opening, leave);
    return this.opening;
  }

  private async openInTurn(workId: string, id: string, before: Promise<boolean>, leave: () => void): Promise<boolean> {
    await before;
    const wanted = (): boolean => this.openingPart() === id && this.open.id() === workId;
    try {
      if (!await this.session.untilEditorFree() || !wanted()) return true;
      // The part already in front stays on screen: hiding it would lose the height she was at.
      if (this.session.loaded()?.view.id !== id) this.bridge.editor?.hide();
      await this.session.settled(async () => {
        this.resume.end();
        const view = await this.engine.openBranch(workId, id);
        this.session.show(view, this.sinceInFront(view));
        leave();
      });
      return true;
    } catch {
      return false;
    } finally {
      if (this.openingPart() === id) this.openingPart.set(null);
      this.bridge.editor?.reveal();
    }
  }

  /** A part she chose could not be read: what was in front stays there, and she is told. */
  private sayUnopened({ nodes, documents }: WorkView, id: string): void {
    const kind = documents.find((one) => one.id === id)?.kind;
    const node = nodes.find((one) => one.id === id);
    const title = kind ? documentName(documents, kind) : node?.name ?? node?.label ?? id;
    this.notices.say({ text: fill(es.library.openFailed, { title }) });
  }

  /**
   * How a part just read is shown: the one already in front stays as she left it, with its caret and what she can undo, and what
   * its file gained meanwhile comes in as a change of another program does.
   */
  private sinceInFront(view: BranchView): boolean | 'outside' {
    const loaded = this.session.loaded();
    if (loaded?.view.id !== view.id) return false;
    return loaded.revision === view.revision ? true : 'outside';
  }

  /**
   * The text takes the centre again from a root, the form of a new one, the Cuaderno or the templates. Its editor is made anew, so the
   * open part is always read again: what was read when it was opened is old once she has written in it, or another program has. One
   * deleted meanwhile gives its place to the part beside it.
   */
  async backToText(leave = () => this.roots.leave()): Promise<void> {
    // A part she has just pressed is the text she means.
    const open = this.openingPart() ?? this.session.loaded()?.view.id;
    if (open === undefined) {
      await this.enterRoots(async () => leave());
      return;
    }
    const work = this.open.work();
    if (await this.tryOpenBranch(open, leave)) return;
    if (open === this.session.loaded()?.view.id && await this.tree.leaveGone()) await this.backToText(leave);
    else if (work) this.sayUnopened(work, open);
  }

  /** Opens what the Settings window, or the question on closing, asked for in `workId`: that work first when another is open or none is, then the place. */
  async openRequested(workId: string, request: PlaceRequest): Promise<void> {
    if (await this.reach(workId)) this.askPlace(request);
  }

  /** Asks the workspace to put a place of the open work in its centre. */
  askPlace(request: PlaceRequest): void {
    this.placeAsked.set(request);
  }

  /** The workspace has taken what was asked of it. */
  placeTaken(): void {
    this.placeAsked.set(null);
  }

  /** Stands in `workId`, closing the work that is open when it is another. False when it could not be reached. */
  async reach(workId: string): Promise<boolean> {
    if (this.open.id() === workId) return true;
    // The practice guide stands in the workspace this work takes with it: what she typed there is saved first.
    if (!await this.practice.settle()) return false;
    if (this.open.work()) await this.visit.closeWork();
    await this.visit.openWork(workId);
    return this.open.id() === workId;
  }

  /** Opens a part and takes the editor to the paragraph at `block`, with `sentence` selected when the paragraph tells it. */
  async openBranchAt(id: string, block: number, sentence = ''): Promise<void> {
    await this.openBranch(id);
    const loaded = this.session.loaded();
    if (loaded?.view.id !== id || this.roots.active()) return;
    this.mention.set({
      loaded,
      row: { branchId: id, revision: loaded.revision, location: '', sentence, formerName: null, excerpt: null, paragraph: block, start: 0, end: 0 },
    });
  }

  /** Opens a part or a document and takes the editor to the words `quote`, when it has one: `byItself` without her click. */
  async openBranchAtQuote(id: string, quote: string | null, byItself: boolean, missed: () => void): Promise<void> {
    await this.openBranch(id);
    const loaded = this.session.loaded();
    if (quote === null || loaded?.view.id !== id || this.roots.active()) return;
    this.words.set({ loaded, quote, byItself, missed });
  }

  /**
   * Puts a quote in the open part, after the caret. When something stands in its place the text comes back first: its editor is
   * made anew, with no caret of hers, so the quote goes at the end.
   */
  async quoteIntoPart({ words, source, path }: Quotation): Promise<void> {
    const id = this.session.loaded()?.view.id;
    if (id === undefined) return;
    const anew = this.roots.active();
    if (anew) await this.backToText();
    const unquoted = (): void => void this.notices.say({ text: es.material.quoteFailed });
    const sent = this.sendToEditor(id, (editor) => {
      if (anew) editor.focus();
      if (!editor.writing.quote(words, source, path)) unquoted();
    });
    if (!sent) unquoted();
  }

  /** Opens a part, when it is not in front, and takes the editor to its scene number `index`. */
  async openScene(node: BranchNode, index: number): Promise<void> {
    if (this.session.loaded()?.view.id !== node.id || this.roots.active()) await this.activate(node);
    this.sendToEditor(node.id, (editor) => editor.scenes.reveal(index));
  }

  async openMentionBranch(row: MentionRow): Promise<void> {
    await this.openBranch(row.branchId);
    const loaded = this.session.loaded();
    if (loaded?.view.id === row.branchId && loaded.revision === row.revision && !this.roots.active()) {
      this.mention.set({ loaded, row });
    }
  }

  /**
   * The Cuaderno takes the place of the editor once it is saved, with one entry opened when asked. An entry it does not show, an old
   * note about who knows what, is read in Quién sabe qué.
   */
  async openNotebook(entry: string | null = null, section: string | null = null): Promise<void> {
    this.openingNote.set(entry !== null);
    try {
      if (entry !== null && await this.readInKnowledge(entry)) return;
      await this.enterRoots(async () => this.roots.openNotebook(entry, section));
    } finally {
      this.openingNote.set(false);
    }
  }

  /** Asks the workspace for Quién sabe qué at an old note of its own. False when the entry is not one of them. */
  async readInKnowledge(entry: string): Promise<boolean> {
    const work = this.open.id();
    if (!work) return false;
    const kept = await this.engine.knowledgeView(work).then((notes) => notes.some((note) => note.id === entry), () => false);
    if (kept && this.open.id() === work) this.oldNote.set(entry);
    return kept;
  }

  /** Asks for Quién sabe qué at the old notes, whichever they are. */
  askOldNotes(): void {
    this.oldNote.set('');
  }

  /** Quién sabe qué has taken what was asked of it. */
  knowledgeTaken(): void {
    this.oldNote.set(null);
  }

  /** Opens a root in the centre. False when what stands there could not be left. */
  openMentionRoot(id: string): Promise<boolean> {
    return this.enterRoots(() => this.roots.open(id));
  }

  /** As `openMentionRoot`, saying nothing: false when the root cannot be read. */
  async tryOpenRoot(id: string): Promise<boolean> {
    let there = true;
    await this.enterRoots(async () => { there = await this.roots.tryOpen(id); });
    return there;
  }

  /** A root or template takes the place of the branch once the current editor is saved. False when it could not, and `action` was not run. */
  async enterRoots(action: () => Promise<void>): Promise<boolean> {
    return this.session.settled(async () => {
      this.resume.end();
      await action();
    });
  }

  /** A row was chosen: containers open out, and the branch opens in the editor. */
  async activate(node: BranchNode): Promise<void> {
    if (node.container) this.tree.expand(node.id);
    // A group with no file of its own has no text to open: choosing it only unfolds it.
    if (node.headless) return;
    // The part the resume offered is the one already open, and the author chose it in the tree: that only ends the offer. Reading it
    // again would close a version being read. A re-read the app asks for itself (the close of a cycle) is
    // never skipped, so it always shows what the engine wrote.
    if (this.resume.offered() !== null && this.session.loaded()?.view.id === node.id && !this.roots.active() && !this.session.occupied()) {
      this.resume.end();
      return;
    }
    await this.openBranch(node.id);
  }
}
