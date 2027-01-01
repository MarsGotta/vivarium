import { Injectable, computed, effect, inject, resource, signal, untracked } from '@angular/core';
import type { ProseEditor } from '../../editor/prose-editor';
import { es, fill } from '../../copy/es';
import type { Block, NewRelation, PropertyChange, RootContext, RootEdits, RootFieldEdit, RootProposals, RootSummary, RootType, RootView } from '../../engine/bindings';
import { EngineError } from '../../engine/error';
import { Engine } from '../../engine/engine.service';
import { pageOfEntry } from '../../rules/notebook/notebook';
import { type SaveResult, SaveScheduler, WINDOW_TIMERS } from '../../rules/writing/autosave';
import { reorderSiblings } from '../../rules/roots/roots';
import { OpenWorkStore } from '../tree/open-work.store';
import { type Notice, Notices } from '../base/notices.store';
import { type RootSeen, verdict } from '../../rules/roots/root-writes';
import { RootCatalogueStore } from './root-catalogue.store';
import { RootPropertiesStore, type RootWrite, stale } from './root-properties.store';

/** The root being created: its type, its group, and the name it was begun with when she came from a word of her text. */
export interface NewRootStart {
  readonly kind: RootType;
  readonly group: string | null;
  readonly word: string;
}

/** A dialog the roots and the map open: a relation between two roots, or the retirement of one. */
export type RootDialog =
  | { readonly kind: 'relation'; readonly first: string | null; readonly open: boolean }
  | { readonly kind: 'obsolete'; readonly root: RootSummary }
  | { readonly kind: 'delete'; readonly root: RootSummary };

/** What could not be done with a root; `conflict`, because another program wrote in its file and she says what stays. */
export type RootIssue = 'open' | 'create' | 'conflict' | 'save' | 'move';

/** What the text of a root is drawn from: the root itself, its template and its words. */
const drawnFrom = ({ summary, unreadable, blocks }: RootView): string => JSON.stringify([summary.id, summary.typeId, unreadable, blocks]);
const drawnAlike = (one: RootView, other: RootView): boolean => drawnFrom(one) === drawnFrom(other);

@Injectable({ providedIn: 'root' })
export class RootStore {
  private readonly engine = inject(Engine);
  private readonly properties = inject(RootPropertiesStore);
  private readonly listed = inject(RootCatalogueStore);
  private readonly notices = inject(Notices);
  /** The notice of the last root marked obsolete, while it offers to take it back. */
  private retiredSaid: Notice | null = null;
  private readonly workId = this.listed.workId;
  private readonly onItsWay = signal<string | null>(null);
  /** The root on its way to the centre. */
  readonly opening = this.onItsWay.asReadonly();
  /** Goes up whenever another place is asked for: a root that arrives after that is no longer wanted. */
  private turn = 0;
  private readonly left = signal(0);
  /** Counts each time the root's place is left, or given to another: what belonged to what stood there starts again. */
  readonly departures = this.left.asReadonly();
  private readonly scheduler = new SaveScheduler(() => this.save(), WINDOW_TIMERS);
  private readonly fields = signal(new Map<string, string>());
  private readonly aliases = signal<string[]>([]);
  /** The other names she took off the root and the file still has. */
  private readonly dropped = signal<string[]>([]);
  private proseSerial = 0;
  private savedProse = 0;
  /** What waits to be saved is the AI's proposal she created the root with: saving it confirms the root. */
  private confirming = false;
  /** The editor of the text on the page, while there is one. */
  private editor: ProseEditor | null = null;
  /** What could not be written apart from what waits to be saved, for «Volver a intentar» to do again. */
  private again: (() => Promise<unknown>) | null = null;

  private readonly start = signal<NewRootStart | null>(null);
  /** The facts the open root keeps from texts, each with where it comes from. */
  readonly kept = resource({
    params: () => {
      const work = this.workId();
      const view = this.view();
      return work && view ? { work, root: view.summary.id, revision: view.revision } : undefined;
    },
    loader: ({ params }) => this.engine.rootFacts(params.work, params.root),
  });
  /** The new root whose form stands where a root does. */
  readonly started = this.start.asReadonly();
  readonly draft = computed(() => this.start()?.kind ?? null);
  /** What the AI proposed for the open root and nobody has decided, read again whenever the root is. */
  readonly proposals = resource<RootProposals | undefined, { work: string; root: string; revision: string } | undefined>({
    params: () => {
      const work = this.workId();
      const view = this.view();
      return work && view && !view.summary.malformed ? { work, root: view.summary.id, revision: view.revision } : undefined;
    },
    loader: ({ params }) => params ? this.engine.rootProposals(params.work, params.root) : Promise.resolve(undefined),
  });
  private readonly naming = signal<string | null>(null);
  /** The root whose page is asked for a new other name. */
  readonly aliasRequest = this.naming.asReadonly();
  private readonly renaming = signal<RootSummary | null>(null);
  /** The root whose name she is asked for. */
  readonly renameTarget = this.renaming.asReadonly();
  private readonly asking = signal<RootDialog | null>(null);
  readonly dialog = this.asking.asReadonly();
  /** The root just marked obsolete, while «Deshacer» is offered. */
  private readonly onPage = signal<RootView | null>(null);
  /** The open root, as its file was last read or written. */
  readonly view = this.onPage.asReadonly();
  private readonly drawn = signal<Block[] | null>(null);
  /** What the editor of the page is made from: it changes only when the text has to be drawn again. */
  readonly loaded = this.drawn.asReadonly();
  /** The Cuaderno stands where a root does while the author reads it, with the entry they asked for. */
  readonly notebookOpen = signal(false);
  readonly notebookEntry = signal<string | null>(null);
  /** A decision or a revision asked for by its file alone: it is read at the right of its page, not opened in its form. */
  readonly notebookReading = signal<string | null>(null);
  /** The section the Cuaderno shows by itself (`decision`, `revision`); none shows every section of the kit. */
  readonly notebookSection = signal<string | null>(null);
  /** The templates stand where a root does: their list, or the editor of one (P26). */
  readonly templates = signal<{ readonly editing: string | null } | null>(null);
  readonly active = computed(() => this.draft() !== null || this.view() !== null || this.notebookOpen() || this.templates() !== null);
  readonly type = computed(() => {
    const view = this.view();
    const catalogue = this.listed.catalogue;
    return this.draft() ?? (catalogue.hasValue() ? catalogue.value().types : []).find((kind) => kind.id === view?.summary.typeId) ?? null;
  });
  private readonly openWork = inject(OpenWorkStore);
  /** An operation holds the work, one of this page or of the text: nothing of a root is changed meanwhile. */
  readonly busy = this.openWork.held;
  private readonly trouble = signal<RootIssue | null>(null);
  /** What the page or the list of roots says could not be done. */
  readonly issue = this.trouble.asReadonly();
  private readonly dirty = signal(false);
  private readonly writing = signal(false);
  /** What she wrote in the root is on its way to its file. */
  readonly saving = this.writing.asReadonly();
  readonly displayedAliases = computed(() => {
    const dropped = this.dropped();
    return [...new Set([...(this.view()?.summary.aliases ?? []), ...this.aliases()])].filter((alias) => !dropped.includes(alias));
  });

  constructor() {
    // What the open root says about itself is read again whenever its file changes.
    effect(() => {
      const work = this.workId();
      const view = this.view();
      if (!work || !view || view.summary.malformed) return;
      const { id } = view.summary;
      const at = view.revision;
      untracked(() => {
        this.properties.follow(id);
        void this.properties.load(work, id, at).catch(() => this.tell('open'));
      });
    });
    // The map, the chronology, Salud, an accepted card or another device write in the root on the screen too.
    this.engine.onRootWritten((root, revision) => void this.follow(root, revision).catch(() => undefined)).catch(() => undefined);
  }

  setWork(id: string | null): void {
    this.leave();
    this.renaming.set(null);
    this.asking.set(null);
    this.listed.setWork(id);
  }

  leave(): void {
    this.turn += 1;
    this.left.update((times) => times + 1);
    this.onItsWay.set(null);
    this.scheduler.reset();
    this.fields.set(new Map());
    this.aliases.set([]);
    this.dropped.set([]);
    this.properties.drop();
    this.properties.fresh.set(null);
    this.naming.set(null);
    this.savedProse = this.proseSerial;
    this.confirming = false;
    this.dirty.set(false);
    this.tell(null);
    this.start.set(null);
    this.onPage.set(null);
    this.drawn.set(null);
    this.notebookOpen.set(false);
    this.templates.set(null);
    this.notebookEntry.set(null);
    this.notebookReading.set(null);
    this.notebookSection.set(null);
  }

  /** Shows the Cuaderno in place of the editor, with one entry opened when the author came from it and one section of it. */
  openNotebook(entry: string | null = null, section: string | null = null): void {
    this.leave();
    // An entry asked for by its file opens on the page of its kind: Notas writes a note; Decisiones and Revisiones show theirs to be
    // read (E114), unless the caller named the page to open the form, as «Ver la decisión» does.
    const page = section ?? (entry ? pageOfEntry(entry) : null);
    const read = section === null && (page === 'decision' || page === 'revision');
    (read ? this.notebookReading : this.notebookEntry).set(entry);
    this.notebookSection.set(page);
    this.notebookOpen.set(true);
  }

  /** Shows the templates in place of the editor: the list, or the one named. */
  openTemplates(editing: string | null): void {
    this.leave();
    this.templates.set({ editing });
  }

  async open(id: string): Promise<void> {
    if (!await this.tryOpen(id)) this.tell('open');
  }

  /** As `open`, saying nothing: false when the root cannot be read. */
  async tryOpen(id: string): Promise<boolean> {
    const workId = this.workId();
    if (!workId) return true;
    const mine = (this.turn += 1);
    this.onItsWay.set(id);
    try {
      if (this.view()?.summary.id !== id) {
        const view = await this.openInTurn(workId, id);
        // What she typed in the page meanwhile is nowhere else: nothing takes its place.
        if (mine === this.turn && !this.scheduler.unsaved) this.show(view);
      } else {
        this.properties.fresh.set(null);
        await this.takeFile(workId, id);
      }
      return true;
    } catch {
      // Another place was asked for meanwhile: what became of this one no longer matters.
      return mine !== this.turn;
    } finally {
      if (mine === this.turn) this.onItsWay.set(null);
    }
  }

  /** The engine holds one open root, whose text is the one it saves: they are opened one after another, so it holds the last one asked for. */
  private opened: Promise<unknown> = Promise.resolve();
  openInTurn(workId: string, id: string): Promise<RootView> {
    const view = this.opened.then(() => this.engine.openRoot(workId, id));
    this.opened = view.catch(() => undefined);
    return view;
  }

  /** Other programs changed the files of these roots, and gave some another place: the open one is read again unless she has words of her own in it. */
  async followFolder(ids: readonly string[], moved: ReadonlyMap<string, string>): Promise<void> {
    const open = this.view()?.summary.id;
    const id = open && (moved.get(open) ?? open);
    if (!id || !ids.includes(id) || this.busy()) return;
    if (id !== open) return this.openWhereItIs(id);
    if (!this.scheduler.unsaved) await this.open(id);
  }

  /**
   * The open root at the place another program moved its file to. Words of hers that wait, or that she types meanwhile, go
   * there with it while the file holds what her page was made from; otherwise they stay on their page.
   */
  private async openWhereItIs(id: string): Promise<void> {
    const workId = this.workId();
    if (!workId) return;
    const mine = (this.turn += 1);
    this.onItsWay.set(id);
    try {
      await this.scheduler.idle();
      const view = await this.openInTurn(workId, id);
      // A save begun meanwhile asks for the old place: it ends before the page is carried to the new one.
      await this.scheduler.idle();
      const shown = this.view();
      if (mine !== this.turn || !shown) return;
      if (!this.scheduler.unsaved) this.show(view);
      // Changed as well as moved, the page keeps what it was made from: saving asks her, as with any file changed outside.
      else await this.carry(view.revision === shown.revision ? view : { ...shown, summary: { ...shown.summary, id: view.summary.id } });
    } catch {
      if (mine === this.turn) this.tell('open');
    } finally {
      if (mine === this.turn) this.onItsWay.set(null);
    }
  }

  /** The page stays as it is, with what waits to be written, on the same file at another place: it is saved there. */
  private async carry(view: RootView): Promise<void> {
    const waiting = this.properties.take();
    this.onPage.set(view);
    this.properties.follow(view.summary.id);
    this.properties.restore(waiting);
    this.scheduler.resume();
    this.tell(null);
    await this.scheduler.flush();
  }

  /** The open root as its file is, without what could not be saved. One that cannot be read stays as she sees it, with her words. */
  async discardAndReload(): Promise<void> {
    const workId = this.workId();
    const id = this.view()?.summary.id;
    if (!workId || !id || this.busy()) return;
    const release = this.openWork.hold();
    const pending = this.scheduler.hold();
    // What takes the place of the root while its file is read again stays there.
    const mine = (this.turn += 1);
    try {
      await pending;
      const view = await this.openInTurn(workId, id);
      if (mine !== this.turn) return;
      this.leave();
      this.show(view);
    } catch {
      if (mine !== this.turn) return;
      this.tell('open');
      this.scheduler.resume();
    } finally {
      this.scheduler.release();
      release();
    }
  }

  attachEditor(editor: ProseEditor): void {
    this.editor = editor;
  }

  /** The page takes its editor away: nothing of another that stands by then. */
  detachEditor(editor: ProseEditor): void {
    if (this.editor === editor) this.editor = null;
  }

  /** What another part of the page says it now holds is left out of the text. */
  showElsewhere(labels: ReadonlySet<string>): void {
    this.editor?.slots.showElsewhere(labels);
  }

  /** Nothing is typed in the text while an operation holds the work. */
  setEditable(editable: boolean): void {
    this.editor?.setEditable(editable);
  }

  askAlias(rootId: string): void {
    this.naming.set(rootId);
  }

  aliasTaken(): void {
    this.naming.set(null);
  }

  askRename(root: RootSummary): void {
    this.renaming.set(root);
  }

  renameDone(): void {
    this.renaming.set(null);
  }

  showDialog(dialog: RootDialog): void {
    this.asking.set(dialog);
  }

  closeDialog(): void {
    this.asking.set(null);
  }

  /** The form of a new root takes the root's place. */
  showForm(start: NewRootStart): void {
    this.leave();
    this.start.set(start);
  }

  /** Makes a root without leaving the open one. */
  async makeQuietly(typeId: string, name: string): Promise<string | null> {
    const workId = this.workId();
    if (!workId || !name) return null;
    try {
      const made = await this.engine.createRoot(workId, typeId, name, null);
      return made.summary.id;
    } catch {
      this.tell('create');
      return null;
    }
  }

  /** A change to another root's file, from this root's page, which may say what the other file now writes. */
  async changeElsewhere(rootId: string, change: PropertyChange): Promise<boolean> {
    const workId = this.workId();
    if (!workId || !(await this.flush())) return false;
    try {
      await this.changeFresh(workId, rootId, change);
      const view = this.view();
      if (view) await this.properties.load(workId, view.summary.id, view.revision);
      return true;
    } catch (error) {
      this.refused(error);
      return false;
    }
  }

  /**
   * Writes on another root's file. Refused because it moved on in between, it is done again once, while the piece it touches
   * is still as it was read.
   */
  private async changeFresh(workId: string, rootId: string, change: PropertyChange): Promise<void> {
    const read = async (): Promise<RootSeen> => ({ data: await this.engine.rootProperties(workId, rootId), description: '' });
    const had = await read();
    try {
      await this.engine.changeRootProperty(workId, rootId, had.data.revision, change);
    } catch (error) {
      if (!stale(error)) throw error;
      const now = await read();
      const found = verdict(change, had, now);
      if (found === 'clash') throw error;
      if (found === 'apply') await this.engine.changeRootProperty(workId, rootId, now.data.revision, change);
    }
  }

  /** The relationship made of a connection one of the two files writes; answers its id. */
  async rootOfConnection(file: string, withRoot: string): Promise<string | null> {
    const workId = this.workId();
    if (!workId || !(await this.flush())) return null;
    try {
      const { revision } = await this.engine.rootProperties(workId, file);
      const made = await this.engine.createConnectionRoot(workId, file, revision, withRoot);
      return made.view.summary.id;
    } catch {
      this.tell('create');
      return null;
    }
  }

  /**
   * The revision a change asked from the list goes with: the one the page or the list holds as she presses. The root a menu or
   * a question was opened with keeps the one of then.
   */
  private revisionNow(root: Pick<RootSummary, 'id' | 'revision'>): string {
    const view = this.view();
    return view?.summary.id === root.id ? view.revision : this.listed.row(root.id)?.revision ?? root.revision;
  }

  /** A change refused because the root is another now: the list and its page are read again, so that trying again can work. */
  private async readIfStale(workId: string, rootId: string, error: unknown): Promise<never> {
    if (stale(error)) {
      this.listed.catalogue.reload();
      await this.takeFile(workId, rootId).catch(() => undefined);
    }
    throw error;
  }

  async rename(root: RootSummary, name: string): Promise<void> {
    const workId = this.workId();
    if (!workId) throw new Error('No open work');
    const before = this.view();
    const saved = await this.engine.renameRoot(workId, root.id, this.revisionNow(root), name)
      .catch((error: unknown) => this.readIfStale(workId, root.id, error));
    this.listed.put(saved.summary);
    if (before?.summary.id === root.id) this.onPage.set(saved);
    else await this.open(saved.summary.id);
  }

  /** Makes the relationship between two roots, or finds the one the pair already has. */
  async createRelation(first: string, second: string, label: string): Promise<NewRelation> {
    const workId = this.workId();
    if (!workId) throw new Error('No open work');
    const made = await this.engine.createRelation(workId, first, second, label);
    return made;
  }

  /**
   * Marks a root obsolete. The file stays; with a replacement it opens as the replacement. With `takeBack`, it is said in
   * the passing notice that offers it.
   */
  async deprecate(root: RootSummary, replacement: string | null, takeBack?: () => void): Promise<void> {
    const workId = this.workId();
    if (!workId || !(await this.savedFirst(root.id))) throw new Error('No open work, or words of the root that could not be saved');
    const before = this.view();
    await this.engine.deprecateRoot(workId, root.id, this.revisionNow(root), replacement)
      .catch((error: unknown) => this.readIfStale(workId, root.id, error));
    if (takeBack) {
      const copy = es.roots.obsoleteDialog;
      this.retiredSaid = this.notices.say({ text: fill(copy.done, { name: root.name }), icon: 'check', action: { label: copy.undo, run: takeBack } });
    }
    if (replacement && before?.summary.id === root.id) await this.open(replacement);
    else await this.takeFile(workId, root.id);
  }

  /** Deletes a root. The version history keeps a copy; when it is the open one, who asks puts the text in its place. */
  async remove(root: RootSummary): Promise<void> {
    const workId = this.workId();
    if (!workId) throw new Error('No open work');
    await this.engine.deleteRoot(workId, root.id, this.revisionNow(root))
      .catch((error: unknown) => this.readIfStale(workId, root.id, error));
  }

  /** Says how a root goes to the editorial team in a chat turn. What she wrote in it is saved first, when it is the open one. */
  async setContext(root: Pick<RootSummary, 'id' | 'revision'>, context: RootContext): Promise<boolean> {
    const workId = this.workId();
    if (!workId || !(await this.savedFirst(root.id))) return false;
    try {
      const saved = await this.engine.setRootContext(workId, root.id, this.revisionNow(root), context);
      this.listed.put(saved.summary);
      await this.takeFile(workId, root.id);
      return true;
    } catch {
      this.notWritten(() => this.setContext(root, context));
      this.listed.catalogue.reload();
      return false;
    }
  }

  /** Changes fields of a root from a view inside a text. What she wrote in it is saved first, when it is the open one. */
  async reviseFields(rootId: string, revision: string, fields: RootFieldEdit[]): Promise<boolean> {
    const workId = this.workId();
    if (!workId || !(await this.savedFirst(rootId))) return false;
    const view = this.view();
    try {
      const saved = await this.engine.setRootFields(workId, rootId, view?.summary.id === rootId ? view.revision : revision, fields);
      this.listed.put(saved.summary);
      await this.takeFile(workId, rootId);
      return true;
    } catch {
      this.notWritten(() => this.reviseFields(rootId, revision, fields));
      this.listed.catalogue.reload();
      return false;
    }
  }

  /** Brings an obsolete root back, from its card or from the notice that offers to take it back. */
  async reactivate(root: Pick<RootSummary, 'id' | 'revision'>): Promise<void> {
    const workId = this.workId();
    if (!workId || !(await this.savedFirst(root.id))) throw new Error('No open work, or words of the root that could not be saved');
    await this.engine.reactivateRoot(workId, root.id, this.revisionNow(root))
      .catch((error: unknown) => this.readIfStale(workId, root.id, error));
    this.notices.drop(this.retiredSaid);
    await this.takeFile(workId, root.id);
  }

  /** Gives the open root, which names no type, the one the author chose. */
  async setType(typeId: string): Promise<boolean> {
    const workId = this.workId();
    const view = this.view();
    if (!workId || !view) return false;
    try {
      const saved = await this.engine.setRootType(workId, view.summary.id, view.revision, typeId);
      this.show(saved);
      this.tell(null);
      return true;
    } catch {
      this.notWritten(() => this.setType(typeId));
      return false;
    }
  }

  async reorder(id: string, target: string, before: boolean): Promise<void> {
    const workId = this.workId();
    if (!workId || !this.listed.catalogue.hasValue()) return;
    const order = reorderSiblings(this.listed.catalogue.value().roots, id, target, before);
    if (!order.length) return;
    try {
      const changed = await this.engine.reorderRoots(workId, order.map((root) => [root.id, root.revision]));
      changed.forEach((root) => this.listed.put(root));
      const view = this.view();
      const summary = changed.find((root) => root.id === view?.summary.id);
      if (view && summary) this.onPage.set({ ...view, summary, revision: summary.revision });
      this.tell(null);
    } catch {
      this.tell('move');
      this.listed.catalogue.reload();
    }
  }

  async moveToGroup(root: RootSummary, groupId: string): Promise<boolean> {
    const workId = this.workId();
    if (!workId || root.groupId === groupId) return false;
    const before = this.view();
    try {
      const saved = await this.engine.moveRootToGroup(workId, root, groupId, this.revisionNow(root));
      this.listed.put(saved.summary, root.id);
      if (before?.summary.id === root.id) this.show(saved);
      else this.tell(null);
      return true;
    } catch {
      this.tell('move');
      this.listed.catalogue.reload();
      return false;
    }
  }

  show(view: RootView): void {
    // The same root read again keeps the changes that still wait, to be written over what it says now.
    const waiting = this.view()?.summary.id === view.summary.id ? this.properties.take() : null;
    this.leave();
    this.onPage.set(view);
    this.drawn.set(view.unreadable === null ? view.blocks : null);
    if (!waiting?.writes.length) return;
    this.properties.restore(waiting);
    this.edited();
  }

  /** Words written for the root on the page that the engine did not take: changes not saved yet, where she sees them and saves them. */
  keepUnsaved(fields: ReadonlyMap<string, string>, blocks: Block[] | null, error: unknown): void {
    this.confirming = true;
    this.fields.set(new Map(fields));
    if (blocks) {
      this.drawn.set(blocks);
      this.proseSerial += 1;
    }
    this.edited();
    this.refused(error);
  }

  /** A change to one field of the kit, saved by itself: the label the head of a relationship sets. */
  changeField(key: string, value: string): void {
    this.fields.update((fields) => new Map(fields).set(key, value));
    this.edited();
  }

  /** What she typed for a field and the file does not hold yet, when the AI's proposal could not be saved with the new root. */
  pendingField(key: string): string | undefined {
    return this.fields().get(key);
  }

  addAlias(alias: string): void {
    const value = alias.trim();
    if (!value || this.displayedAliases().includes(value)) return;
    this.dropped.update((dropped) => dropped.filter((name) => name !== value));
    this.aliases.update((aliases) => [...aliases, value]);
    this.edited();
  }

  /** Takes a name off the open root. One added a moment ago may be on its way to the file, so it is always said. */
  dropAlias(alias: string): void {
    if (!this.displayedAliases().includes(alias)) return;
    this.aliases.update((aliases) => aliases.filter((name) => name !== alias));
    this.dropped.update((dropped) => [...dropped, alias]);
    this.edited();
  }

  changeProse(): void {
    this.proseSerial += 1;
    this.edited();
  }

  /** A change to what the open root says of itself. `now` writes it at once; otherwise it waits for a pause in the typing. */
  change(write: RootWrite, now = true): Promise<boolean> {
    if (!this.view()) return Promise.resolve(false);
    this.properties.push(write);
    this.edited();
    return now ? this.flush() : Promise.resolve(true);
  }

  /** A change beside the text of a root left its file as `view` says: the page takes it, when it is still on that root. */
  showSaved(view: RootView): boolean {
    if (this.view()?.summary.id !== view.summary.id) return false;
    this.onPage.set(view);
    return true;
  }

  /** The open root's file has another revision after a change made beside its text: the page stays as it is. */
  revise(rootId: string, revision: string): void {
    const view = this.view();
    if (view?.summary.id !== rootId || view.revision === revision) return;
    this.onPage.set({ ...view, revision, summary: { ...view.summary, revision } });
  }

  async flush(): Promise<boolean> {
    await this.scheduler.flush();
    return !this.scheduler.unsaved;
  }

  /** «Volver a intentar»: what could not be written is done again, and with no such thing what waits is saved. */
  async retry(): Promise<void> {
    const again = this.again;
    if (!again) return void await this.flush();
    this.tell(null);
    await again();
  }

  /** Saves what she wrote in a root that something else is about to write in. False when it cannot be: nothing is written over it. */
  async savedFirst(rootId: string): Promise<boolean> {
    return this.view()?.summary.id !== rootId || this.flush();
  }

  private edited(): void {
    this.dirty.set(true);
    this.scheduler.edited();
  }

  private async save(): Promise<SaveResult> {
    const workId = this.workId();
    const view = this.view();
    if (!workId || !view) return 'failed';
    const own = this.ownPending();
    if (!own && !this.properties.pending) {
      this.dirty.set(false);
      return 'saved';
    }
    this.writing.set(true);
    try {
      if (own && !(await this.writeText(workId, view))) return 'failed';
      await this.writeProperties(workId, view.summary.id);
      this.tell(null);
      return 'saved';
    } catch (error) {
      return this.refused(error);
    } finally {
      this.writing.set(false);
    }
  }

  /** A property or a connection is written without the text's editor, which may not stand yet on a page just opened. */
  private async writeText(workId: string, view: RootView): Promise<boolean> {
    const editor = this.editor;
    if (!editor) return false;
    await this.writeOwn(workId, view, editor);
    return true;
  }

  /** The text, the fields of the kit and the other names, as `save_root` takes them. */
  private async writeOwn(workId: string, view: RootView, editor: ProseEditor): Promise<void> {
    const serial = this.proseSerial;
    const blocks = serial === this.savedProse ? null : editor.edits();
    const fields = this.fields();
    const aliases = this.aliases();
    const dropped = this.dropped();
    const changes: RootEdits = {
      blocks, given: view.given, fields: [...fields].map(([key, value]) => ({ key, value })), aliases, records: [],
      ...(dropped.length ? { dropped } : {}), ...(this.confirming ? { confirm: true } : {}),
    };
    const saved = await this.engine.saveRoot(workId, view.summary.id, view.revision, changes);
    if (blocks) editor.acknowledge(blocks);
    this.savedProse = serial;
    this.confirming = false;
    this.aliases.update((current) => current.filter((alias) => !aliases.includes(alias)));
    this.dropped.update((current) => current.filter((alias) => !dropped.includes(alias)));
    this.accept(saved, fields);
  }

  private async writeProperties(workId: string, rootId: string): Promise<void> {
    const base = this.view();
    if (!this.properties.pending || base?.summary.id !== rootId) return;
    const { revision, movedOn } = await this.properties.write(workId, rootId, base.revision);
    if (!movedOn) return this.revise(rootId, revision);
    await this.takeFile(workId, rootId);
  }

  /** Something else wrote in a root and left its file at `revision`: the page takes it, unless its own save already did. */
  private async follow(rootId: string, revision: string): Promise<void> {
    await this.scheduler.idle();
    const workId = this.workId();
    const view = this.view();
    if (workId && view?.summary.id === rootId && view.revision !== revision) await this.takeFile(workId, rootId);
  }

  /** Vivarium wrote in the work, as it does when a part that this root names moves: the page takes its file as it is now. */
  async followWork(): Promise<void> {
    const [workId, id] = [this.workId(), this.view()?.summary.id];
    if (workId && id) await this.takeFile(workId, id);
  }

  /**
   * The page takes the file of its root as it is now. While the text is the same, the one she is writing in stays, with its caret.
   * With words of hers still unsaved the page keeps its own: saving them brings what Vivarium wrote in the header, or says that
   * another program was there.
   */
  async takeFile(workId: string, rootId: string): Promise<void> {
    const shown = this.view();
    if (shown?.summary.id !== rootId || this.ownPending()) return;
    const view = await this.readAgain(workId, shown);
    // Something was saved, or another root opened, while the file was read: what was read may be the older one.
    if (this.view() !== shown) return this.takeFile(workId, rootId);
    if (!view || this.ownPending()) return;
    if (view.summary.id !== rootId) return this.show(view);
    this.take(view);
    if (!drawnAlike(view, shown)) this.drawn.set(view.unreadable === null ? view.blocks : null);
  }

  /**
   * The file of the root `shown`, which the engine opens again when its text is another, though it may draw the same: her words are
   * saved over the text the engine holds. Never while another root takes its place.
   */
  private async readAgain(workId: string, shown: RootView): Promise<RootView | null> {
    const { id } = shown.summary;
    const now = await this.engine.peekRoot(workId, id);
    if (drawnAlike(now, shown) && now.given === shown.given) return now;
    const stays = this.view() === shown && (this.opening() ?? id) === id;
    return stays ? this.openInTurn(workId, id) : null;
  }

  /** What the file of the open root says of it now. */
  private take(view: RootView): void {
    this.onPage.set(view);
    this.listed.put(view.summary);
    if (!this.scheduler.unsaved) this.tell(null);
  }

  /** Whether her text, the kit's fields or the other names wait to be saved. */
  private ownPending(): boolean {
    return this.proseSerial !== this.savedProse || this.fields().size > 0 || this.aliases().length > 0 || this.dropped().length > 0;
  }

  /** Says what could not be done, or that all is well. While she is asked which text stays nothing is saved, so nothing takes the place of that question. */
  tell(issue: RootIssue | null): void {
    if (this.scheduler.waitingForConflict) return;
    this.again = null;
    this.trouble.set(issue);
  }

  private notWritten(again: () => Promise<unknown>): void {
    this.tell('save');
    this.again = again;
  }

  private refused(error: unknown): SaveResult {
    const conflict = error instanceof EngineError && error.code === 'externalEditConflict';
    this.tell(conflict ? 'conflict' : 'save');
    if (conflict) this.properties.keepInSight();
    return conflict ? 'conflict' : 'failed';
  }

  private accept(view: RootView, fields: ReadonlyMap<string, string>): void {
    this.onPage.set(view);
    this.fields.update((current) => new Map([...current].filter(([key, value]) => fields.get(key) !== value)));
    this.listed.put(view.summary);
    this.dirty.set(this.ownPending());
  }
}
