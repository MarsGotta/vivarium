import { Injectable, computed, effect, inject, resource, signal, untracked } from '@angular/core';
import type { ProseEditor } from '../editor/prose-editor';
import { es } from '../copy/es';
import { mediaCopy, mediaRefusal } from '../copy/media';
import type { Block, NewRelation, PropertyChange, RootContext, RootEdits, RootFieldEdit, RootFill, RootMediaEdit, RootProposals, RootSummary, RootType, RootView } from '../engine/bindings';
import { EngineError } from '../engine/client';
import { Engine } from '../engine/engine.service';
import { type SaveResult, SaveScheduler, WINDOW_TIMERS } from '../rules/autosave';
import { kindOfName } from '../rules/root-media';
import { newBlockId } from '../rules/ids';
import { reorderSiblings } from '../rules/roots';
import { bytesOf } from '../engine/media-bytes';
import { heldForm } from './held-forms';
import { type RootSeen, verdict } from '../rules/root-writes';
import { RootPropertiesStore, type RootWrite, stale } from './root-properties.store';

/** The root being created: its type, its group, and the name it was begun with when she came from a word of her text. */
export interface NewRootStart {
  readonly kind: RootType;
  readonly group: string | null;
  readonly word: string;
}

/** What she has typed for the root being created, and what she keeps of the AI's proposal. */
interface NewRoot {
  readonly name: string;
  readonly fill: RootFill | null;
  readonly values: Readonly<Record<string, string>>;
  readonly prose: string;
}

/** A dialog the roots and the map open: a relation between two roots, or the retirement of one. */
export type RootDialog =
  | { readonly kind: 'relation'; readonly first: string | null; readonly open: boolean }
  | { readonly kind: 'obsolete'; readonly root: RootSummary }
  | { readonly kind: 'delete'; readonly root: RootSummary };

/** What asking the AI to fill the root being created has come to. Nothing of it is written. */
export type FillState =
  | { readonly step: 'idle' }
  | { readonly step: 'running' }
  | { readonly step: 'proposal'; readonly fill: RootFill }
  | { readonly step: 'failed'; readonly fill?: RootFill };

@Injectable({ providedIn: 'root' })
export class RootStore {
  private readonly engine = inject(Engine);
  private readonly properties = inject(RootPropertiesStore);
  private readonly workId = signal<string | null>(null);
  /** A root is on its way to the centre. */
  readonly opening = signal(false);
  private readonly scheduler = new SaveScheduler(() => this.save(), WINDOW_TIMERS);
  private readonly fields = signal(new Map<string, string>());
  private readonly aliases = signal<string[]>([]);
  /** The other names she took off the root and the file still has. */
  private readonly dropped = signal<string[]>([]);
  private proseSerial = 0;
  private savedProse = 0;
  /** What waits to be saved is the AI's proposal she created the root with: saving it confirms the root. */
  private confirming = false;
  editor: ProseEditor | null = null;

  readonly catalogue = resource({
    params: () => this.workId() ?? undefined,
    loader: ({ params }) => this.engine.listRoots(params),
  });
  /** How each root the author has opened or changed goes to the team; the others are asked as «cuando se menciona». */
  private readonly known = signal<ReadonlyMap<string, RootContext>>(new Map());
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
  readonly draft = computed(() => this.start()?.kind ?? null);
  /** Opens a new root's form again, in its work: the store of the work, which knows the way, gives it. */
  comeBackTo: ((work: string, start: NewRootStart) => unknown) | null = null;
  /** The new root's form, kept while she is elsewhere: Escape or creating the root lets it go. */
  private readonly newRoot = heldForm<NewRoot>(() => {
    const start = this.start();
    return `root/${this.workId() ?? ''}/${start?.kind.id ?? ''}/${start?.group ?? ''}/${start?.word ?? ''}`;
  }, () => {
    const [work, start] = [this.workId(), this.start()];
    return { name: es.unsaved.where.root, show: () => work && start && this.comeBackTo?.(work, start) };
  }, { name: '', fill: null, values: {}, prose: '' });
  /** What the AI proposed for the open root and nobody has decided, read again whenever the root is. */
  readonly proposals = resource<RootProposals | undefined, { work: string; root: string; revision: string } | undefined>({
    params: () => {
      const work = this.workId();
      const view = this.view();
      return work && view && !view.summary.malformed ? { work, root: view.summary.id, revision: view.revision } : undefined;
    },
    loader: ({ params }) => params ? this.engine.rootProposals(params.work, params.root) : Promise.resolve(undefined),
  });
  readonly aliasRequest = signal<string | null>(null);
  readonly renameTarget = signal<RootSummary | null>(null);
  readonly dialog = signal<RootDialog | null>(null);
  /** The root just marked obsolete, while «Deshacer» is offered. */
  readonly retired = signal<{ readonly id: string; readonly name: string } | null>(null);
  readonly fillState = signal<FillState>({ step: 'idle' });
  private fillRun = 0;
  /** What the author will keep of the AI's proposal: its values, which they can still change. */
  readonly fillValues = computed(() => this.newRoot().values);
  readonly fillProse = computed(() => this.newRoot().prose);
  readonly view = signal<RootView | null>(null);
  readonly loaded = signal<Block[] | null>(null);
  /** The Cuaderno stands where a root does while the author reads it, with the entry they asked for. */
  readonly notebookOpen = signal(false);
  readonly notebookEntry = signal<string | null>(null);
  /** The section the Cuaderno shows by itself (`decision`, `revision`); none shows every section of the kit. */
  readonly notebookSection = signal<string | null>(null);
  /** The templates stand where a root does: their list, or the editor of one (P26). */
  readonly templates = signal<{ readonly editing: string | null } | null>(null);
  readonly active = computed(() => this.draft() !== null || this.view() !== null || this.notebookOpen() || this.templates() !== null);
  readonly type = computed(() => {
    const view = this.view();
    return this.draft() ?? (this.catalogue.hasValue() ? this.catalogue.value().types : []).find((kind) => kind.id === view?.summary.typeId) ?? null;
  });
  readonly busy = signal(false);
  readonly name = computed(() => this.newRoot().name);
  readonly kitName = signal('');
  readonly issue = signal<'open' | 'create' | 'conflict' | 'save' | 'move' | null>(null);
  readonly unsaved = signal(false);
  /** What she wrote in the root is on its way to its file. */
  readonly saving = signal(false);
  /** Why a picture or a file was not added, in one calm line; none while all goes well. */
  readonly mediaNotice = signal<string | null>(null);
  readonly displayedAliases = computed(() => {
    const dropped = this.dropped();
    return [...new Set([...(this.view()?.summary.aliases ?? []), ...this.aliases()])].filter((alias) => !dropped.includes(alias));
  });

  /** What the open root says about itself is read again whenever its file changes. */
  private readonly followed = effect(() => {
    const work = this.workId();
    const view = this.view();
    if (!work || !view || view.summary.malformed) return;
    const { id } = view.summary;
    const at = view.revision;
    untracked(() => {
      this.properties.follow(id);
      void this.properties.load(work, id, at).catch(() => this.issue.set('open'));
    });
  });

  setWork(id: string | null, kit = ''): void {
    this.leave();
    this.renameTarget.set(null);
    this.dialog.set(null);
    this.retired.set(null);
    this.workId.set(id);
    this.kitName.set(kit);
  }

  leave(): void {
    this.scheduler.reset();
    this.fields.set(new Map());
    this.aliases.set([]);
    this.dropped.set([]);
    this.properties.drop();
    this.properties.fresh.set(null);
    this.aliasRequest.set(null);
    this.savedProse = this.proseSerial;
    this.confirming = false;
    this.unsaved.set(false);
    this.issue.set(null);
    this.start.set(null);
    this.fillRun += 1;
    this.fillState.set({ step: 'idle' });
    this.view.set(null);
    this.loaded.set(null);
    this.notebookOpen.set(false);
    this.templates.set(null);
    this.notebookEntry.set(null);
    this.notebookSection.set(null);
    this.mediaNotice.set(null);
  }

  /** Shows the Cuaderno in place of the editor, with one entry opened when the author came from it and one section of it. */
  openNotebook(entry: string | null = null, section: string | null = null): void {
    this.leave();
    this.notebookEntry.set(entry);
    // A note asked for by its file opens on the page of Notas, where notes are written.
    this.notebookSection.set(section ?? (entry?.startsWith('notebook/notes/') ? 'note' : null));
    this.notebookOpen.set(true);
  }

  /** Shows the templates in place of the editor: the list, or the one named. */
  openTemplates(editing: string | null): void {
    this.leave();
    this.templates.set({ editing });
  }

  async open(id: string): Promise<void> {
    const workId = this.workId();
    if (!workId) return;
    this.opening.set(true);
    try {
      const view = await this.engine.openRoot(workId, id);
      this.show(view);
    } catch {
      this.issue.set('open');
    } finally {
      this.opening.set(false);
    }
  }

  /** Other programs changed the files of these roots, and gave some another place: the list is read again, and so is the open one unless she has words of her own in it. */
  async followFolder(ids: readonly string[], moved: ReadonlyMap<string, string>): Promise<void> {
    this.catalogue.reload();
    const open = this.view()?.summary.id;
    const id = open && (moved.get(open) ?? open);
    if (!id || !ids.includes(id) || this.scheduler.unsaved || this.busy()) return;
    await this.open(id);
  }

  async discardAndReload(): Promise<void> {
    const id = this.view()?.summary.id;
    if (!id || this.busy()) return;
    this.busy.set(true);
    const pending = this.scheduler.hold();
    try {
      await pending;
      this.leave();
      await this.open(id);
      this.catalogue.reload();
    } finally {
      this.scheduler.release();
      this.busy.set(false);
    }
  }

  /** Opens the form of a new root: with what she left in it, or with the word she came from as its name. */
  prepare(kind: RootType, group: string | null, word = ''): void {
    this.leave();
    this.start.set({ kind, group, word });
    if (!this.newRoot.typed()) this.newRoot.begin({ name: word, fill: null, values: {}, prose: '' });
    const { fill } = this.newRoot();
    if (fill) this.fillState.set({ step: 'proposal', fill });
  }

  changeName(name: string): void {
    this.newRoot.set({ ...this.newRoot(), name });
  }

  /** She does not want the new root: its form is let go. */
  cancelDraft(): void {
    this.newRoot.drop();
    this.leave();
  }

  async create(): Promise<void> {
    const workId = this.workId();
    const kind = this.draft();
    const name = this.name().trim();
    if (!workId || !kind || !name || this.busy()) return;
    this.busy.set(true);
    try {
      const proposed = this.fillState().step === 'proposal';
      const view = await this.engine.createRoot(workId, kind.id, name, this.start()?.group ?? null);
      if (proposed) await this.keepFill(workId, view);
      else this.showNew(view);
    } catch {
      this.issue.set('create');
    } finally {
      this.busy.set(false);
    }
  }

  /** Makes a root without leaving the open one, which stays the one the engine saves. */
  async makeQuietly(typeId: string, name: string): Promise<string | null> {
    const workId = this.workId();
    const open = this.view()?.summary.id;
    if (!workId || !name || !(await this.flush())) return null;
    try {
      const made = await this.engine.createRoot(workId, typeId, name, null);
      this.catalogue.reload();
      if (open) await this.engine.openRoot(workId, open);
      return made.summary.id;
    } catch {
      this.issue.set('create');
      return null;
    }
  }

  /** A change to another root's file, from this root's page: the engine is left on the open one again. */
  async changeElsewhere(rootId: string, change: PropertyChange): Promise<boolean> {
    const workId = this.workId();
    if (!workId || !(await this.flush())) return false;
    try {
      await this.changeFresh(workId, rootId, change);
      await this.readAgain(workId);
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

  /** The open root, when there is one, may say what another file now writes. */
  private async readAgain(workId: string): Promise<void> {
    const view = this.view();
    if (!view) return;
    await this.engine.openRoot(workId, view.summary.id);
    await this.properties.load(workId, view.summary.id, view.revision);
  }

  /** The relationship made of a connection one of the two files writes; answers its id. */
  async rootOfConnection(file: string, withRoot: string): Promise<string | null> {
    const workId = this.workId();
    if (!workId || !(await this.flush())) return null;
    try {
      const { revision } = await this.engine.rootProperties(workId, file);
      const made = await this.engine.createConnectionRoot(workId, file, revision, withRoot);
      this.catalogue.reload();
      return made.view.summary.id;
    } catch {
      this.issue.set('create');
      return null;
    }
  }

  /** The root is made: its form has done its work, and its page takes its place. */
  private showNew(view: RootView): void {
    this.newRoot.drop();
    this.updateCatalogue(view.summary);
    this.show(view);
    this.properties.fresh.set(view.summary.id);
  }

  /**
   * The author created the root with the AI's proposal in the form: what is left of it is written now. If it cannot be, the root is
   * there all the same, so her words go to its page as changes not saved yet, where she sees them and saves them again.
   */
  private async keepFill(workId: string, view: RootView): Promise<void> {
    const fields = Object.entries(this.fillValues()).filter(([, value]) => value.trim()).map(([key, value]) => ({ key, value: value.trim() }));
    const prose = this.fillProse().trim();
    const blocks = prose
      ? prose.split(/\n{2,}/).map((text) => ({ kind: 'paragraph' as const, id: newBlockId(), runs: [{ text: text.trim(), bold: false, italic: false, strike: false, code: false, link: null }] }))
      : null;
    if (!fields.length && !blocks) return this.showNew(view);
    try {
      this.showNew(await this.engine.saveRoot(workId, view.summary.id, view.revision, { blocks, fields, aliases: [], records: [], confirm: true }));
    } catch (error) {
      this.showNew(view);
      this.confirming = true;
      this.fields.set(new Map(fields.map(({ key, value }) => [key, value])));
      if (blocks) {
        this.loaded.set(blocks);
        this.proseSerial += 1;
      }
      this.edited();
      this.refused(error);
    }
  }

  /** What the AI proposed for a field of the root being created, while its proposal is shown. */
  filled(key: string): string | undefined {
    return this.fillState().step === 'proposal' ? this.fillValues()[key] : undefined;
  }

  changeFill(key: string, value: string): void {
    const now = this.newRoot();
    this.newRoot.set({ ...now, values: { ...now.values, [key]: value } });
  }

  changeFillProse(prose: string): void {
    this.newRoot.set({ ...this.newRoot(), prose });
  }

  async rename(root: RootSummary, name: string): Promise<void> {
    const workId = this.workId();
    if (!workId) throw new Error('No open work');
    const before = this.view();
    const base = before?.summary.id === root.id ? before.revision : root.revision;
    const saved = await this.engine.renameRoot(workId, root.id, base, name);
    this.updateCatalogue(saved.summary);
    if (before?.summary.id === root.id) this.view.set(saved);
    else this.show(saved);
  }

  /** Makes the relationship between two roots, or finds the one the pair already has. */
  async createRelation(first: string, second: string, label: string): Promise<NewRelation> {
    const workId = this.workId();
    if (!workId) throw new Error('No open work');
    const made = await this.engine.createRelation(workId, first, second, label);
    this.catalogue.reload();
    return made;
  }

  /** Marks a root obsolete. The file stays; with a replacement it opens as the replacement. */
  async deprecate(root: RootSummary, replacement: string | null): Promise<void> {
    const workId = this.workId();
    if (!workId) throw new Error('No open work');
    const before = this.view();
    const base = before?.summary.id === root.id ? before.revision : root.revision;
    const saved = await this.engine.deprecateRoot(workId, root.id, base, replacement);
    this.retired.set({ id: root.id, name: root.name });
    this.catalogue.reload();
    if (replacement && before?.summary.id === root.id) await this.open(replacement);
    else if (before?.summary.id === root.id) this.show(saved);
  }

  /** Deletes a root. The version history keeps a copy; the open root, when it is this one, is let go. */
  async remove(root: RootSummary): Promise<void> {
    const workId = this.workId();
    if (!workId) throw new Error('No open work');
    const before = this.view();
    const base = before?.summary.id === root.id ? before.revision : root.revision;
    await this.engine.deleteRoot(workId, root.id, base);
    if (before?.summary.id === root.id) this.leave();
    this.catalogue.reload();
  }

  contextOf(id: string): RootContext {
    return this.known().get(id) ?? 'detected';
  }

  /** Says how a root goes to the editorial team in a chat turn. */
  async setContext(root: Pick<RootSummary, 'id' | 'revision'>, context: RootContext): Promise<boolean> {
    const workId = this.workId();
    if (!workId) return false;
    const before = this.view();
    const base = before?.summary.id === root.id ? before.revision : root.revision;
    try {
      const saved = await this.engine.setRootContext(workId, root.id, base, context);
      this.known.update((now) => new Map(now).set(root.id, saved.context));
      this.catalogue.reload();
      if (before?.summary.id === root.id) this.show(saved);
      return true;
    } catch {
      this.issue.set('save');
      return false;
    }
  }

  /**
   * Changes fields of a root from a view inside a text. When that root is the open one, what she wrote in it is saved first and
   * its page is read again, so that the two never write over each other.
   */
  async reviseFields(rootId: string, revision: string, fields: RootFieldEdit[]): Promise<boolean> {
    const workId = this.workId();
    if (!workId) return false;
    const open = this.view()?.summary.id === rootId;
    if (open && !(await this.flush())) return false;
    try {
      const saved = await this.engine.setRootFields(workId, rootId, open ? this.view()!.revision : revision, fields);
      this.updateCatalogue(saved.summary);
      if (open) this.show(saved);
      return true;
    } catch {
      this.issue.set('save');
      this.catalogue.reload();
      return false;
    }
  }

  /** Copies a file in beside the open root and returns its link, or says why it was not added. */
  private async copyIn(file: File): Promise<string | null> {
    const workId = this.workId();
    const view = this.view();
    if (!workId || !view) return null;
    try {
      return await this.engine.importMedia(workId, view.summary.id, file.name, await bytesOf(file));
    } catch (error) {
      this.mediaNotice.set((error instanceof EngineError && mediaRefusal(error.code)) || mediaCopy.media.failed);
      return null;
    }
  }

  /** The open root, once what she wrote is saved, when it is the one a change was begun on (or any, when none is named). */
  private async settledRoot(rootId?: string): Promise<RootView | null> {
    if (!this.view() || this.busy() || !(await this.flush())) return null;
    const view = this.view();
    // The author may have gone to another root while a file was being copied in: the change is for the root it was begun on.
    return view && (rootId === undefined || view.summary.id === rootId) ? view : null;
  }

  /** The writes to the media of a root, one after another: each reads the revision the one before left, so none is refused as an outside edit. */
  private mediaWrites: Promise<unknown> = Promise.resolve();
  /** Waits for the media writes begun so far. */
  async mediaSettled(): Promise<void> {
    await this.mediaWrites;
  }

  /** How many media writes are waiting or running: the gallery moves nothing by its places while one is, since its places are about to change. */
  readonly mediaPending = signal(0);

  /**
   * Changes the open root's picture, cover or gallery, over the text the author sees (what she wrote is saved first). The writes run in
   * turn, and the change is for the root it was begun on: if another root is open by the time it runs or answers, it is dropped.
   * `copied` says a file was already copied in beside the root, which the notice then says stays there.
   */
  editMedia(edit: RootMediaEdit, rootId?: string, copied = false): Promise<boolean> {
    const target = rootId ?? this.view()?.summary.id;
    this.mediaPending.update((count) => count + 1);
    const run = this.mediaWrites.then(() => this.writeMedia(edit, target, copied)).finally(() => this.mediaPending.update((count) => count - 1));
    this.mediaWrites = run.catch(() => false);
    return run;
  }

  private async writeMedia(edit: RootMediaEdit, rootId: string | undefined, copied: boolean): Promise<boolean> {
    const workId = this.workId();
    const view = workId ? await this.settledRoot(rootId) : null;
    if (!workId || !view) {
      // Never silent while the root is the one that is open: a file that was copied in stays in the folder, and she is told so.
      if (rootId === undefined || this.view()?.summary.id === rootId) this.mediaNotice.set(copied ? es.rootMedia.failedAfterCopy : es.rootMedia.busy);
      return false;
    }
    try {
      const saved = await this.engine.editRootMedia(workId, view.summary.id, view.revision, edit);
      this.updateCatalogue(saved.summary);
      return this.showMedia(view.summary.id, saved);
    } catch (error) {
      return this.refuseMedia(view.summary.id, error, copied);
    }
  }

  /** A late answer never puts a root's view over the one that is open now. */
  private showMedia(rootId: string, saved: RootView): boolean {
    if (this.view()?.summary.id !== rootId) return false;
    this.view.set(saved);
    this.mediaNotice.set(null);
    return true;
  }

  private refuseMedia(rootId: string, error: unknown, copied: boolean): false {
    if (this.view()?.summary.id !== rootId) return false;
    const conflict = error instanceof EngineError && error.code === 'externalEditConflict';
    this.mediaNotice.set(conflict ? es.rootMedia.conflict : copied ? es.rootMedia.failedAfterCopy : es.rootMedia.failed);
    return false;
  }

  /** Takes a file the author dropped or chose as the root's picture (`picture`) or cover (`cover`). */
  async takeImage(file: File, as: 'picture' | 'cover'): Promise<void> {
    // A name Vivarium does not know goes to the engine, which says why (HEIC, a format it does not show); a sound or a film is not a picture.
    const kind = kindOfName(file.name);
    if (kind !== null && kind !== 'image') {
      this.mediaNotice.set(es.rootMedia.onlyImages);
      return;
    }
    const rootId = this.view()?.summary.id;
    const link = await this.copyIn(file);
    if (link) await this.editMedia(as === 'picture' ? { kind: 'setPicture', file: link } : { kind: 'setCover', file: link }, rootId, true);
  }

  /** Adds each file the author dropped or chose to the end of the gallery, in the order they came. */
  async addToGallery(files: readonly File[]): Promise<void> {
    const rootId = this.view()?.summary.id;
    for (const [index, file] of files.entries()) {
      const link = await this.copyIn(file);
      if (!link) return;
      if (!(await this.editMedia({ kind: 'addMedia', file: link, caption: '' }, rootId, true))) {
        if (index < files.length - 1) this.mediaNotice.update((line) => `${line ?? ''} ${es.rootMedia.restSkipped}`.trim());
        return;
      }
    }
  }

  /** Brings an obsolete root back, from its card or from the notice that offers to take it back. */
  async reactivate(root: Pick<RootSummary, 'id' | 'revision'>): Promise<void> {
    const workId = this.workId();
    if (!workId) throw new Error('No open work');
    const before = this.view();
    const base = before?.summary.id === root.id ? before.revision : root.revision;
    const current = base === root.revision ? base : base;
    const saved = await this.engine.reactivateRoot(workId, root.id, current);
    this.retired.set(null);
    this.catalogue.reload();
    if (before?.summary.id === root.id) this.show(saved);
  }

  /** Gives the open root, which names no type, the one the author chose. */
  async setType(typeId: string): Promise<boolean> {
    const workId = this.workId();
    const view = this.view();
    if (!workId || !view) return false;
    try {
      const saved = await this.engine.setRootType(workId, view.summary.id, view.revision, typeId);
      this.catalogue.reload();
      this.show(saved);
      this.issue.set(null);
      return true;
    } catch {
      this.issue.set('save');
      return false;
    }
  }

  /** Asks the AI what to write in the root being created. It only proposes. */
  async askFill(): Promise<void> {
    const workId = this.workId();
    const kind = this.draft();
    const name = this.name().trim();
    if (!workId || !kind || !name || this.fillState().step === 'running') return;
    const run = ++this.fillRun;
    this.fillState.set({ step: 'running' });
    try {
      const fill = await this.engine.fillRoot(workId, kind.id, name);
      if (run !== this.fillRun) return;
      this.showFill(fill);
    } catch {
      if (run === this.fillRun) this.fillState.set({ step: 'failed' });
    }
  }

  private showFill(fill: RootFill): void {
    const step = fill.fields.length || fill.prose ? 'proposal' : 'failed';
    if (step === 'proposal') this.newRoot.set({ ...this.newRoot(), fill, values: Object.fromEntries(fill.fields.map((field) => [field.key, field.value])), prose: fill.prose });
    this.fillState.set({ step, fill });
  }

  /** Stops the AI, and ignores a reply that was already on its way. */
  stopFill(): void {
    void this.engine.stopFill().catch(() => undefined);
    this.fillRun += 1;
    this.fillState.set({ step: 'idle' });
  }

  async createGroup(type: string, name: string): Promise<void> {
    const workId = this.workId();
    if (!workId) throw new Error('No open work');
    await this.engine.createRootGroup(workId, type, name);
    this.catalogue.reload();
  }

  async reorder(id: string, target: string, before: boolean): Promise<void> {
    const workId = this.workId();
    if (!workId || !this.catalogue.hasValue()) return;
    const order = reorderSiblings(this.catalogue.value().roots, id, target, before);
    if (!order.length) return;
    try {
      const changed = await this.engine.reorderRoots(workId, order.map((root) => [root.id, root.revision]));
      changed.forEach((root) => this.updateCatalogue(root));
      const view = this.view();
      const summary = changed.find((root) => root.id === view?.summary.id);
      if (view && summary) this.view.set({ ...view, summary, revision: summary.revision });
      this.issue.set(null);
    } catch {
      this.issue.set('move');
      this.catalogue.reload();
    }
  }

  async moveToGroup(root: RootSummary, groupId: string): Promise<boolean> {
    const workId = this.workId();
    if (!workId || root.groupId === groupId) return false;
    const before = this.view();
    const base = before?.summary.id === root.id ? before.revision : root.revision;
    try {
      const saved = await this.engine.moveRootToGroup(workId, root, groupId, base);
      this.updateCatalogue(saved.summary, root.id);
      if (before?.summary.id === root.id) this.show(saved);
      else this.issue.set(null);
      return true;
    } catch {
      this.issue.set('move');
      this.catalogue.reload();
      return false;
    }
  }

  private show(view: RootView): void {
    // The same root read again keeps the changes that still wait, to be written over what it says now.
    const waiting = this.view()?.summary.id === view.summary.id ? this.properties.take() : null;
    this.leave();
    this.known.update((now) => new Map(now).set(view.summary.id, view.context));
    this.view.set(view);
    this.loaded.set(view.unreadable === null ? view.blocks : null);
    if (!waiting?.writes.length) return;
    this.properties.restore(waiting);
    this.edited();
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

  /** The open root's file has another revision after a change made beside its text: the page stays as it is. */
  revise(rootId: string, revision: string): void {
    const view = this.view();
    if (view?.summary.id !== rootId || view.revision === revision) return;
    this.view.set({ ...view, revision, summary: { ...view.summary, revision } });
    this.catalogue.reload();
  }

  async flush(): Promise<boolean> {
    await this.scheduler.flush();
    return !this.scheduler.unsaved;
  }

  private edited(): void {
    this.unsaved.set(true);
    this.scheduler.edited();
  }

  private async save(): Promise<SaveResult> {
    const workId = this.workId();
    const view = this.view();
    if (!workId || !view) return 'failed';
    const own = this.ownPending();
    if (!own && !this.properties.pending) {
      this.unsaved.set(false);
      return 'saved';
    }
    this.saving.set(true);
    try {
      if (own && !(await this.writeText(workId, view))) return 'failed';
      await this.writeProperties(workId, view.summary.id);
      return 'saved';
    } catch (error) {
      return this.refused(error);
    } finally {
      this.saving.set(false);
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
      blocks, fields: [...fields].map(([key, value]) => ({ key, value })), aliases, records: [],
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

  /**
   * The file had changed under the page: the page takes it as it is now. With words of hers still unsaved it keeps its own, and
   * saving them says so.
   */
  async takeFile(workId: string, rootId: string): Promise<void> {
    if (this.ownPending()) return;
    const view = await this.engine.openRoot(workId, rootId);
    if (this.view()?.summary.id !== rootId || this.ownPending()) return;
    this.view.set(view);
    this.loaded.set(view.unreadable === null ? view.blocks : null);
    this.catalogue.reload();
  }

  /** Whether her text, the kit's fields or the other names wait to be saved. */
  private ownPending(): boolean {
    return this.proseSerial !== this.savedProse || this.fields().size > 0 || this.aliases().length > 0 || this.dropped().length > 0;
  }

  private refused(error: unknown): SaveResult {
    const conflict = error instanceof EngineError && error.code === 'externalEditConflict';
    this.issue.set(conflict ? 'conflict' : 'save');
    if (conflict) this.properties.keepInSight();
    return conflict ? 'conflict' : 'failed';
  }

  private accept(view: RootView, fields: ReadonlyMap<string, string>): void {
    this.view.set(view);
    this.fields.update((current) => new Map([...current].filter(([key, value]) => fields.get(key) !== value)));
    this.updateCatalogue(view.summary);
    this.issue.set(null);
    this.unsaved.set(this.ownPending());
  }

  private updateCatalogue(root: RootSummary, oldId = root.id): void {
    if (!this.catalogue.hasValue()) return;
    const catalogue = this.catalogue.value();
    const roots = catalogue.roots.map((old) => old.id === oldId ? root : old);
    if (!roots.includes(root)) roots.push(root);
    this.catalogue.set({ ...catalogue, roots });
  }
}
