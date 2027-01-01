import { ChangeDetectionStrategy, Component, ElementRef, afterNextRender, computed, inject, input, output, signal, viewChild } from '@angular/core';
import { KiButton } from '@kimen/angular';
import { agree, es, fill } from '../../../copy/es';
import type { BranchView, CloseDecision, CloseProposal, CycleClose, ReviewStage } from '../../../engine/bindings';
import { EngineError } from '../../../engine/error';
import { Engine } from '../../../engine/engine.service';
import { dayWords } from '../../../rules/phrases';
import { ModelsStore } from '../../../state/team/models.store';
import { CloseStore } from '../../../state/review/close.store';
import { StoryChecksStore } from '../../../state/review/story-checks.store';
import { WorkStore } from '../../../state/writing/work.store';
import { OpenWorkStore } from '../../../state/tree/open-work.store';
import { CloseProposalCard } from './close-proposal';
import { CloseSide } from './close-side';
import { Waits } from '../../../shared/waits';
import { Thinking } from '../../../shared/thinking';

@Component({
  selector: 'vv-cycle-close',
  imports: [KiButton, CloseProposalCard, CloseSide, Thinking, Waits],
  changeDetection: ChangeDetectionStrategy.OnPush,
  templateUrl: './cycle-close.html',
  styleUrl: './cycle-close.css',
  host: { class: 'vv-window', '(keydown.escape)': 'leave()' },
})
export class CycleCloseScreen {
  private readonly engine = inject(Engine);
  private readonly runs = inject(CloseStore);
  private readonly workStore = inject(WorkStore);
  private readonly openWork = inject(OpenWorkStore);
  private readonly story = inject(StoryChecksStore);
  private readonly models = inject(ModelsStore);
  protected readonly reader = computed(() => this.models.namesFor('close').model);
  private readonly heading = viewChild.required<ElementRef<HTMLElement>>('heading');

  readonly workId = input.required<string>();
  readonly branch = input.required<BranchView>();
  readonly justPublished = input(false);
  readonly run = input.required<(workId: string, branchId: string, prepared: boolean) => Promise<ReviewStage>>();
  readonly closed = output<void>();
  /** Whether the close was prepared, for the status bar to say so. */
  readonly ready = output<boolean>();

  protected readonly copy = es.cycleClose;
  protected readonly view = signal<CycleClose | null>(null);
  protected readonly stage = signal<ReviewStage | null>(null);
  protected readonly loading = signal(true);
  protected readonly saving = signal(false);
  /** She pressed «Ahora no», or finished: the close goes as soon as nothing is on its way to be saved, unless something fails. */
  protected readonly leaving = signal(false);
  /** She pressed «Parar»: nothing more of the run is waited for, nor started. */
  private stopped = false;
  /** The proposals accepted since this screen opened: the ones whose acceptance can be taken back. */
  protected readonly accepted = signal<ReadonlySet<string>>(new Set());
  /** What the close itself has to say, beside «Terminar». */
  protected readonly notice = signal<string | null>(null);
  /** Why the last decision on a proposal could not be done, by its id: it is said on its card, where she is looking. */
  protected readonly issues = signal<ReadonlyMap<string, string>>(new Map());
  protected readonly now = signal(Math.floor(Date.now() / 1000));
  protected readonly groups = computed(() => {
    const proposals = this.view()?.proposals ?? [];
    const roots = proposals.filter((proposal) => proposal.title !== null && proposal.kind === 'root');
    return [
      { title: es.roots.tab, counted: true, items: roots, acceptable: this.pending(roots) },
      { title: es.resume.heading, counted: false, acceptable: false, items: proposals.filter((proposal) => proposal.title === null && proposal.voice === null && proposal.kind === 'root') },
    ];
  });
  protected readonly canFinish = computed(() => {
    const close = this.view();
    return !this.loading() && !!close?.prepared && !!close.keepsVersions && this.stage() !== 'integrityError';
  });
  /** The right column: the plan, the voice and the practice log. */
  protected readonly sideProposals = computed(() => (this.view()?.proposals ?? []).filter((proposal) => proposal.voice !== null || proposal.kind !== 'root'));
  protected readonly publication = computed(() => {
    const branch = this.branch();
    if (branch.status !== 'published' && !this.justPublished()) return this.unpublished(branch);
    const date = this.view()?.published;
    const when = date ? dayWords(new Date(`${date}T12:00:00`).getTime() / 1000, this.now())
      : this.justPublished() ? es.when.today : null;
    return fill(when ? this.copy.dated : this.copy.published, {
      label: branch.label, published: agree(this.copy.gender, branch.level.gender), when: when ?? '',
    });
  });
  /** A part not out yet can be closed too: its line says how it is now, where a published one says when. */
  private unpublished({ id, label, level, status }: BranchView): string {
    const now = this.openWork.work()?.nodes.find((one) => one.id === id)?.status ?? status;
    if (now !== 'approved') return fill(es.cycle.closeDraft, { label });
    return fill(es.cycle.closeApproved, { label, approved: agree(es.state.approved, level.gender) });
  }

  protected readonly unavailable = computed(() => {
    const { level, reference, status } = this.branch();
    const { agent } = this.models.namesFor('close');
    if (status !== 'published' && !this.justPublished()) return fill(es.cycle.closeDraftUnavailable, { agent });
    const article = agree(es.resume.article, level.gender);
    return fill(this.copy.unavailable, {
      agent,
      article: article.charAt(0).toUpperCase() + article.slice(1),
      label: reference, published: agree(this.copy.gender, level.gender),
    });
  });
  protected readonly count = computed(() => {
    const proposals = this.view()?.proposals ?? [];
    return fill(this.copy.count, {
      accepted: String(proposals.filter((item) => item.status === 'accepted').length),
      total: String(proposals.length),
    });
  });

  constructor() {
    afterNextRender(() => {
      this.heading().nativeElement.focus();
      void this.load();
    });
  }

  protected finishText(version: string): string {
    return fill(this.copy.finish, { version });
  }

  protected async load(): Promise<void> {
    try {
      const [view, now] = await Promise.all([this.reload(), this.engine.clockNow()]);
      this.now.set(now);
      if (this.stopped) return;
      const result = await this.run()(this.workId(), this.branch().id, view.prepared);
      if (this.stopped) return;
      await this.reload();
      this.stage.set(result);
      this.ready.emit(result === 'done');
    } catch {
      this.stage.set('error');
    } finally {
      if (!this.stopped) this.loading.set(false);
    }
  }

  /** «Parar»: the run ends, and the close is left as «Ahora no» leaves it. */
  protected async stop(): Promise<void> {
    this.stopped = true;
    try {
      await this.runs.stop();
    } finally {
      this.closed.emit();
    }
  }

  protected async choose(id: string, choice: CloseDecision): Promise<void> {
    if (this.saving()) return;
    this.notice.set(null);
    this.saving.set(true);
    try {
      if (!await this.decide(id, choice)) return;
      await this.reload();
      await this.functionsChanged(id);
    } catch {
      this.say(id, this.copy.decisionFailed);
    } finally {
      this.settled();
    }
  }

  /** Carries out one decision, or says on its card why it could not be done. */
  private async decide(id: string, choice: CloseDecision): Promise<boolean> {
    this.say(id, null);
    try {
      await this.runs.decide(this.workId(), this.branch().id, id, choice);
    } catch (error) {
      this.say(id, error instanceof EngineError && error.code === 'externalEditConflict' ? this.copy.stale : this.copy.decisionFailed);
      return false;
    }
    if (choice.kind === 'accept') this.accepted.update((ids) => new Set(ids).add(id));
    return true;
  }

  private say(id: string, issue: string | null): void {
    // A refusal is read before she goes.
    if (issue !== null) this.leaving.set(false);
    this.issues.update((all) => {
      const next = new Map(all);
      if (issue === null) next.delete(id);
      else next.set(id, issue);
      return next;
    });
  }

  /** «Deshacer»: the file goes back as it was, if it still holds what the acceptance wrote. */
  protected async undo(id: string): Promise<void> {
    if (this.saving()) return;
    this.notice.set(null);
    this.say(id, null);
    this.saving.set(true);
    try {
      await this.runs.undo(this.workId(), this.branch().id, id);
      this.accepted.update((ids) => new Set([...ids].filter((item) => item !== id)));
      await this.reload();
      await this.story.refresh();
      await this.workStore.openBranch(this.branch().id);
    } catch {
      this.say(id, this.copy.undoChanged);
    } finally {
      this.settled();
    }
  }

  /** "Aceptar el grupo": accepts, one by one and as proposed, every proposal of the group still pending. One that cannot be accepted says so and holds back no other. */
  protected async acceptGroup(items: readonly CloseProposal[]): Promise<void> {
    if (this.saving()) return;
    this.notice.set(null);
    this.saving.set(true);
    try {
      for (const { id, status } of items) {
        if (status === 'pending') await this.decide(id, { kind: 'accept', edited: null });
      }
    } finally {
      await this.reload().catch(() => undefined);
      this.settled();
    }
  }

  protected pending(items: readonly CloseProposal[]): boolean {
    return items.some((proposal) => proposal.status === 'pending');
  }

  /** «Ahora no» and Escape. A press that finds a decision on its way is not lost: it is done once that is saved. */
  protected leave(): void {
    if (this.saving()) this.leaving.set(true);
    else this.closed.emit();
  }

  private settled(): void {
    this.saving.set(false);
    if (this.leaving()) this.closed.emit();
  }

  protected async finish(): Promise<void> {
    if (this.saving()) return;
    if (this.view()?.proposals.some((proposal) => proposal.status === 'pending')) {
      this.notice.set(this.copy.pendingBeforeFinish);
      return;
    }
    this.notice.set(null);
    this.saving.set(true);
    try {
      await this.runs.finish(this.workId(), this.branch().id);
      this.leaving.set(true);
    } catch {
      this.leaving.set(false);
      this.notice.set(this.copy.versionFailed);
    } finally {
      this.settled();
    }
  }

  /** What a character moves is written in the part's own front matter: the editor takes the part in again. */
  private async functionsChanged(id: string): Promise<void> {
    const kind = this.view()?.proposals.find((proposal) => proposal.id === id)?.kind;
    if (kind !== 'function') return;
    await this.story.refresh();
    await this.workStore.openBranch(this.branch().id);
  }

  private async reload(): Promise<CycleClose> {
    const view = await this.engine.cycleClose(this.workId(), this.branch().id);
    this.view.set(view);
    return view;
  }
}
