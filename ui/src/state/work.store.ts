import { Injectable, computed, effect, inject, signal, type WritableSignal } from '@angular/core';
import type { AddOption, ArchivedBranch, ChatPlace, Block, BlockEdit, BranchMove, BranchNode, BranchStatus, BranchView, CommentAction, CommentCard, CommentReceipt, CopyReceipt, DeletedFile, Follow, MentionRow, MetricsDraft, NamedOutcome, OutputsReceipt, OutsideChange, OutsideFile, PartCoverView, PlaceKind, PublicationChange, PublishReceipt, RootSummary, SceneAction, SceneReceipt, TreeEdit, VersionInfo, VersionList, WhereWeAre, WorkView, SpeciesView } from '../engine/bindings';
import { speak } from '../copy/words';
import { chainOf } from '../rules/level-words';
import { EngineError } from '../engine/client';
import { Engine } from '../engine/engine.service';
import { AUTOSAVE_MS, type SaveResult, SaveScheduler, WINDOW_TIMERS } from '../rules/autosave';
import { movedNodes } from '../rules/outside-files';
import { OutsideQueue } from '../rules/outside-queue';
import { TypingSignal } from '../rules/typing-signal';
import { ancestorsOf, placeToResume, visibleNodes } from '../rules/tree';
import { NOW, versionName, versionRows, type VersionRow } from '../rules/versions';
import { EditorBridge } from './editor-bridge';
import { VoiceStore } from './voice.store';
import { HeldForms } from './held-forms';
import { PracticeStore } from './practice.store';
import { RootStore } from './root.store';
import { SpaceStore } from './space.store';
import { bytesOf } from '../engine/media-bytes';
import { documentName } from '../rules/outline-views';
import { leaveField } from '../shared/leave-field';

export type SaveState = 'saved' | 'unsaved';
type ReviewResult = 'done' | 'stale' | 'failed' | 'pending';

/** A branch shown in the editor; a new object each time it is loaded, so the editor knows to show it. */
export class Loaded {
  readonly view: BranchView;
  readonly readingMinutes: WritableSignal<number>;
  /** The planned delivery day of the branch, as the engine last wrote or read it. */
  readonly planned: WritableSignal<string | null>;
  /** The header image above the part's text: no part of the prose, so it can change on any part. */
  readonly cover: WritableSignal<PartCoverView | null>;
  /** Whether its text changed after she approved it, and she has not said yet what it is now. */
  readonly reopened: WritableSignal<boolean>;
  private readonly held: Set<string>;
  private now: string;

  constructor(view: BranchView) {
    this.view = view;
    this.readingMinutes = signal(view.readingMinutes);
    this.planned = signal(view.planned);
    this.cover = signal(view.cover);
    this.reopened = signal(view.reopened);
    this.held = new Set([view.revision]);
    this.now = view.revision;
  }

  /** A token for the bytes the file holds, as this branch was last read or saved. */
  get revision(): string {
    return this.now;
  }

  set revision(revision: string) {
    this.now = revision;
    this.held.add(revision);
  }

  /** The same text and what is known of it, at the place its file has now. */
  movedTo(id: string): Loaded {
    const loaded = new Loaded({ ...this.view, id });
    for (const revision of this.held) loaded.held.add(revision);
    loaded.now = this.now;
    loaded.readingMinutes.set(this.readingMinutes());
    loaded.planned.set(this.planned());
    loaded.cover.set(this.cover());
    return loaded;
  }

  /** Whether the file held these bytes since the branch was loaded: the editor numbers its blocks the same way since then. */
  heldSinceRead(revision: string): boolean {
    return this.held.has(revision);
  }
}

/** What the workspace is asked to put in its centre: a place of the work, a root, the close of a part's cycle, or whatever holds a form she left half filled in. */
export type PlaceRequest = { place: { kind: PlaceKind; id: string } } | { rootId: string } | { close: string } | { passage: ChatPlace; byItself: boolean; missed: () => void } | { form: () => Promise<unknown> };

/** The author's text and the file disagree: another program changed the file. */
export interface Conflict {
  /** When the other program last changed the file, in seconds since 1970. */
  modifiedAt: number;
  /** The other program's version the question presents: the file as it was when the question last read it; null when it could not be read. */
  theirs: BranchView | null;
  /** Whether the question shows what differs between the two versions: it does when it opens, and again when the file changes. */
  differences: boolean;
}

/** What opening the work offers to pick up, until the author follows it or chooses a branch. */
export interface Resuming {
  /** "Dónde estamos", when the work has it. */
  whereWeAre: WhereWeAre | null;
  /** The branch the editor shows below, where the author last wrote, when the work has one. */
  follow: Follow | null;
  /** What moment it was when the work was opened, in seconds since 1970. */
  now: number;
}

/** What the Versions tab lists for the open branch. */
export interface Versions {
  /** "Ahora", then each version that changed the open branch, newest first. */
  rows: VersionRow[];
  /** The versions as the engine lists them. */
  list: VersionInfo[];
  /** The moment the rows were worded for, in seconds since 1970. */
  now: number;
  /** The list could not be read. */
  failed: boolean;
  /** Some saved text is in no version: its branch was switched away from, or gone, before the pause. */
  leftOut: boolean;
}

/** A version of the open branch, read in place of the editor. */
export interface Reading {
  id: string;
  /** What the bar calls it: "Automática · hoy, 14:20". */
  name: string;
  /** Its prose, once read. */
  blocks: Block[] | null;
  /** Why nothing can be done from here: the version could not be read, or could not be recovered. */
  issue: 'unreadable' | 'notRestored' | null;
}

const nowInSeconds = (): number => Math.floor(Date.now() / 1000);

/** The open work: its tree, the branch in the editor, saving, and the question when a file changes outside. */
const isEmptyParagraph = (block: BranchView['blocks'][number]): boolean =>
  block.kind === 'paragraph' && block.runs.every((run) => !run.text.trim());

@Injectable({ providedIn: 'root' })
export class WorkStore {
  private readonly engine = inject(Engine);
  readonly roots = inject(RootStore);
  private readonly space = inject(SpaceStore);
  private readonly bridge = inject(EditorBridge);
  private readonly practice = inject(PracticeStore);
  private readonly forms = inject(HeldForms);
  private readonly voice = inject(VoiceStore);
  private readonly scheduler = new SaveScheduler(() => this.saveNow(), WINDOW_TIMERS);
  /** Tells the engine she is still typing, lightly, so a version waits for her pause. */
  private readonly typing = new TypingSignal(() => void this.engine.stillTyping().catch(() => undefined));
  private opens = 0;
  private workOpening = Promise.resolve();
  private reads = 0;
  private versionReads = 0;
  private deletedReads = 0;
  private publishing = false;
  private readonly deferredOutside = new OutsideQueue<OutsideChange>();
  /** When she last typed, in milliseconds, and the question about two versions while it waits for her to stop. */
  private typedAt = 0;
  private asking: { readonly timer: ReturnType<typeof setTimeout>; readonly modifiedAt: number } | null = null;
  /** The part whose two versions she was asked about: the notice of outside changes does not tell it again. */
  private askedPart: string | null = null;
  /** The edit count whose text was last put in a version for the question about which to keep. */
  private keptTyping = -1;
  private editorTransition: Promise<void> | null = null;
  private readonly changingEditor = signal(false);
  /** An operation holds the text: nothing can be typed until it ends. */
  private frozen = false;
  readonly editorBusy = this.changingEditor.asReadonly();
  private readonly branchStatus = signal<BranchStatus | null>(null);
  /** The part whose approved or published text the author unlocked, for as long as it stays open. */
  private readonly unlockedBranch = signal<string | null>(null);
  private readonly commentUpdates = signal<ReadonlyMap<string, number>>(new Map());
  private readonly savedEditSerial = signal(0);
  /** Moves each time the open branch's text is saved: what reads the saved file again follows it. */
  readonly savedSerial = this.savedEditSerial.asReadonly();

  readonly work = signal<WorkView | null>(null);
  /** What the species of the open work decides. */
  readonly species = signal<SpeciesView | null>(null);
  /** Point of view, protagonists and a question to answer are a narrative's. A work with no `species.md` reads as before. */
  readonly narrative = computed(() => !this.species()?.own || this.species()?.id === 'long-form-narrative');
  /** Whether the work writes dialogue, a hyphen being its dash: what is said about dialogue shows only then. */
  readonly talks = computed(() => this.work()?.insert?.dash !== false);
  /** The work on its way from the library, and the part on its way to the editor. */
  readonly opening = signal<string | null>(null);
  readonly openingPart = signal(false);
  /** The text is being written to its file. */
  readonly saving = signal(false);
  /** The work the author opened last in this session: the library's tree in progress once she goes back. */
  readonly lastOpened = signal<string | null>(null);
  /** The work she asked for that did not open, for the library to say it. */
  readonly openFailed = signal<string | null>(null);
  /** Whether the work's kit plans what is to come: otherwise there is no plan, no outline and nothing to prepare from one. */
  readonly plans = computed(() => this.work()?.types.some((kind) => kind.holdsPlan) ?? true);
  readonly servedWork = signal<WorkView | null>(null);
  readonly expanded = signal<ReadonlySet<string>>(new Set());
  readonly loaded = signal<Loaded | null>(null);
  readonly savedRevision = this.savedEditSerial.asReadonly();
  readonly saveState = signal<SaveState>('saved');
  readonly conflict = signal<Conflict | null>(null);
  /** The open part that took in words of another program, which are marked in its text. */
  readonly markedPart = signal<string | null>(null);
  readonly resume = signal<Resuming | null>(null);
  /** The author put «Dónde estamos» away for now: nothing is written, and the next opening of the work shows it again. */
  readonly whereWeAreHidden = signal(false);
  /** Whether the navigator and the panel are shown: kept for as long as the work is open. */
  readonly navigatorShown = signal(true);
  readonly panelShown = signal(true);
  readonly versions = signal<Versions | null>(null);
  readonly reading = signal<Reading | null>(null);
  readonly focusSerial = signal(0);
  /** A root the author asked to see on the map; the map takes it and clears it. */
  /** Whether the right panel is open beside a root card, because the author asked the AI about the root. */
  readonly rootPanel = signal(false);
  /** A root whose canon lines the author asked to see; the canon view takes it and clears it. */
  readonly canonRequest = signal<{ readonly root: string; readonly name: string } | { readonly document: string; readonly line?: string | null } | null>(null);
  /** The canon document open in Canon, by its heading («Temporada 1 · Episodio 1»): the trail ends with it (PropCanon). */
  readonly canonPlace = signal('');
  /** A quote of the material to put where the caret was, once the writing is in sight again. */
  readonly quoteRequest = signal<{ readonly words: string; readonly source: string; readonly path: string } | null>(null);
  readonly mapRequest = signal<{ readonly root: string; readonly only: boolean } | null>(null);
  /** An old note about who knows what that she asked to read; Quién sabe qué takes it and clears it. */
  readonly knowledgeRequest = signal<string | null>(null);
  /** Counts the author's edits, so a check can notice the text changed after it read. */
  readonly editSerial = signal(0);
  /** A place or a root the Settings window asked for, once its work is open: the workspace opens it and clears this. */
  readonly openRequest = signal<PlaceRequest | null>(null);
  readonly mentionDestination = signal<{ loaded: Loaded; row: MentionRow } | null>(null);
  /** Words the editor is asked to select once it shows the part; `missed` is told when it does not say them. */
  readonly quoteDestination = signal<{ loaded: Loaded; quote: string; byItself: boolean; missed: () => void } | null>(null);
  readonly commentCards = signal<CommentCard[] | null>(null);
  readonly activeComment = signal<string | null>(null);
  readonly current = computed(() => {
    const loaded = this.loaded();
    if (!loaded) return null;
    const documents = this.work()?.documents;
    const kind = documents?.find((document) => document.id === loaded.view.id)?.kind;
    // A document of the work is named in the interface's words, not by its file; the outline by its kit's or the author's (P19).
    const name = kind ? documentName(documents, kind) : '';
    const named = kind ? { label: name, trail: [name] } : {};
    return { ...loaded.view, ...named, status: this.branchStatus(), planned: loaded.planned(), reopened: loaded.reopened() };
  });
  /**
   * Whether what is open is the notes kept beside an episode's branches: a Markdown file of `branches/` that is neither a part nor
   * a document of the work. It has no state, point of view or check of a part.
   */
  readonly isNote = computed(() => {
    const id = this.loaded()?.view.id;
    const work = this.work();
    return id !== undefined && work !== null && !work.nodes.some((node) => node.id === id) && !work.documents.some((document) => document.id === id);
  });
  /** Whether the open part's text is locked: approved, scheduled or published, and not unlocked. */
  readonly locked = computed(() => {
    const loaded = this.loaded();
    const status = this.branchStatus();
    return Boolean(loaded?.view.publishable && status && status !== 'draft' && this.unlockedBranch() !== loaded.view.id);
  });
  readonly readingMinutes = computed(() => this.loaded()?.readingMinutes() ?? null);
  readonly rows = computed(() => visibleNodes(this.work()?.nodes ?? [], this.expanded()));
  /** Whether the author space keeps versions: the panel's tab that lists them is shown then, and only then. */
  readonly keepsVersions = computed(() => this.work()?.keepsVersions === true);
  /** The branches the author archived, newest first: the «Archivadas» row at the foot of the tree lists them. */
  readonly archived = computed<readonly ArchivedBranch[]>(() => this.work()?.archived ?? []);
  private readonly deletedFiles = signal<readonly DeletedFile[]>([]);
  /** The branches and roots the author deleted, newest first: the «Borrados» row at the foot of the tree lists them. */
  readonly deleted = this.deletedFiles.asReadonly();
  /** Whether the «Borrados» group at the foot of the tree is open: the line in Versiones opens it too. */
  readonly deletedOpen = signal(false);
  /** The row of the list that is chosen: "Ahora", or the version being read. */
  readonly selectedVersion = computed(() => this.reading()?.id ?? NOW);

  constructor() {
    this.engine.onBranchChangedOutside((change) => void this.onOutside(change)).catch(() => undefined);
    this.roots.comeBackTo = (work, { kind, group, word }) => this.openRequested(work, { form: () => this.enterRoots(() => {
      this.roots.prepare(kind, group, word);
      return Promise.resolve();
    }) });
    this.engine.onCloseRequested(() => void this.closeApp()).catch(() => undefined);
    this.engine.onVersionsChanged(() => {
      void this.loadVersions();
      void this.refreshDeleted();
    }).catch(() => undefined);
    this.engine.onCommentCreated(({ workId, branchId }) => this.commentsChanged(workId, branchId)).catch(() => undefined);
    this.followCommentUpdates();
  }

  private commentsChanged(workId: string, branchId: string): void {
    const key = JSON.stringify([workId, branchId]);
    this.commentUpdates.update((updates) => new Map(updates).set(key, (updates.get(key) ?? 0) + 1));
  }

  /** Refresh saved ranges only when they describe the document currently in the editor. */
  private followCommentUpdates(): void {
    let refreshed: { loaded: Loaded; update: number; revision: string } | null = null;
    effect((onCleanup) => {
      const editor = this.savedCommentEditor();
      if (!editor) return;
      const { work, loaded, stamp } = editor;
      const update = this.commentUpdates().get(JSON.stringify([work.id, loaded.view.id])) ?? 0;
      const revision = loaded.revision;
      if (!update && !this.formerCommentsNeedRefresh(loaded)) return;
      if (refreshed?.loaded === loaded && refreshed.update === update && refreshed.revision === revision) return;
      let current = true;
      onCleanup(() => { current = false; });
      void this.engine.branchComments(work.id, loaded.view.id, revision).then((cards) => {
        if (!current || loaded !== this.loaded() || loaded.revision !== revision || stamp !== this.editSerial() || this.editorBusy()) return;
        this.setCommentCards(cards);
        refreshed = { loaded, update, revision };
      }).catch(() => undefined);
    });
  }

  private savedCommentEditor(): { work: WorkView; loaded: Loaded; stamp: number } | null {
    const work = this.work();
    const loaded = this.loaded();
    const stamp = this.editSerial();
    return work && loaded && !this.editorBusy() && stamp === this.savedEditSerial() ? { work, loaded, stamp } : null;
  }

  private formerCommentsNeedRefresh(loaded: Loaded): boolean {
    const catalogue = this.roots.catalogue;
    return loaded.revision !== loaded.view.revision && catalogue.hasValue()
      && catalogue.value().roots.some((root) => root.formerNames.length > 0);
  }

  /** Opens the latest library selection, then makes the committed work available to agents. */
  async openWork(id: string): Promise<void> {
    const request = ++this.opens;
    this.opening.set(id);
    this.openFailed.set(null);
    const opening = this.workOpening.then(async () => {
      if (request !== this.opens || this.work()) return;
      await this.withSettledEditor(async () => {
        const work = await this.engine.openWork(id);
        const [resume, now, species] = await Promise.all([this.engine.resume(id), this.engine.clockNow(), this.speciesOf(id)]);
        if (request !== this.opens) return;
        // The work opens whatever happens to the text she was at: the others are there to open.
        const view = resume.follow ? await this.engine.openBranch(id, resume.follow.branchId).catch(() => null) : null;
        if (request !== this.opens) return;
        this.hear(work, species);
        this.showWork(work, view, { ...resume, now });
      });
      const work = this.work();
      if (work?.id === id) {
        await this.engine.serveWork(id);
        if (this.work() === work) this.servedWork.set(work);
      }
    });
    this.workOpening = opening.catch(() => undefined);
    try {
      await opening;
    } finally {
      if (request === this.opens) {
        this.opening.set(null);
        if (!this.work()) this.openFailed.set(id);
      }
    }
  }

  private speciesOf(id: string): Promise<SpeciesView | null> {
    // A species that cannot be read leaves the work with the words it always had.
    return this.engine.species(id).catch(() => null);
  }

  /** The sentences of the app take the words of this work (P28). */
  private hear(work: WorkView, species: SpeciesView | null): void {
    this.species.set(species);
    if (species?.own) speak(species.id, chainOf(species.levels, work.types));
    else speak(null, []);
  }

  /** After a change to the tree's settings: the species, the tree and the open text are read again. */
  async retree(change: () => Promise<SpeciesView>): Promise<boolean> {
    return this.writeBeside(async () => {
      const species = await change();
      const work = this.work();
      if (work) this.hear(await this.engine.openWork(work.id), species);
    });
  }

  /** The author does not want to wait for the work she asked for: the library again, and what arrives late is let go. */
  stopOpening(): void {
    this.opens += 1;
    this.opening.set(null);
  }

  private showWork(work: WorkView, view: BranchView | null, resume: Resuming): void {
    this.scheduler.reset();
    if (this.work()?.id !== work.id) {
      this.navigatorShown.set(true);
      this.panelShown.set(true);
    }
    this.work.set(work);
    void this.refreshDeleted();
    this.lastOpened.set(work.id);
    this.roots.setWork(work.id, work.kitName ?? '');
    const place = placeToResume(work.nodes);
    this.expanded.set(new Set(place === null ? [] : ancestorsOf(work.nodes, place)));
    this.loaded.set(null);
    this.conflict.set(null);
    this.saveState.set('saved');
    this.reading.set(null);
    this.versions.set(null);
    if (view) this.show(view);
    else this.setCommentCards(null);
    this.whereWeAreHidden.set(false);
    this.resume.set(resume.whereWeAre || resume.follow ? resume : null);
  }

  /** Hides «Dónde estamos» for the open work; the offer to follow the thread stays. */
  hideWhereWeAre(): void {
    this.whereWeAreHidden.set(true);
  }

  /** The author followed the thread: the offer ends, and the cursor goes to the end of the branch, where they left off. */
  follow(): void {
    this.resume.set(null);
    this.focusSerial.update((count) => count + 1);
  }

  /** The author started writing or placed the cursor in the text: the offer ends and the cursor stays where it is. */
  endResume(): void {
    if (this.resume() !== null) this.resume.set(null);
  }

  /** Saves what is unsaved, closes the work in the engine and goes back to the library. */
  async closeWork(): Promise<void> {
    await this.workOpening;
    await this.withSettledEditor(async () => {
      await this.engine.closeWork();
      this.servedWork.set(null);
      await this.space.load();
      this.work.set(null);
      this.species.set(null);
      speak(null, []);
      this.roots.setWork(null);
      this.loaded.set(null);
      this.setCommentCards(null);
      this.resume.set(null);
      this.reading.set(null);
      void this.loadVersions();
    });
  }

  async openBranch(id: string): Promise<void> {
    const work = this.work();
    if (!work || this.editorBusy() || this.publishing) return;
    this.bridge.editor?.hide();
    this.openingPart.set(true);
    try {
      await this.withSettledEditor(async () => {
        this.resume.set(null);
        this.show(await this.engine.openBranch(work.id, id));
        this.roots.leave();
      });
    } finally {
      this.openingPart.set(false);
      this.bridge.editor?.reveal();
    }
  }

  /** Opens what the Settings window, or the question on closing, asked for in `workId`: that work first when another is open or none is, then the place. */
  async openRequested(workId: string, request: PlaceRequest): Promise<void> {
    if (await this.reach(workId)) this.openRequest.set(request);
  }

  /** Stands in `workId`, closing the work that is open when it is another. False when it could not be reached. */
  async reach(workId: string): Promise<boolean> {
    if (this.work()?.id === workId) return true;
    // The practice guide stands in the workspace this work takes with it: what she typed there is saved first.
    if (!await this.practice.settle()) return false;
    if (this.work()) await this.closeWork();
    await this.openWork(workId);
    return this.work()?.id === workId;
  }

  /** Opens a part and takes the editor to the paragraph at `block`, with `sentence` selected when the paragraph tells it. */
  async openBranchAt(id: string, block: number, sentence = ''): Promise<void> {
    await this.openBranch(id);
    const loaded = this.loaded();
    if (loaded?.view.id !== id || this.roots.active()) return;
    this.mentionDestination.set({
      loaded,
      row: { branchId: id, revision: loaded.revision, location: '', sentence, formerName: null, excerpt: null, paragraph: block, start: 0, end: 0 },
    });
  }

  /** Opens a part or a document and takes the editor to the words `quote`, when it has one: `byItself` without her click. */
  async openBranchAtQuote(id: string, quote: string | null, byItself: boolean, missed: () => void): Promise<void> {
    await this.openBranch(id);
    const loaded = this.loaded();
    if (quote === null || loaded?.view.id !== id || this.roots.active()) return;
    this.quoteDestination.set({ loaded, quote, byItself, missed });
  }

  metricsDraft(): MetricsDraft | null {
    const loaded = this.loaded();
    const editor = this.bridge.editor;
    if (!loaded || !editor || this.roots.active() || this.editSerial() === this.savedEditSerial()) return null;
    return { branchId: loaded.view.id, base: loaded.revision, edits: editor.edits() };
  }

  async openMentionBranch(row: MentionRow): Promise<void> {
    await this.openBranch(row.branchId);
    const loaded = this.loaded();
    if (loaded?.view.id === row.branchId && loaded.revision === row.revision && !this.roots.active()) {
      this.mentionDestination.set({ loaded, row });
    }
  }

  /** Asks the workspace for the canon view with the lines a name speaks or is spoken to in. */
  showInCanon(root: string, name: string): void {
    this.canonRequest.set({ root, name });
  }

  /** Asks the workspace for the canon view with one of its documents open. */
  showCanonDocument(document: string): void {
    this.canonRequest.set({ document });
  }

  /** Asks the workspace for the map with the root selected, or with only its neighbours drawn. */
  showOnMap(root: string, only = false): void {
    this.mapRequest.set({ root, only });
  }

  /**
   * The Cuaderno takes the place of the editor once it is saved, with one entry opened when asked. An entry it does not show, an old
   * note about who knows what, is read in Quién sabe qué.
   */
  async openNotebook(entry: string | null = null, section: string | null = null): Promise<void> {
    if (entry !== null && await this.readInKnowledge(entry)) return;
    await this.enterRoots(async () => this.roots.openNotebook(entry, section));
  }

  /** Asks the workspace for Quién sabe qué at an old note of its own. False when the entry is not one of them. */
  async readInKnowledge(entry: string): Promise<boolean> {
    const work = this.work()?.id;
    if (!work) return false;
    const kept = await this.engine.knowledgeView(work).then(({ notes }) => notes.some((note) => note.id === entry), () => false);
    if (kept && this.work()?.id === work) this.knowledgeRequest.set(entry);
    return kept;
  }

  openMentionRoot(id: string): Promise<void> {
    return this.enterRoots(() => this.roots.open(id));
  }

  /** Saves the editor before the store changes paths or the revision of an open file. */
  async moveBranch(node: BranchNode, action: BranchMove): Promise<string | null> {
    const work = this.work();
    if (!work || !node.movable) return null;
    let moved: string | null = null;
    await this.withSettledEditor(async () => {
      const current = this.current();
      const result = await this.engine.moveBranch(work.id, node.id, action);
      this.work.set({ ...work, nodes: result.nodes });
      this.expanded.update((open) => new Set([...open, ...ancestorsOf(result.nodes, result.id)]));
      if (current) {
        const id = current.id === node.id ? result.id : current.id;
        const row = result.nodes.find((branch) => branch.id === id);
        if (row && (id !== current.id || row.label !== current.label)) {
          this.resume.set(null);
          this.show(await this.engine.openBranch(work.id, id));
        }
      }
      moved = result.id;
    });
    return moved;
  }

  /** A root or template takes the place of the branch once the current editor is saved. */
  async enterRoots(action: () => Promise<void>): Promise<void> {
    await this.withSettledEditor(async () => {
      this.resume.set(null);
      await action();
    });
  }

  moveRootToGroup(root: RootSummary, groupId: string): Promise<void> {
    return this.enterRoots(async () => {
      if (!await this.roots.moveToGroup(root, groupId)) return;
      const work = this.work();
      const loaded = this.loaded();
      if (work && loaded) this.commentsChanged(work.id, loaded.view.id);
    });
  }

  /** A row was chosen: containers open out, and the branch opens in the editor. */
  async activate(node: BranchNode): Promise<void> {
    if (node.container) this.expand(node.id);
    // A group with no file of its own has no text to open: choosing it only unfolds it.
    if (node.headless) return;
    // The part the resume offered is the one already open, and the author chose it in the tree: that only ends the offer. Reading it
    // again would replace the editor and close a version being read. A re-read the app asks for itself (the close of a cycle) is
    // never skipped, so it always shows what the engine wrote.
    if (this.resume() !== null && this.loaded()?.view.id === node.id && !this.roots.active() && !this.editorBusy() && !this.publishing) {
      this.resume.set(null);
      return;
    }
    await this.openBranch(node.id);
  }

  toggle(id: string): void {
    this.expanded.update((open) => {
      const next = new Set(open);
      if (!next.delete(id)) next.add(id);
      return next;
    });
  }

  expand(id: string): void {
    this.expanded.update((open) => new Set(open).add(id));
  }

  collapse(id: string): void {
    this.expanded.update((open) => {
      const next = new Set(open);
      next.delete(id);
      return next;
    });
  }

  optionsAround(): Promise<AddOption[]> {
    const work = this.work();
    return work ? this.engine.addOptions(work.id, this.current()?.id ?? null) : Promise.resolve([]);
  }

  /** Adds a branch where the option says, shows it in the editor and puts the caret in it. Resolves its id. */
  async addBranch(option: AddOption): Promise<string | null> {
    const work = this.work();
    if (!work) return null;
    let id: string | null = null;
    await this.withSettledEditor(async () => {
      this.resume.set(null);
      const added = await this.engine.addBranch(work.id, option.parent?.id ?? null, option.level?.id ?? null);
      const fresh = await this.engine.openWork(work.id);
      this.work.set(fresh);
      // The new branch is inside its container: open it out so the row can be seen.
      const parent = added.parent ?? option.parent?.id;
      if (parent) this.expanded.update((open) => new Set([...open, parent, ...ancestorsOf(fresh.nodes, parent)]));
      this.show(await this.engine.openBranch(work.id, added.id));
      this.roots.leave();
      this.focusSerial.update((count) => count + 1);
      id = added.id;
    });
    return id;
  }

  /** The «+» of a row: adds the branch the kit suggests inside it (or one with no type), and shows it. */
  async addInside(node: BranchNode): Promise<void> {
    const work = this.work();
    if (!work) return;
    const options = (await this.engine.addOptions(work.id, node.id)).filter((candidate) => candidate.parent?.id === node.id);
    const option = options.find((candidate) => candidate.suggested) ?? options.find((candidate) => candidate.level === null);
    if (option) await this.addBranch(option);
  }

  /** Gives a branch another type, or none. Resolves false when nothing was written. */
  setBranchType(id: string, typeId: string | null): Promise<boolean> {
    return this.editTree((workId) => this.engine.setBranchType(workId, id, typeId));
  }

  /** Gives a branch a name of the author's own, or takes it away. Resolves false when nothing was written. */
  renameBranch(id: string, name: string | null): Promise<boolean> {
    return this.editTree((workId) => this.engine.renameBranch(workId, id, name));
  }

  /** Takes a branch that is not published out of the tree. The file stays where it is. */
  archiveBranch(id: string): Promise<boolean> {
    return this.editTree((workId) => this.engine.archiveBranch(workId, id));
  }

  /** Deletes a branch that is not published, with what it holds. The version history keeps a copy. */
  deleteBranch(id: string): Promise<boolean> {
    return this.editTree((workId) => this.engine.deleteBranch(workId, id));
  }

  /** Reads what the version history can give back of the work: nothing when the space keeps no versions. */
  async refreshDeleted(): Promise<void> {
    const read = ++this.deletedReads;
    const work = this.work();
    const list = work ? await this.engine.deletedFiles(work.id).catch(() => []) : [];
    // Asked again meanwhile, an older answer says less than the one to come.
    if (read === this.deletedReads) this.deletedFiles.set(list);
  }

  /**
   * Brings a deleted branch or root back to the path it had. «taken» when something is there now: nothing
   * was written then. A root comes back to the roots' list too.
   */
  async recoverDeleted(id: string): Promise<'done' | 'taken' | 'failed'> {
    let refused = false;
    const done = await this.editTree(async (workId) => {
      try {
        return await this.engine.restoreDeleted(workId, id);
      } catch (error) {
        refused = error instanceof EngineError && error.code === 'folderTaken';
        throw error;
      }
    });
    if (done) this.roots.catalogue.reload();
    await this.refreshDeleted();
    if (done) return 'done';
    return refused ? 'taken' : 'failed';
  }

  /** Brings an archived branch back, last among its siblings. */
  restoreBranch(id: string): Promise<boolean> {
    return this.editTree((workId) => this.engine.restoreBranch(workId, id));
  }

  /**
   * Changes the tree on disk. What is typed is saved first; the branch in the editor is read again from what
   * the file holds, since renumbering may have written it, and when it is the one that left the tree its
   * neighbour takes its place.
   */
  private async editTree(change: (workId: string) => Promise<TreeEdit>): Promise<boolean> {
    const work = this.work();
    if (!work) return false;
    let done = false;
    await this.withSettledEditor(async () => {
      const before = this.rows();
      const current = this.current();
      let edit: TreeEdit;
      try {
        edit = await change(work.id);
      } catch {
        return;
      }
      this.work.set({ ...work, nodes: edit.nodes, archived: edit.archived });
      done = true;
      if (!current) return;
      const kept = edit.nodes.some((node) => node.id === current.id) || work.documents.some((document) => document.id === current.id);
      const stay = kept ? current.id : this.neighbourKept(before, current.id, edit.nodes);
      if (stay) {
        this.resume.set(null);
        this.show(await this.engine.openBranch(work.id, stay));
      } else {
        this.letGo();
      }
    });
    return done;
  }

  /** No branch stays open: the editor is emptied. */
  private letGo(): void {
    this.bridge.editor?.load([]);
    this.setCommentCards(null);
    this.loaded.set(null);
    this.versions.set(null);
  }

  /** The row next to a branch that left the tree, before it first and then after it, that is still there. */
  private neighbourKept(before: readonly BranchNode[], id: string, nodes: readonly BranchNode[]): string | null {
    const at = before.findIndex((row) => row.id === id);
    const around = [...before.slice(0, at).reverse(), ...before.slice(at + 1)];
    return around.find((row) => nodes.some((node) => node.id === row.id))?.id ?? null;
  }

  /** Saves what is typed, then records the open branch as a version with the author's name. */
  async saveNamedVersion(name: string): Promise<NamedOutcome | 'failed'> {
    const work = this.work();
    const view = this.current();
    if (!work || !view || this.reading()) return 'failed';
    let outcome: NamedOutcome | 'failed' = 'failed';
    await this.withSettledEditor(async () => {
      outcome = await this.engine.saveNamedVersion(work.id, view.id, name).catch(() => 'failed' as const);
      if (outcome === 'saved') void this.loadVersions();
    }, 'keepTyping');
    return outcome;
  }

  /** The author chose a row of the versions: "Ahora" is the branch as it is now, to edit; any other is read in its place. */
  chooseVersion(id: string): void {
    if (this.editorBusy()) return;
    if (id === NOW) this.backToNow();
    else void this.readVersion(id);
  }

  /** The author goes back to the branch as it is now: the editor's text again, to edit. */
  backToNow(): void {
    if (!this.editorBusy()) this.reading.set(null);
  }

  /**
   * The author asked to recover the version being read, even while its text is still being read: the
   * engine reads the version's bytes itself, and a button that waited for the text would swallow a click
   * made the moment the text shows. What is typed and not saved yet is saved
   * first, so that it goes into a version before the file changes; the version's exact bytes are then
   * written to the file and recorded as a new version. When the file changed outside since it was
   * read, the question a save asks is asked instead, and nothing is written.
   */
  async recover(): Promise<void> {
    const work = this.work();
    const view = this.current();
    const reading = this.reading();
    if (!work || !view || !reading || reading.issue === 'unreadable') return;
    await this.withSettledEditor(async () => {
      try {
        this.show(await this.engine.restoreVersion(work.id, view.id, reading.id));
      } catch (error) {
        this.refusedRecovery(error);
      }
    });
  }

  /** Flushes typing through the usual save path before asking the engine to read the saved file. */
  async copyForPublishing(workId: string, branchId: string): Promise<CopyReceipt | 'outside' | 'failed'> {
    const loaded = this.loadedBranch(workId, branchId);
    if (!loaded?.view.publishable) return 'failed';
    const settled = await this.settle();
    const current = this.loadedBranch(workId, branchId);
    if (!current) return 'failed';
    if (!settled) return this.scheduler.waitingForConflict ? 'outside' : 'failed';
    if (loaded !== current) return 'outside';
    return this.engine.copyForPublishing(workId, branchId, loaded.revision).catch((error: unknown) =>
      error instanceof EngineError && error.code === 'externalEditConflict' ? 'outside' : 'failed');
  }

  /**
   * Sets or clears the planned date on the saved revision. Edits can accumulate while the date is
   * being written, and the next autosave starts from the returned revision.
   */
  async setPlanned(planned: string | null): Promise<boolean> {
    const work = this.work();
    const loaded = this.loaded();
    if (!work || !loaded?.view.publishable || this.reading()) return false;
    let saved = false;
    let outside = false;
    await this.withSettledEditor(async () => {
      try {
        const receipt = await this.engine.setBranchPlanned(work.id, loaded.view.id, planned, loaded.revision);
        loaded.revision = receipt.revision;
        loaded.planned.set(receipt.planned);
        saved = true;
        void this.loadVersions();
      } catch (error) {
        outside = error instanceof EngineError && error.code === 'externalEditConflict';
      }
    }, 'keepTyping');
    if (outside) await this.refreshAfterWriteConflict(work.id, loaded.view.id);
    return saved;
  }

  /** The header image of the open part, when it has one. */
  readonly cover = computed(() => this.loaded()?.cover() ?? null);

  /**
   * Puts a picture above the open part's text, or takes it away (`null`): the picture is copied in beside the part and the part's front
   * matter names it, and nothing else changes: not the text, so a part that is approved, scheduled or published takes it too. Resolves
   * with the engine's refusal when the file is not a picture it shows, with 'nothing' when nothing was written (the editor was busy,
   * its save was not settled, or the write failed), and with null when it was done.
   */
  async setCover(file: File | null): Promise<EngineError | 'nothing' | null> {
    const work = this.work();
    const loaded = this.loaded();
    if (!work || !loaded || this.reading()) return 'nothing';
    let refused: EngineError | null = null;
    let written = false;
    let outside = false;
    await this.withSettledEditor(async () => {
      try {
        const path = file ? await this.engine.importPartCover(work.id, loaded.view.id, file.name || 'imagen.png', await bytesOf(file)) : null;
        const receipt = await this.engine.setPartCover(work.id, loaded.view.id, path, loaded.revision);
        loaded.revision = receipt.revision;
        loaded.cover.set(receipt.cover);
        written = true;
        void this.loadVersions();
      } catch (error) {
        outside = error instanceof EngineError && error.code === 'externalEditConflict';
        refused = error instanceof EngineError && !outside ? error : null;
      }
    }, 'keepTyping');
    if (outside) await this.refreshAfterWriteConflict(work.id, loaded.view.id);
    return refused ?? (written ? null : 'nothing');
  }

  /**
   * Gives the open part back the header image it had. `read` is the part as it was read when the change was made: another reading
   * since then is what came from outside, and nothing is undone over it.
   */
  async restoreCover(cover: PartCoverView, read: object | null): Promise<'done' | 'outside' | 'failed'> {
    const work = this.work();
    const loaded = this.loaded();
    if (!work || !loaded || this.reading()) return 'failed';
    if (loaded !== read) return 'outside';
    let done = false;
    let outside = false;
    await this.withSettledEditor(async () => {
      try {
        const receipt = await this.engine.restorePartCover(work.id, loaded.view.id, cover, loaded.revision);
        loaded.revision = receipt.revision;
        loaded.cover.set(receipt.cover);
        done = true;
        void this.loadVersions();
      } catch (error) {
        outside = error instanceof EngineError && error.code === 'externalEditConflict';
      }
    }, 'keepTyping');
    if (outside) await this.refreshAfterWriteConflict(work.id, loaded.view.id);
    if (done) return 'done';
    return outside || this.conflict() !== null ? 'outside' : 'failed';
  }

  /** Says what the header image shows (empty takes the words away). */
  async describeCover(alt: string): Promise<boolean> {
    const work = this.work();
    const loaded = this.loaded();
    if (!work || !loaded || this.reading() || !loaded.cover()) return false;
    let done = false;
    await this.withSettledEditor(async () => {
      try {
        const receipt = await this.engine.describePartCover(work.id, loaded.view.id, alt, loaded.revision);
        loaded.revision = receipt.revision;
        loaded.cover.set(receipt.cover);
        done = true;
      } catch {
        done = false;
      }
    }, 'keepTyping');
    return done;
  }

  /** Sets who tells the open branch (a character root) or clears it. False when nothing was written. */
  async setPointOfView(root: string | null): Promise<boolean> {
    const work = this.work();
    const loaded = this.loaded();
    if (!work || !loaded || this.reading()) return false;
    let saved = false;
    let outside = false;
    await this.withSettledEditor(async () => {
      try {
        const receipt = await this.engine.setBranchPointOfView(work.id, loaded.view.id, root, loaded.revision);
        loaded.revision = receipt.revision;
        saved = true;
        void this.loadVersions();
      } catch (error) {
        outside = error instanceof EngineError && error.code === 'externalEditConflict';
      }
    }, 'keepTyping');
    if (outside) await this.refreshAfterWriteConflict(work.id, loaded.view.id);
    return saved;
  }

  /**
   * Changes the scenes of the open branch (the engine writes only markers, breaks and the author's data
   * about a scene) and opens the branch again from what was saved. Null when nothing was written.
   */
  async sceneAction(action: SceneAction): Promise<SceneReceipt | null> {
    const work = this.work();
    const opened = this.loaded();
    if (!work || !opened || this.reading()) return null;
    let receipt: SceneReceipt | null = null;
    let outside = false;
    await this.withSettledEditor(async () => {
      try {
        receipt = await this.engine.sceneAction(work.id, opened.view.id, opened.revision, action);
        this.show(await this.engine.openBranch(work.id, opened.view.id), true);
      } catch (error) {
        outside = error instanceof EngineError && error.code === 'externalEditConflict';
      }
    });
    if (outside) await this.refreshAfterWriteConflict(work.id, opened.view.id);
    return receipt;
  }

  /**
   * Runs a change the engine writes into a part's saved file. When the part is the one in the editor, the
   * editor is settled first and opens the part again from what was saved, so that nothing it holds is
   * written over the change. Returns whether the change was made.
   */
  async changeSavedPart(branchId: string, change: () => Promise<void>): Promise<boolean> {
    const work = this.work();
    const opened = this.loaded();
    if (!work) return false;
    if (!opened || opened.view.id !== branchId) {
      await change();
      return true;
    }
    if (this.reading()) return false;
    let done = false;
    let outside = false;
    await this.withSettledEditor(async () => {
      try {
        await change();
        this.show(await this.engine.openBranch(work.id, branchId));
        done = true;
      } catch (error) {
        outside = error instanceof EngineError && error.code === 'externalEditConflict';
        if (!outside) throw error;
      }
    });
    if (outside) await this.refreshAfterWriteConflict(work.id, branchId);
    return done;
  }

  /**
   * Changes the part's publication state on the saved revision: draft, approved or scheduled for a day.
   * Approving locks the text; a part that goes back to a draft is writable again.
   */
  async setPublicationState(change: PublicationChange): Promise<boolean> {
    const work = this.work();
    const loaded = this.loaded();
    if (!work || !loaded?.view.publishable || this.reading()) return false;
    let saved = false;
    let outside = false;
    await this.withSettledEditor(async () => {
      try {
        const receipt = await this.engine.setBranchState(work.id, loaded.view.id, change, loaded.revision);
        loaded.revision = receipt.revision;
        loaded.planned.set(receipt.planned);
        loaded.reopened.set(false);
        this.unlockedBranch.set(null);
        this.showBranchStatus(loaded.view, receipt.status);
        this.work.update((current) => current && {
          ...current,
          nodes: current.nodes.map((node) => node.id === loaded.view.id ? { ...node, planned: receipt.planned } : node),
        });
        saved = true;
        void this.loadVersions();
      } catch (error) {
        outside = error instanceof EngineError && error.code === 'externalEditConflict';
      }
    }, 'keepTyping');
    if (outside) await this.refreshAfterWriteConflict(work.id, loaded.view.id);
    this.bridge.editor?.setEditable(!this.locked());
    return saved;
  }

  /** The author unlocks the open part's approved or published text; the engine writes it down first. */
  async unlock(): Promise<boolean> {
    const work = this.work();
    const loaded = this.loaded();
    if (!work || !loaded || !this.locked()) return false;
    try {
      await this.engine.unlockBranch(work.id, loaded.view.id);
    } catch {
      return false;
    }
    this.unlockedBranch.set(loaded.view.id);
    this.bridge.editor?.setEditable(true);
    return true;
  }

  /**
   * Writes the HTML and the PDF of the saved part to the outputs folder, asking for the folder first when
   * the author has not chosen one.
   */
  async saveOutputs(workId: string, branchId: string, ask: boolean): Promise<OutputsReceipt | 'cancelled' | 'outside' | 'inside' | 'failed'> {
    const loaded = this.loadedBranch(workId, branchId);
    if (!loaded?.view.publishable) return 'failed';
    const settled = await this.settle();
    if (this.loadedBranch(workId, branchId) !== loaded) return 'outside';
    if (!settled) return this.scheduler.waitingForConflict ? 'outside' : 'failed';
    try {
      const chosen = ask ? await this.engine.chooseOutputsFolder(workId) : await this.engine.outputsFolder(workId);
      return chosen === null ? 'cancelled' : await this.engine.writeOutputs(workId, branchId, loaded.revision);
    } catch (error) {
      return outputsFailure(error);
    }
  }

  private loadedBranch(workId: string, branchId: string): Loaded | null {
    const loaded = this.loaded();
    return this.work()?.id === workId && loaded?.view.id === branchId ? loaded : null;
  }

  /** The author changed the text. */
  edited(): void {
    this.endResume();
    this.editSerial.update((count) => count + 1);
    this.refreshCommentPlacements();
    this.scheduler.edited();
    this.typedAt = Date.now();
    this.typing.typed(this.typedAt);
  }

  /** Waits until no save is on its way, so what the editor holds unsaved is measured against the revision the file has now. */
  savingDone(): Promise<void> {
    return this.scheduler.idle();
  }

  /** Saves what is unsaved before a check reads the branch, as a pause would. False when a conflict waits. */
  async flushPending(): Promise<boolean> {
    // Another part may be opening: what she asked for meanwhile is done after it, not dropped.
    if (this.editorBusy() && !await this.untilEditorFree()) return false;
    return this.settle();
  }

  /**
   * A page beside the text writes files of the work (Entregas): what the author typed is saved first, then the tree and the
   * open part are read again. False when the editor could not settle, and nothing was written; a refusal of `write` is thrown.
   */
  async writeBeside(write: () => Promise<void>, whole?: (id: string) => readonly string[]): Promise<boolean> {
    let ran = false;
    await this.withSettledEditor(async () => {
      await write();
      ran = true;
      const work = this.work();
      if (!work) return;
      this.work.set(await this.engine.openWork(work.id));
      const loaded = this.loaded();
      if (whole && loaded) return this.showAgain(work.id, whole(loaded.view.id));
      // Only its front matter changed: the text stays where it is, with her line in it.
      if (!loaded?.view.publishable) return;
      // A change of levels moves files: the text that was open may be at another place now.
      if (this.work()?.nodes.some((node) => node.id === loaded.view.id)) this.show(await this.engine.openBranch(work.id, loaded.view.id), true);
      else this.letGo();
    });
    return ran;
  }

  /** Shows what was open as its file is now, a part or any other document; lets it go when it is no longer there. */
  private async showAgain(workId: string, [id, ...others]: readonly string[]): Promise<void> {
    if (id === undefined) return this.letGo();
    const view = await this.engine.openBranch(workId, id).catch(() => null);
    if (view) this.show(view, true);
    else await this.showAgain(workId, others);
  }

  /** Refreshes an open plan after a chat proposal writes its new revision. */
  async applyChatDecision(target: string | null, decide: () => Promise<void>): Promise<boolean> {
    let saved = false;
    await this.withSettledEditor(async () => {
      const current = this.loaded();
      const work = this.work();
      await decide();
      if (target && work && current?.view.id === target) {
        this.show(await this.engine.openBranch(work.id, target));
      }
      saved = true;
    });
    return saved;
  }

  /**
   * Runs `action` while the engine changes the open branch and the editor follows it: autosave waits and an outside change is
   * replayed afterwards, but typing goes on, so no key is dropped. Whatever is typed meanwhile is saved over the change, never lost.
   */
  whileEngineWrites(action: () => Promise<void>): Promise<void> {
    return this.withSettledEditor(action, 'keepTyping');
  }

  /** Whether no operation holds the editor right now. */
  editorFree(): boolean {
    return !this.editorBusy() && !this.publishing && !this.roots.busy();
  }

  /** Waits (at most a few seconds) until no other operation holds the editor: a request made meanwhile is carried out, not dropped. */
  async untilEditorFree(): Promise<boolean> {
    if (this.editorFree()) return true;
    for (let waited = 0; waited < 5000; waited += 50) {
      if (this.editorFree()) return true;
      await new Promise((resolve) => setTimeout(resolve, 50));
    }
    return false;
  }

  /** A check may read an outside edit before the watcher. Show that revision before marking its slips. */
  async showCheckedRevision(workId: string, checked: Loaded, revision: string): Promise<Loaded | null> {
    const work = this.work();
    if (work?.id !== workId) return null;
    if (this.loaded() === checked && checked.revision !== revision && !this.scheduler.unsaved) {
      await this.reloadOutside(workId, checked).catch(() => undefined);
    }
    const loaded = this.loaded();
    return this.work() === work && loaded?.view.id === checked.view.id && loaded.revision === revision ? loaded : null;
  }

  /**
   * The engine wrote the open branch outside a save, as a fix does: `revision` is what the file holds
   * now, and the next read of the saved file, as the copy makes, starts from it.
   */
  writtenOutsideSave(branchId: string, revision: string, readingMinutes: number): void {
    const loaded = this.loaded();
    if (loaded?.view.id !== branchId) return;
    loaded.revision = revision;
    loaded.readingMinutes.set(readingMinutes);
    this.refreshCommentPlacements();
    void this.loadVersions();
  }

  selectComment(id: string | null): void {
    this.activeComment.set(id);
    this.bridge.editor?.activateComment(id);
  }

  private setCommentCards(cards: CommentCard[] | null): void {
    this.commentCards.set(cards);
    this.bridge.editor?.showComments(cards ?? [], this.activeComment());
  }

  private refreshCommentPlacements(): void {
    const cards = this.commentCards();
    if (!cards?.length) return;
    const placements = this.bridge.editor?.commentPlacements() ?? [];
    const ranges = new Map(placements.map((placement) => [placement.id, placement.ranges]));
    this.commentCards.set(cards.map((card) => ({ ...card, ranges: ranges.get(card.comment.id) ?? card.ranges })));
  }

  paragraphNumber(blockId: string): number | null {
    this.editSerial();
    return this.bridge.editor?.paragraphNumber(blockId) ?? null;
  }

  /** Flushes typing and mirrors a saved review action while holding the editor's revision still. */
  async review(action: CommentAction): Promise<ReviewResult> {
    const loaded = this.loaded();
    const work = this.work();
    const stamp = this.editSerial();
    if (!loaded || !work || !this.bridge.editor || this.reading()) return 'failed';
    let result: ReviewResult = 'failed';
    await this.withSettledEditor(async () => {
      if (this.loaded() !== loaded || this.editSerial() !== stamp) {
        result = 'stale';
        return;
      }
      result = await this.writeReview(work.id, loaded, action);
    });
    return result;
  }

  private async writeReview(
    workId: string, loaded: Loaded, action: CommentAction,
  ): Promise<ReviewResult> {
    try {
      const receipt = await this.engine.commentAction(workId, loaded.view.id, loaded.revision, action);
      this.updateReview(loaded, receipt, action);
      return receipt.recorded ? 'done' : 'pending';
    } catch (error) {
      return error instanceof EngineError && ['staleComment', 'externalEditConflict'].includes(error.code)
        ? 'stale' : 'failed';
    }
  }

  private updateReview(loaded: Loaded, receipt: CommentReceipt, action: CommentAction): void {
    const before = loaded.revision;
    loaded.revision = receipt.revision;
    if (receipt.blocks && action.kind === 'accept') {
      if (receipt.reading_minutes !== null) loaded.readingMinutes.set(receipt.reading_minutes);
      this.bridge.editor?.applyCommentBlocks(receipt.blocks, action.ranges, before, receipt.revision);
      this.editSerial.update((count) => count + 1);
      this.savedEditSerial.set(this.editSerial());
      void this.loadVersions();
    }
    this.setCommentCards(receipt.cards);
  }

  /** Keep pending typing available for the confirmation while the publish dialog is open. */
  holdForPublish(): void {
    this.scheduler.hold();
  }

  releasePublish(): void {
    this.scheduler.release();
  }

  async publishCurrent(workId: string, branchId: string): Promise<'published' | 'alreadyPublished' | 'outside' | 'failed'> {
    if (this.publishing || this.editorBusy()) return 'failed';
    this.publishing = true;
    try {
      await this.scheduler.hold();
      return await this.confirmPublish(workId, branchId);
    } catch (error) {
      if (!(error instanceof EngineError) || error.code !== 'externalEditConflict') return 'failed';
      await this.refreshAfterWriteConflict(workId, branchId);
      return 'outside';
    } finally {
      this.publishing = false;
      this.replayOutside();
    }
  }

  private async confirmPublish(workId: string, branchId: string): Promise<'published' | 'alreadyPublished' | 'failed'> {
    const loaded = this.loadedBranch(workId, branchId);
    const editor = this.bridge.editor;
    if (!loaded || !editor) return 'failed';
    const edits = this.scheduler.unsaved ? editor.edits() : null;
    const review = edits ? editor.reviewEdits() : null;
    const receipt = await this.engine.publishBranch(workId, branchId, { edits, base: loaded.revision, review });
    if (this.loadedBranch(workId, branchId) !== loaded) return 'failed';
    this.showPublication(loaded, receipt);
    if (receipt.outcome === 'marked' && edits) this.acknowledgePublication(edits);
    return receipt.outcome === 'marked' ? 'published' : 'alreadyPublished';
  }

  private showPublication(loaded: Loaded, receipt: PublishReceipt): void {
    if (receipt.blocks) {
      this.show({ ...loaded.view, status: 'published', locked: true, blocks: receipt.blocks, comments: receipt.comments,
        revision: receipt.revision, readingMinutes: receipt.readingMinutes });
    } else {
      this.writtenOutsideSave(loaded.view.id, receipt.revision, receipt.readingMinutes);
      this.showBranchStatus(loaded.view, 'published');
      this.unlockedBranch.set(null);
    }
    this.bridge.editor?.setEditable(!this.locked());
  }

  private acknowledgePublication(edits: BlockEdit[]): void {
    this.bridge.editor?.acknowledge(edits);
    this.scheduler.reset();
    this.saveState.set('saved');
  }

  private async refreshAfterWriteConflict(workId: string, branchId: string): Promise<void> {
    const loaded = this.loadedBranch(workId, branchId);
    if (!loaded) return;
    if (this.scheduler.unsaved && !this.writingParagraph()) this.askWhichToKeep(nowInSeconds());
    else await this.reloadOutside(workId, loaded, undefined, true).catch(() => undefined);
  }

  private showBranchStatus(view: BranchView, status: BranchStatus | null): void {
    this.branchStatus.set(status);
    if (!view.publishable || !status) return;
    // Outside a narrative, a draft with nothing written yet says nothing in the tree.
    const shown = status === 'draft' && !this.narrative() && view.blocks.every(isEmptyParagraph) ? null : status;
    this.work.update((work) => {
      if (!work || !work.nodes.some((node) => node.id === view.id && node.status !== shown)) return work;
      const firm = work.firmStatuses.includes(status);
      return { ...work, nodes: work.nodes.map((node) => node.id === view.id ? { ...node, status: shown, firm, movable: status !== 'published' } : node) };
    });
  }

  /** The author chose the other program's version: the editor shows it and the text the author typed is let go. */
  async followOutside(): Promise<void> {
    const work = this.work();
    const view = this.current();
    if (!work || !view) return;
    const fresh = await this.engine.openBranch(work.id, view.id);
    this.conflict.set(null);
    this.bridge.editor?.letParagraphGo();
    this.show(fresh);
  }

  /**
   * The author chose their own version: it is written over the other program's version that the
   * question presents, and over no other. If the file holds anything else by then, nothing is written
   * and the question presents what it holds now, with the differences open.
   */
  async keepMine(): Promise<void> {
    const work = this.work();
    const loaded = this.loaded();
    const editor = this.bridge.editor;
    const theirs = this.conflict()?.theirs;
    if (!work || !loaded || !editor) return;
    if (!theirs) {
      // Nothing was presented to choose against: present it, and the author chooses again.
      await this.present();
      return;
    }
    const edits = editor.edits();
    const stamp = this.editSerial();
    try {
      const receipt = await this.engine.saveBranch(work.id, loaded.view.id, edits, { base: theirs.revision, keepMine: true, review: editor.reviewEdits() });
      loaded.revision = receipt.revision;
      loaded.readingMinutes.set(receipt.readingMinutes);
    } catch (error) {
      if (error instanceof EngineError && error.code === 'externalEditConflict') await this.present();
      else this.saveState.set('unsaved');
      return;
    }
    editor.acknowledge(edits);
    this.savedEditSerial.set(stamp);
    this.conflict.set(null);
    this.scheduler.reset();
    this.saveState.set('saved');
    void this.loadVersions();
  }

  /** The author asked to see, or to stop seeing, what differs between the two versions. */
  showDifferences(shown: boolean): void {
    this.conflict.update((open) => (open ? { ...open, differences: shown } : open));
  }

  /**
   * Closes the app once everything she wrote is saved. When something could not be saved the app stays open with its notice, and
   * with a form half filled in it stays on that form and asks, unless she has said to close without it.
   */
  async closeApp(withoutForms = false): Promise<void> {
    leaveField();
    await this.workOpening;
    await this.editorTransition?.catch(() => undefined);
    await this.roots.mediaSettled();
    if (!await this.practice.settle()) return;
    await this.voice.settle();
    let unsaved = false;
    await this.withSettledEditor(async () => {
      unsaved = !await this.forms.settle() && !withoutForms;
      if (!unsaved) await this.engine.confirmClose();
    });
    if (unsaved) this.forms.ask();
  }

  /** Serializes branch operations. Metadata changes can hold autosave while editing continues. */
  private async withSettledEditor(action: () => Promise<void>, mode: 'freeze' | 'keepTyping' = 'freeze'): Promise<void> {
    if (this.editorBusy() || this.publishing || this.roots.busy()) return;
    this.changingEditor.set(true);
    this.roots.busy.set(true);
    const keepTyping = mode === 'keepTyping';
    const release = keepTyping ? () => this.scheduler.release() : this.freezeEditor();
    const ready = keepTyping ? this.holdForMetadata() : this.settle();
    const pending = ready.then(async (settled) => {
      if (settled) await action();
    });
    this.editorTransition = pending;
    try {
      await pending;
    } finally {
      this.editorTransition = null;
      this.changingEditor.set(false);
      this.roots.busy.set(false);
      release();
      this.replayOutside();
    }
  }

  private freezeEditor(): () => void {
    const editor = this.bridge.editor;
    // Turning the text read-only takes the caret out of it: it goes back where it was when the text opens again.
    const focused = editor?.hasFocus() ?? false;
    this.frozen = true;
    editor?.setEditable(false);
    return () => {
      this.frozen = false;
      if (this.bridge.editor !== editor) return;
      editor?.setEditable(!this.locked());
      if (focused && !this.locked()) editor?.focusCaret();
    };
  }

  private async holdForMetadata(): Promise<boolean> {
    const saved = await this.scheduler.hold();
    return (saved === null || saved === 'saved') && !this.scheduler.waitingForConflict && this.conflict() === null;
  }

  private replayOutside(): void {
    for (const change of this.deferredOutside.take()) void this.onOutside(change).catch(() => undefined);
  }

  /** Saves what is unsaved. False when something is left that must not be lost by leaving. */
  private async settle(): Promise<boolean> {
    if (this.publishing) return false;
    // She is leaving the text: the question about its two versions waits no more.
    if (this.asking) this.askWhichToKeep(this.asking.modifiedAt);
    await this.scheduler.flush();
    return this.editorSaved() && await this.roots.flush() && (await this.bridge.settleDraft?.() ?? true);
  }

  private editorSaved(): boolean {
    return !this.scheduler.unsaved && this.conflict() === null;
  }

  /** How many edits of their own the author has made in the editor. */
  typedEdits(): number {
    return this.bridge.editor?.typedCount() ?? 0;
  }

  /** How many steps the editor can undo: what was typed in the part shown. */
  undoDepth(): number {
    return this.bridge.editor?.undoDepth() ?? 0;
  }

  /**
   * Shows a branch in the editor. `how` is true for a change the engine made to the part already in it, where what was typed stays
   * undoable, and «outside» when another program made it, which marks what is new too.
   */
  private show(view: BranchView, how: boolean | 'outside' = false): void {
    this.mentionDestination.set(null);
    this.quoteDestination.set(null);
    if (this.loaded()?.view.id !== view.id) {
      this.versions.set(null);
      this.bridge.editor?.letParagraphGo();
    }
    this.scheduler.reset();
    this.waitNoMore();
    this.saveState.set('saved');
    // Read before the text is: a paragraph written in its Vista puts its words back in it, which is an edit to save.
    const stamp = this.editSerial();
    // Load the prose and its revision together before another action can take an editor snapshot.
    if (this.loaded()?.view.id !== view.id) this.activeComment.set(null);
    this.putInEditor(view, how);
    this.setCommentCards(view.comments);
    this.savedEditSerial.set(stamp);
    this.loaded.set(new Loaded(view));
    this.showBranchStatus(view, view.status);
    this.followLock(view);
    const nodes = this.work()?.nodes ?? [];
    this.expanded.update((open) => new Set([...open, ...ancestorsOf(nodes, view.id)]));
    this.reading.set(null);
    void this.loadVersions();
  }

  /** The prose of a branch in the editor: put in place of what it held when the engine only changed the part already there, loaded otherwise. */
  private putInEditor(view: BranchView, how: boolean | 'outside'): void {
    const editor = this.bridge.editor;
    if (!editor) return;
    const same = this.loaded()?.view.id === view.id;
    if (!same) this.markedPart.set(null);
    if (!same || how === false) editor.load(view.blocks, view.level.verse);
    else if (how === 'outside') this.markedPart.set(editor.followOutside(view.blocks) ? view.id : null);
    else editor.refresh(view.blocks);
  }

  /** The part just shown is locked or not as the engine says, and the editor follows. */
  private followLock(view: BranchView): void {
    this.unlockedBranch.set(view.publishable && view.status && view.status !== 'draft' && !view.locked ? view.id : null);
    this.bridge.editor?.setEditable(!this.locked());
  }

  /** Reads a version of the open branch to show it in place of the editor. Nothing is written. */
  private async readVersion(id: string): Promise<void> {
    const work = this.work();
    const loaded = this.loaded();
    const listed = this.versions();
    const version = listed?.list.find((entry) => entry.id === id);
    if (!work || !loaded || !listed || !version) return;
    const request: Reading = { id, name: versionName(version, listed.now), blocks: null, issue: null };
    this.reading.set(request);
    try {
      const text = await this.engine.versionText(work.id, loaded.view.id, id);
      this.reading.update((reading) => (reading === request && this.loaded() === loaded ? { ...reading, blocks: text.blocks } : reading));
    } catch {
      this.reading.update((reading) => (reading === request && this.loaded() === loaded ? { ...reading, issue: 'unreadable' } : reading));
    }
  }

  /** What became of a recovery the engine refused: the file is as it was. */
  private refusedRecovery(error: unknown): void {
    if (error instanceof EngineError && error.code === 'externalEditConflict') {
      this.reading.set(null);
      this.askWhichToKeep(nowInSeconds());
      return;
    }
    this.reading.update((reading) => (reading ? { ...reading, issue: 'notRestored' } : reading));
  }

  /** Reads again the versions of the open branch: the engine is the only one that knows them. */
  private async loadVersions(): Promise<void> {
    const read = ++this.versionReads;
    const work = this.work();
    const view = this.current();
    if (!work || !view || !work.keepsVersions) {
      this.versions.set(null);
      return;
    }
    const loaded = await this.engine
      .branchVersions(work.id, view.id)
      .then(async (list) => ({ list, now: await this.engine.clockNow().catch(() => nowInSeconds()) }))
      .catch((): null => null);
    if (read !== this.versionReads) return;
    this.versions.set(this.worded(loaded));
  }

  /** The rows of a list that was read, or the same list saying it could not be read. */
  private worded(loaded: { list: VersionList; now: number } | null): Versions {
    if (!loaded) return { rows: [], list: [], now: nowInSeconds(), failed: true, leftOut: false };
    const { list, now } = loaded;
    return { rows: versionRows(list.versions, list.modifiedAt, now), list: list.versions, now, failed: false, leftOut: list.leftOut };
  }

  private async saveNow(): Promise<SaveResult> {
    const work = this.work();
    const loaded = this.loaded();
    const editor = this.bridge.editor;
    if (!work || !loaded || !editor) return 'saved';
    const edits = editor.edits();
    const stamp = this.editSerial();
    this.saving.set(true);
    try {
      const receipt = await this.engine.saveBranch(work.id, loaded.view.id, edits, { base: loaded.revision, review: editor.reviewEdits() });
      loaded.revision = receipt.revision;
      loaded.readingMinutes.set(receipt.readingMinutes);
      this.followApproval(loaded, receipt.status);
    } catch (error) {
      return this.saveRefused(error, work.id, loaded);
    } finally {
      this.saving.set(false);
    }
    editor.acknowledge(edits);
    this.savedEditSerial.set(stamp);
    this.saveState.set('saved');
    // The file changed just now: "Ahora" says when.
    void this.loadVersions();
    return 'saved';
  }

  /** An approved part whose text changed is a draft again, and approved once more when its text is put back: it says so at once. */
  private followApproval(loaded: Loaded, status: BranchStatus | null): void {
    if (status === null) return;
    loaded.reopened.set(status === 'draft');
    this.showBranchStatus(loaded.view, status);
  }

  private async saveRefused(error: unknown, workId: string, loaded: Loaded): Promise<SaveResult> {
    if (error instanceof EngineError && error.code === 'externalEditConflict') {
      // The words went with their paragraph into the text as the file holds it now: they are an edit of it, still to be saved.
      if (await this.followParagraph(workId, loaded)) return 'saved';
      this.askWhichToKeep(nowInSeconds());
      return 'conflict';
    }
    this.saveState.set('unsaved');
    return 'failed';
  }

  private async onOutside(change: OutsideChange): Promise<void> {
    if (this.roots.active()) return;
    // While a branch is being opened the editor still shows the one before it, or none: the change is looked at once the editor is free.
    if (this.publishing || this.editorBusy()) {
      this.deferredOutside.hold(change);
      return;
    }
    const work = this.work();
    const loaded = this.loaded();
    if (!work || !loaded || change.workId !== work.id || change.branchId !== loaded.view.id) return;
    // With the question open and the file changed again, the question presents the newer version.
    if (this.conflict()) await this.present(change.modifiedAt);
    else if (this.wroteElsewhere()) this.askWhenSheStops(change.modifiedAt);
    else await this.reloadOutside(work.id, loaded, change.modifiedAt);
  }

  /** Whether the editor has words to save that are not only those of a paragraph open where its Vista draws it. */
  private wroteElsewhere(): boolean {
    return this.scheduler.unsaved && !this.writingParagraph();
  }

  /** Whether the author has written in a paragraph that is open where its Vista draws it. */
  private writingParagraph(): boolean {
    return this.bridge.editor?.paragraphWritten() ?? false;
  }

  /**
   * The file changed while the author writes a paragraph where its Vista draws it. When that paragraph is all she has unsaved and it
   * has one sure place in the file as it is now, the editor shows the file and her words go to that place. False when it is not sure:
   * the editor keeps what it had, and she has to be asked.
   */
  private async followParagraph(workId: string, loaded: Loaded): Promise<boolean> {
    const editor = this.bridge.editor;
    if (!editor || !this.writingParagraph()) return false;
    const theirs = await this.engine.peekBranch(workId, loaded.view.id).catch(() => null);
    if (this.loaded() !== loaded) return true;
    if (!theirs || !editor.paragraphFits(theirs.blocks)) return false;
    const fresh = await this.engine.openBranch(workId, loaded.view.id);
    if (this.loaded() !== loaded) return true;
    if (!editor.paragraphFits(fresh.blocks)) return false;
    this.show(fresh);
    if (this.frozen) editor.setEditable(false);
    return true;
  }

  /** What `followParagraph` does for a change that no save ran into yet; asks which text to keep when it cannot. */
  private async followOrAsk(workId: string, loaded: Loaded, modifiedAt: number): Promise<void> {
    await this.scheduler.idle();
    if (this.loaded() !== loaded || this.conflict()) return;
    if (this.editorBusy()) {
      this.deferredOutside.hold({ workId, branchId: loaded.view.id, modifiedAt });
      return;
    }
    if (await this.followParagraph(workId, loaded) || this.conflict()) return;
    this.askWhichToKeep(modifiedAt);
  }

  private async reloadOutside(workId: string, loaded: Loaded, modifiedAt?: number, afterRefusal = false): Promise<void> {
    if (this.writingParagraph()) {
      await this.followOrAsk(workId, loaded, modifiedAt ?? nowInSeconds());
      return;
    }
    const revision = loaded.revision;
    const fresh = await this.engine.openBranch(workId, loaded.view.id);
    if (this.loaded() !== loaded || loaded.revision !== revision || (this.publishing && !afterRefusal)) return;
    this.showOutside(workId, loaded, fresh, modifiedAt ?? fresh.modifiedAt);
  }

  private showOutside(workId: string, loaded: Loaded, fresh: BranchView, modifiedAt: number): void {
    if (this.editorBusy()) {
      this.deferredOutside.hold({ workId, branchId: loaded.view.id, modifiedAt });
      return;
    }
    const unsaved = this.scheduler.unsaved && !this.bridge.editor?.paragraphFits(fresh.blocks);
    if (unsaved || this.scheduler.waitingForConflict) {
      this.askWhichToKeep(modifiedAt);
    } else if (loaded.revision !== fresh.revision) {
      this.takeIn(fresh);
    }
  }

  /** Shows what another program left in the open text, with the caret where it was and the new words marked. */
  private takeIn(fresh: BranchView): void {
    this.show(fresh, 'outside');
  }

  /** Asks which version to keep once she has stopped writing: the question never takes the caret from her. Nothing is saved meanwhile. */
  private askWhenSheStops(modifiedAt: number): void {
    this.scheduler.pause();
    if (this.asking) clearTimeout(this.asking.timer);
    const left = AUTOSAVE_MS - (Date.now() - this.typedAt);
    if (left <= 0) return this.askWhichToKeep(modifiedAt);
    this.asking = { modifiedAt, timer: setTimeout(() => this.askWhenSheStops(modifiedAt), left) };
  }

  private askWhichToKeep(modifiedAt: number): void {
    this.scheduler.pause();
    this.waitNoMore();
    this.askedPart = this.loaded()?.view.id ?? null;
    void this.present(modifiedAt);
  }

  private waitNoMore(): void {
    if (this.asking) clearTimeout(this.asking.timer);
    this.asking = null;
  }

  /** Whether she was asked about the two versions of a part, which is said once. */
  wasAskedAbout(id: string): boolean {
    const asked = this.askedPart === id;
    if (asked) this.askedPart = null;
    return asked;
  }

  /**
   * The tree, the open text and the roots as other programs left the folder. A part that is missing keeps its row until she says
   * what to do with it, and so the tree waits for her too.
   */
  async followFolder(files: readonly OutsideFile[]): Promise<void> {
    const moved = new Map(files.flatMap((file) => (file.was === null ? [] : [[file.was, file.id] as const])));
    const work = this.work();
    if (!work) return;
    if (moved.size > 0) this.work.set({ ...work, nodes: movedNodes(work.nodes, moved) });
    this.followOpenPart(moved);
    const waits = files.some((file) => file.change === 'missing' && file.place === 'branch');
    if (!waits) await this.readTree();
    if (files.some((file) => file.place === 'root')) await this.roots.followFolder(files.map((file) => file.id), moved);
  }

  /** The part whose file is gone leaves the tree, and the editor when it was there: nothing is written. */
  leaveMissing(id: string): Promise<boolean> {
    if (this.loaded()?.view.id === id) this.scheduler.reset();
    return this.editTree((workId) => this.engine.treeOnDisk(workId));
  }

  /** Reads the tree again as its folder is now. */
  async readTree(): Promise<void> {
    const id = this.work()?.id;
    if (!id) return;
    const tree = await this.engine.treeOnDisk(id).catch(() => null);
    if (tree) this.work.update((work) => (work?.id === id ? { ...work, nodes: tree.nodes, archived: tree.archived } : work));
  }

  /** The open part has another file name: it is the same part, with what she has typed in it, which can be saved again. */
  private followOpenPart(moved: ReadonlyMap<string, string>): void {
    const loaded = this.loaded();
    const id = loaded && moved.get(loaded.view.id);
    if (!loaded || !id) return;
    this.loaded.set(loaded.movedTo(id));
    if (!this.scheduler.unsaved || this.conflict()) return;
    this.scheduler.resume();
    this.scheduler.edited();
  }

  /** Reads the open text again after something else wrote its file, unless she has words of her own in it. */
  async readOpenText(id: string): Promise<void> {
    const work = this.work();
    const loaded = this.loaded();
    if (!work || loaded?.view.id !== id) return;
    if (this.scheduler.unsaved) {
      if (!this.conflict()) this.scheduler.resume();
      return;
    }
    await this.reloadOutside(work.id, loaded).catch(() => undefined);
  }

  /**
   * Reads the other program's version as the file holds it now and puts it in the question, which
   * opens only once there is something to present, and opens showing both versions. A version that
   * differs from the one the question presented is shown at once, with the differences open, so that
   * no choice is made against a version the author has not been shown.
   */
  private async present(modifiedAt?: number): Promise<BranchView | null> {
    const work = this.work();
    const view = this.current();
    if (!work || !view) return null;
    this.reads += 1;
    const read = this.reads;
    let gone = false;
    const theirs = await this.engine.peekBranch(work.id, view.id).catch((error: unknown) => {
      gone = error instanceof EngineError && error.code === 'notFound';
      return null;
    });
    if (read === this.reads && this.current()?.id === view.id) {
      this.keepTypedText(work.id, view.id);
      // There is no other version to choose: the file is not there, and the notice says so. Her words stay in the editor.
      if (gone) {
        this.saveState.set('unsaved');
        return null;
      }
      this.conflict.set(this.questionAbout(theirs, modifiedAt));
    }
    return theirs;
  }

  /**
   * Both texts survive whichever the author picks: the other program's bytes were put in a version when the file
   * changed, and what the author typed and has not saved goes into one now, once for each text, without being written.
   */
  private keepTypedText(workId: string, branchId: string): void {
    const editor = this.bridge.editor;
    const serial = this.editSerial();
    // A paragraph being written in its Vista may be saved already: the other program's file has it no more.
    const typed = serial !== this.savedEditSerial() || this.writingParagraph();
    if (!editor || !typed || this.keptTyping === serial) return;
    this.keptTyping = serial;
    void this.engine.keepUnsavedText(workId, branchId, editor.edits()).catch(() => undefined);
  }

  /** The question as it stands once the other program's version is `theirs`. */
  private questionAbout(theirs: BranchView | null, modifiedAt: number | undefined): Conflict {
    const before = this.conflict();
    const times = [theirs?.modifiedAt, modifiedAt, before?.modifiedAt];
    return {
      modifiedAt: times.find((time) => time !== undefined) ?? nowInSeconds(),
      theirs,
      // The question opens with its two versions folded, for both are kept. Without versions the choice is for good, and one that
      // is not the one she was shown is news: then they are shown at once.
      differences: !this.keepsVersions() || (before !== null && (before.differences || this.isNewer(theirs))),
    };
  }

  /** Whether `theirs` is not the version the open question presents. */
  private isNewer(theirs: BranchView | null): boolean {
    return this.conflict()?.theirs?.revision !== theirs?.revision;
  }
}

/** What a refused write of the outputs means to the author. */
function outputsFailure(error: unknown): 'outside' | 'inside' | 'failed' {
  const code = error instanceof EngineError ? error.code : null;
  return code === 'externalEditConflict' ? 'outside' : code === 'invalid' ? 'inside' : 'failed';
}
