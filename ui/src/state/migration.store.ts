import { Injectable, computed, inject, signal } from '@angular/core';
import { es, fill } from '../copy/es';
import type {
  BibleKind, ConflictChoice, ConflictTexts, FileDecision, FolderOffer, GroupDecision, GroupKind, Migration, MigrationOffer, MigrationProblem, ReviewStage,
  SpacePlan,
} from '../engine/bindings';
import { Engine } from '../engine/engine.service';
import { ModelsStore } from './models.store';
import { SpaceStore } from './space.store';
import { WorkStore } from './work.store';

export type BringInScreen = 'choose' | 'space' | 'inventory' | 'plan' | 'proposal' | 'applying' | 'interrupted' | 'report';

/** Bringing in the author's existing folder: the offers in the library and the steps of the screen that does it. */
@Injectable({ providedIn: 'root' })
export class MigrationStore {
  private readonly engine = inject(Engine);
  private readonly space = inject(SpaceStore);
  private readonly work = inject(WorkStore);
  private readonly models = inject(ModelsStore);
  readonly offers = signal<MigrationOffer[]>([]);
  readonly open = signal(false);
  readonly folder = signal<string | null>(null);
  readonly view = signal<Migration | null>(null);
  private readonly step = signal<'inventory' | 'plan' | 'proposal'>('inventory');
  readonly selected = signal(0);
  readonly asking = signal(false);
  readonly notice = signal<string | null>(null);
  readonly problem = signal<MigrationProblem | null>(null);
  readonly busy = signal(false);
  /** The plan of the whole space, while the author is going through it. */
  readonly plan = signal<SpacePlan | null>(null);
  /** How many works of the space are not the folder in the author's own format. */
  readonly others = signal(0);

  constructor() {
    this.engine.onMigrationChanged((folder) => void this.changed(folder)).catch(() => undefined);
  }

  /** The folders that can be brought in. */
  readonly candidates = computed(() => this.offers().filter((offer) => offer.stage === 'ready' || offer.stage === 'proposal'));
  /** The conversions that were cut off. */
  readonly stopped = computed(() => this.offers().filter((offer) => offer.stage === 'interrupted'));

  /** Whether there is something to bring in: a folder in the author's own format, or other works of the space. */
  readonly available = computed(() => this.candidates().length > 0 || this.others() > 0);

  readonly screen = computed<BringInScreen>(() => {
    if (this.plan() !== null && this.view() === null) return 'space';
    const view = this.view();
    if (!view) return 'choose';
    if (view.stage === 'applying') return 'applying';
    if (view.stage === 'interrupted') return 'interrupted';
    if (view.stage === 'done') return 'report';
    return view.groups.length > 0 && this.step() === 'proposal' ? 'proposal' : this.step() === 'plan' ? 'plan' : 'inventory';
  });

  /** How many files wait for the author to say what happens to them: files that cannot be read and files in the way. */
  readonly undecided = computed(() => {
    const view = this.view();
    if (!view) return 0;
    return view.unreadable.filter((file) => file.decision === null).length + view.conflicts.filter((conflict) => conflict.choice === null).length;
  });

  readonly reviewed = computed(() => (this.view()?.groups ?? []).filter((group) => group.decision !== 'pending').length);

  async refresh(): Promise<void> {
    try {
      this.offers.set(await this.engine.migrationOffers());
    } catch {
      this.offers.set([]);
    }
    try {
      this.others.set((await this.engine.spacePlan()).works.filter((work) => work.how !== 'novel').length);
    } catch {
      this.others.set(0);
    }
  }

  /** Opens the screen: on the plan of the space when it holds more than the folder in the author's own format, on the only folder that can be brought in, or on the list of them. */
  async start(): Promise<void> {
    await this.refresh();
    this.open.set(true);
    if (this.others() > 0 && (await this.loadPlan())) {
      this.view.set(null);
      this.folder.set(null);
      return;
    }
    const candidates = this.candidates();
    if (candidates.length === 1 && candidates[0]) await this.show(candidates[0].folder);
    else this.view.set(null);
  }

  /** Goes on with one folder of the space: through its whole proposal, or through the plan of the space, which converts folders of texts. */
  async bring(offer: FolderOffer): Promise<void> {
    if (offer.whole) await this.show(offer.folder);
    else await this.start();
  }

  /** Reads the plan of the whole space, and shows it. */
  private async loadPlan(): Promise<boolean> {
    try {
      this.plan.set(await this.engine.spacePlan());
      return true;
    } catch {
      this.plan.set(null);
      this.notice.set(es.bringIn.failed);
      return false;
    }
  }

  private async decideInPlan(decide: () => Promise<void>): Promise<boolean> {
    this.notice.set(null);
    try {
      await decide();
      this.plan.set(await this.engine.spacePlan());
      return true;
    } catch {
      this.notice.set(es.bringIn.failed);
      return false;
    }
  }

  setSpaceName(name: string): Promise<boolean> {
    return this.decideInPlan(() => this.engine.setSpaceName(name));
  }

  setWorkTitle(source: string, title: string): Promise<boolean> {
    return this.decideInPlan(() => this.engine.setWorkTitle(source, title));
  }

  setWorkKit(source: string, kit: string | null): Promise<boolean> {
    return this.decideInPlan(() => this.engine.setWorkKit(source, kit));
  }

  setWorkIncluded(source: string, included: boolean): Promise<boolean> {
    return this.decideInPlan(() => this.engine.setWorkIncluded(source, included));
  }

  decideDuplicate(first: string, second: string, decision: string | null): Promise<boolean> {
    return this.decideInPlan(() => this.engine.decideDuplicate(first, second, decision));
  }

  /** The author confirmed the plan: the space is named, the works made of texts are converted, and the folder in her own format goes on. */
  async confirmPlan(): Promise<void> {
    if (this.busy() || !this.plan()?.ready) return;
    this.busy.set(true);
    this.notice.set(null);
    this.problem.set(null);
    try {
      const problem = await this.engine.bringInSpace();
      if (problem) {
        this.problem.set(problem);
        return;
      }
      this.plan.set(null);
      await this.space.load();
      await this.refresh();
      const candidates = this.candidates().filter((offer) => offer.stage === 'ready' || offer.stage === 'proposal');
      if (candidates.length === 1 && candidates[0]) await this.show(candidates[0].folder);
      else if (candidates.length === 0) await this.close();
    } catch {
      this.notice.set(es.bringIn.failed);
    } finally {
      this.busy.set(false);
    }
  }

  async show(folder: string): Promise<void> {
    this.folder.set(folder);
    this.notice.set(null);
    this.problem.set(null);
    this.selected.set(0);
    await this.load(folder);
    this.open.set(true);
    this.step.set(this.view()?.stage === 'proposal' ? 'proposal' : 'inventory');
  }

  private async load(folder: string): Promise<void> {
    try {
      this.view.set(await this.engine.migration(folder));
    } catch {
      this.notice.set(es.bringIn.failed);
    }
  }

  go(step: 'inventory' | 'plan' | 'proposal'): void {
    this.step.set(step);
  }

  async close(): Promise<void> {
    this.open.set(false);
    this.plan.set(null);
    this.folder.set(null);
    this.view.set(null);
    await this.refresh();
  }

  /** Asks the AI for the proposal. Nothing of the author's is written. */
  async ask(): Promise<void> {
    const folder = this.folder();
    if (!folder || this.asking()) return;
    this.asking.set(true);
    this.notice.set(null);
    try {
      const stage = await this.engine.runMigrationProposal(folder);
      await this.load(folder);
      if (stage === 'done') {
        this.selected.set(0);
        this.step.set('proposal');
      } else {
        this.notice.set(this.failure(stage));
      }
    } catch {
      this.notice.set(es.bringIn.askFailed.other);
    } finally {
      this.asking.set(false);
    }
  }

  private failure(stage: ReviewStage): string {
    const copy = es.bringIn.askFailed;
    return stage === 'missing' || stage === 'outdated' || stage === 'signedOut' ? fill(copy[stage], this.models.namesFor('migration')) : copy.other;
  }

  async decide(kind: GroupKind, decision: GroupDecision): Promise<void> {
    const folder = this.folder();
    if (!folder) return;
    try {
      await this.engine.decideMigrationGroup(folder, kind, decision);
      await this.load(folder);
    } catch {
      this.notice.set(es.bringIn.failed);
    }
  }

  /** What happens to a file that cannot be read; `null` takes the decision back. */
  async decideFile(path: string, decision: FileDecision | null): Promise<void> {
    const folder = this.folder();
    if (!folder) return;
    try {
      await this.engine.decideMigrationFile(folder, path, decision);
      await this.load(folder);
    } catch {
      this.notice.set(es.bringIn.failed);
    }
  }

  /** What happens to a file that is already in the tree; `null` takes the decision back. */
  async decideConflict(path: string, choice: ConflictChoice | null): Promise<void> {
    const folder = this.folder();
    if (!folder) return;
    try {
      await this.engine.decideMigrationConflict(folder, path, choice);
      await this.load(folder);
    } catch {
      this.notice.set(es.bringIn.failed);
    }
  }

  /** The file that is in the way and what the conversion would make in its place. */
  async conflictTexts(path: string): Promise<ConflictTexts | null> {
    const folder = this.folder();
    if (!folder) return null;
    try {
      return await this.engine.migrationConflictTexts(folder, path);
    } catch {
      this.notice.set(es.bringIn.failed);
      return null;
    }
  }

  /** What a file of the bible, a section of a cast or a type of graph notes becomes. */
  async setKind(id: string, kind: BibleKind): Promise<void> {
    const folder = this.folder();
    if (!folder) return;
    try {
      await this.engine.setMigrationKind(folder, id, kind);
      await this.load(folder);
    } catch {
      this.notice.set(es.bringIn.failed);
    }
  }

  /** The day a branch was published; empty says it is a draft. */
  async setPublished(id: string, day: string): Promise<boolean> {
    const folder = this.folder();
    if (!folder) return false;
    try {
      await this.engine.setMigrationPublished(folder, id, day);
      await this.load(folder);
      return true;
    } catch {
      this.notice.set(es.bringIn.badDay);
      return false;
    }
  }

  /** The name of the work, as the author wants it. */
  async setTitle(title: string): Promise<boolean> {
    const folder = this.folder();
    if (!folder) return false;
    try {
      await this.engine.setMigrationTitle(folder, title);
      await this.load(folder);
      return true;
    } catch {
      this.notice.set(es.bringIn.failed);
      return false;
    }
  }

  async correct(id: string, name: string, label: string | null): Promise<boolean> {
    const folder = this.folder();
    if (!folder) return false;
    try {
      await this.engine.correctMigrationItem(folder, id, name, label);
      await this.load(folder);
      return true;
    } catch {
      this.notice.set(es.bringIn.failed);
      return false;
    }
  }

  async apply(): Promise<void> {
    const folder = this.folder();
    if (!folder || this.busy()) return;
    this.busy.set(true);
    this.notice.set(null);
    try {
      this.problem.set(await this.engine.applyMigration(folder));
    } catch {
      this.notice.set(es.bringIn.failed);
    } finally {
      this.busy.set(false);
      await this.load(folder);
    }
  }

  /** Takes up a conversion that was cut off, from the library or from its own screen. */
  async resume(folder: string): Promise<void> {
    if (this.folder() !== folder) await this.show(folder);
    await this.apply();
  }

  async undo(folder: string): Promise<void> {
    if (this.busy()) return;
    this.busy.set(true);
    try {
      const kept = await this.engine.undoMigration(folder);
      await this.space.load();
      if (kept.length === 0) {
        await this.close();
      } else {
        await this.show(folder);
        this.notice.set(fill(es.bringIn.undoKept, { files: kept.join(', ') }));
      }
    } catch {
      this.notice.set(es.bringIn.failed);
    } finally {
      this.busy.set(false);
    }
  }

  /** Opens the work the conversion made. */
  async openTree(): Promise<void> {
    const view = this.view();
    if (!view) return;
    await this.space.load();
    const status = this.space.status();
    const works = status?.kind === 'space' ? status.works : [];
    const made = works.find((work) => work.id === view.folder) ?? works.find((work) => work.title === view.title);
    await this.close();
    if (made) await this.work.openWork(made.id);
  }

  private async changed(folder: string): Promise<void> {
    await this.refresh();
    if (this.folder() === folder && this.open()) await this.load(folder);
    if (this.view()?.stage === 'done') await this.space.load();
  }
}
