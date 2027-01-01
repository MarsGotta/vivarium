import { Injectable, computed, inject, signal } from '@angular/core';
import { speak } from '../../copy/words';
import type { ArchivedBranch, BranchNode, BranchStatus, BranchView, SpeciesView, TreeEdit, WorkView } from '../../engine/bindings';
import { Engine } from '../../engine/engine.service';
import { chainOf } from '../../rules/tree/level-words';
import { SpaceStore } from '../library/space.store';

const isEmptyParagraph = (block: BranchView['blocks'][number]): boolean =>
  block.kind === 'paragraph' && block.runs.every((run) => !run.text.trim());

/**
 * The open work: what the engine says of it and of its species, and its turn to be opened and closed. Whoever changes it says
 * here what happened. It knows nothing of what stands in front of it: its text and its roots are put there by others.
 */
@Injectable({ providedIn: 'root' })
export class OpenWorkStore {
  private readonly engine = inject(Engine);
  private readonly space = inject(SpaceStore);
  private readonly view = signal<WorkView | null>(null);
  readonly work = this.view.asReadonly();
  private readonly speciesRead = signal<SpeciesView | null>(null);
  /** What the species of the open work decides. */
  readonly species = this.speciesRead.asReadonly();
  /** Point of view, protagonists and a question to answer are a narrative's. A work with no `species.md` reads as before. */
  readonly narrative = computed(() => this.species()?.narrative ?? true);
  /** Whether a text of the work has somebody who tells it: a story's and a short text's do, a poem has none to choose. */
  readonly told = computed(() => this.work()?.pointOfView !== false && (this.narrative() || this.species()?.shortTexts === true));
  /** Whether the work writes dialogue, a hyphen being its dash: what is said about dialogue shows only then. */
  readonly talks = computed(() => this.work()?.insert?.dash !== false);
  /** Whether the work's kit plans what is to come: otherwise there is no plan, no outline and nothing to prepare from one. */
  readonly plans = computed(() => this.work()?.types.some((kind) => kind.holdsPlan) ?? true);
  /** Whether the author space keeps versions: the panel's tab that lists them is shown then, and only then. */
  readonly keepsVersions = computed(() => this.work()?.keepsVersions === true);
  /** The branches the author archived, newest first: the «Archivadas» row at the foot of the tree lists them. */
  readonly archived = computed<readonly ArchivedBranch[]>(() => this.work()?.archived ?? []);
  private readonly onItsWay = signal<string | null>(null);
  /** The work on its way from the library. */
  readonly opening = this.onItsWay.asReadonly();
  private readonly refused = signal<string | null>(null);
  /** The work she asked for that did not open, for the library to say it. */
  readonly openFailed = this.refused.asReadonly();
  private readonly latest = signal<string | null>(null);
  /** The work the author opened last in this session: the library's tree in progress once she goes back. */
  readonly lastOpened = this.latest.asReadonly();
  private readonly served = signal<WorkView | null>(null);
  /** The work the agents can reach. */
  readonly servedWork = this.served.asReadonly();
  private readonly arrivals = signal(0);
  /** Counts each time a work goes on screen, the same one again included: what is only of one visit starts again. */
  readonly visits = this.arrivals.asReadonly();
  private readonly taken = signal(false);
  /** Whether an operation holds the work: what changes its text or its root on screen does it one at a time. */
  readonly held = this.taken.asReadonly();
  private asked = 0;
  private turn = Promise.resolve();

  /** An operation takes the work, having seen that none holds it, and runs what this returns once it ends. */
  hold(): () => void {
    this.taken.set(true);
    return () => this.taken.set(false);
  }

  /** Which work is open. Not a signal of its own: who follows it follows every change of the work. */
  id(): string | undefined {
    return this.work()?.id;
  }

  /**
   * Opens the latest work asked for, once the opening before it has ended: `put` reads it and puts it in front, unless it is no
   * longer `wanted`, and what then stands open is made available to agents.
   */
  async open(id: string, put: (wanted: () => boolean) => Promise<unknown>): Promise<void> {
    const request = ++this.asked;
    const wanted = (): boolean => request === this.asked;
    this.onItsWay.set(id);
    this.refused.set(null);
    const opening = this.turn.then(async () => {
      if (!wanted() || this.work()) return;
      await put(wanted);
      // Its tree may have been read again meanwhile: it is still the work that is served.
      if (this.id() === id) await this.serve(id);
    });
    this.turn = opening.catch(() => undefined);
    try {
      await opening;
    } finally {
      if (wanted()) {
        this.onItsWay.set(null);
        if (!this.work()) this.refused.set(id);
      }
    }
  }

  /** Resolves once no work is on its way. */
  opened(): Promise<void> {
    return this.turn;
  }

  /** The author does not want to wait for the work she asked for: the library again, and what arrives late is let go. */
  stopOpening(): void {
    this.asked += 1;
    this.onItsWay.set(null);
  }

  speciesOf(id: string): Promise<SpeciesView | null> {
    // A species that cannot be read leaves the work with the words it always had.
    return this.engine.species(id).catch(() => null);
  }

  /** The sentences of the app take the words of this work (P28). */
  hear(work: WorkView, species: SpeciesView | null): void {
    this.speciesRead.set(species);
    if (species?.own) speak(species, chainOf(species.levels, work.types));
    else speak(null, []);
  }

  /** The work goes on screen. */
  show(work: WorkView): void {
    if (this.id() !== work.id) this.arrivals.update((count) => count + 1);
    this.view.set(work);
    this.latest.set(work.id);
  }

  /** Reads the work again, as the engine opens it now. */
  async readAgain(id: string): Promise<WorkView> {
    const work = await this.engine.openWork(id);
    this.view.set(work);
    return work;
  }

  /** Makes the work available to agents. */
  async serve(id: string): Promise<void> {
    const work = this.work();
    await this.engine.serveWork(id);
    if (this.id() === id) this.served.set(work);
  }

  /** The engine is about to let go of the work: the agents cannot reach it until it is served again. */
  withdraw(): void {
    this.served.set(null);
  }

  /** Closes the work in the engine, and reads the library she goes back to. */
  async close(): Promise<void> {
    await this.engine.closeWork();
    this.withdraw();
    await this.space.load();
  }

  /** No work stays open. */
  forget(): void {
    this.withdraw();
    this.view.set(null);
    this.speciesRead.set(null);
    speak(null, []);
  }

  /** A change of the tree gave the work, as it `was` when the change was asked for, these rows. */
  treeChanged(was: WorkView, tree: Pick<TreeEdit, 'nodes'> & Partial<TreeEdit>): void {
    this.view.set({ ...was, nodes: tree.nodes, archived: tree.archived ?? was.archived });
  }

  /** Reads the tree again as its folder is now. `keep` sees the rows read and may say that the ones on screen stay. */
  async readTree(keep?: (nodes: readonly BranchNode[]) => Promise<boolean>): Promise<void> {
    const id = this.id();
    if (!id) return;
    const tree = await this.engine.treeOnDisk(id).catch(() => null);
    if (tree && !await keep?.(tree.nodes)) this.view.update((work) => (work?.id === id ? { ...work, nodes: tree.nodes, archived: tree.archived } : work));
  }

  /** The row of the tree says the state the part has now. */
  showStatus(view: BranchView, status: BranchStatus): void {
    // Outside a narrative, a draft with nothing written yet says nothing in the tree.
    const shown = status === 'draft' && !this.narrative() && view.blocks.every(isEmptyParagraph) ? null : status;
    this.view.update((work) => {
      if (!work || !work.nodes.some((node) => node.id === view.id && node.status !== shown)) return work;
      const firm = work.firmStatuses.includes(status);
      return { ...work, nodes: work.nodes.map((node) => node.id === view.id ? { ...node, status: shown, firm, movable: status !== 'published' } : node) };
    });
  }

  /** The author planned a part for a day, or for none. */
  datePlanned(branchId: string, planned: string | null): void {
    this.view.update((work) => work && { ...work, nodes: work.nodes.map((node) => node.id === branchId ? { ...node, planned } : node) });
  }

  /** A document of the work has a new name: every place that names it reads it from the work. */
  documentRenamed(workId: string, kind: string, name: string): void {
    this.view.update((work) =>
      work && work.id === workId
        ? { ...work, documents: work.documents.map((document) => (document.kind === kind ? { ...document, name } : document)) }
        : work,
    );
  }
}
