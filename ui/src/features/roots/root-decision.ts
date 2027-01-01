import { ChangeDetectionStrategy, Component, computed, inject, input, output, resource, signal } from '@angular/core';
import { KiButton } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { CloseDecision, ReviewStage, RetiredPlace } from '../../engine/bindings';
import { EngineError } from '../../engine/error';
import { Engine } from '../../engine/engine.service';
import { opensInWindow } from '../../rules/notebook/notebook';
import { DecisionChanges } from './decision-changes';
import { DecisionPlaces } from './decision-places';
import { ConnectionsStore } from '../../state/team/connections.store';
import { ModelsStore } from '../../state/team/models.store';
import { CloseStore } from '../../state/review/close.store';
import { RootStore } from '../../state/roots/root.store';
import { type PlaceRequest, WorkStore } from '../../state/writing/work.store';
import { OpenWorkStore } from '../../state/tree/open-work.store';
import { Thinking } from '../../shared/thinking';

/**
 * A decision's own page: every place of the work that still tells what it replaced, with its quote, and the
 * changes the AI proposes for them, one for each place, which the author accepts or rejects one by one.
 * A root that is not a decision shows nothing.
 */
@Component({
  selector: 'vv-root-decision',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, DecisionChanges, DecisionPlaces, Thinking],
  templateUrl: './root-decision.html',
  styleUrl: './root-decision.css',
})
export class RootDecision {
  readonly rootId = input.required<string>();
  /** The revision of the entry shown, when it is not a root's card: the Cuaderno asks for it. */
  readonly revision = input<string | null>(null);
  /** The places the Cuaderno's own search found, with the names it gives them; the section lists these when it is given them. */
  readonly found = input<readonly RetiredPlace[] | null>(null);
  /** Something was proposed or decided: a page with a search of its own has to ask again. */
  readonly changed = output<void>();
  readonly named = input<((place: RetiredPlace) => string) | null>(null);
  private readonly engine = inject(Engine);
  private readonly work = inject(WorkStore);
  private readonly openWork = inject(OpenWorkStore);
  private readonly roots = inject(RootStore);
  private readonly runs = inject(CloseStore);
  protected readonly copy = es.decisions.view;
  protected readonly connected = inject(ConnectionsStore).anyConnected;
  protected readonly models = inject(ModelsStore);
  /** Proposing the changes asks Claude or Codex: with none connected the button is off and says so. */
  protected readonly aiTag = es.branchMenu.noAi;
  protected readonly needsAi = es.roots.fill.needsAi;
  private readonly tick = signal(0);
  protected readonly running = signal(false);
  protected readonly stage = signal<ReviewStage | null>(null);
  protected readonly notice = signal<string | null>(null);
  protected readonly saving = signal(false);

  private readonly params = computed(() => {
    const work = this.openWork.id();
    const view = this.roots.view();
    const revision = this.revision() ?? (view && !view.summary.malformed ? view.revision : null);
    return work && revision ? { work, root: this.rootId(), revision, tick: this.tick() } : undefined;
  });
  protected readonly report = resource({
    params: () => this.params(),
    // Most roots are not decisions: the engine says so, and the page shows nothing.
    loader: async ({ params }) => {
      try {
        return await this.engine.decisionReport(params.work, params.root);
      } catch (error) {
        if (error instanceof EngineError && error.code === 'notFound') return null;
        throw error;
      }
    },
  });
  protected readonly proposals = resource({
    params: () => (this.report.hasValue() && this.report.value() ? this.params() : undefined),
    loader: ({ params }) => this.engine.propagation(params.work, params.root),
  });

  protected readonly page = computed<PlaceRequest>(() => (this.revision() === null ? { rootId: this.rootId() } : { place: { kind: 'entry', id: this.rootId() } }));
  protected readonly decision = computed(() => (this.report.hasValue() ? this.report.value()?.decision ?? null : null));
  protected readonly places = computed(() => this.found() ?? (this.report.hasValue() ? this.report.value()?.places ?? [] : []));
  protected readonly listed = computed(() => (this.proposals.hasValue() ? this.proposals.value() : []));
  protected readonly summary = computed(() => {
    const decision = this.decision();
    const count = this.places().length;
    if (!decision) return '';
    if (decision.retired) return this.copy.retired;
    if (!decision.retiredPhrases.length) return this.copy.noPhrases;
    if (count === 0) return this.copy.clear;
    return count === 1 ? this.copy.one : fill(this.copy.many, { count: String(count) });
  });
  protected readonly canPropose = computed(() => this.places().length > 0 && !this.running()
    && !this.listed().some((item) => item.status === 'pending'));
  protected readonly decided = computed(() => fill(this.copy.decided, {
    accepted: String(this.listed().filter((item) => item.status === 'accepted').length),
    total: String(this.listed().length),
  }));
  /** The one thing the page says about the last run or decision, when it says something. */
  protected readonly status = computed(() => {
    if (this.running()) return fill(this.copy.running, this.models.namesFor('close'));
    const notice = this.notice();
    if (notice) return notice;
    switch (this.stage()) {
      case 'signedOut': case 'missing': case 'outdated': return fill(this.copy.unavailable, this.models.namesFor('close'));
      case 'integrityError': return this.copy.integrity;
      case 'done': return this.listed().length ? null : this.copy.nothing;
      case null: return null;
      default: return this.copy.failed;
    }
  });

  /**
   * A place opens as what it is: a root on its page, a notebook entry in the notebook, a part at the paragraph that tells the retired
   * phrase, a file the window cannot show in the Finder. A refusal is said, never swallowed.
   */
  protected open({ place, block }: { place: RetiredPlace; block: number | null }): void {
    this.notice.set(null);
    this.opening(place, block).catch(() => this.notice.set(this.copy.openFailed));
  }

  private opening(place: RetiredPlace, block: number | null): Promise<unknown> {
    if (place.kind === 'root') return this.work.openMentionRoot(place.id);
    if (place.kind === 'entry') return this.work.openNotebook(place.id);
    const work = this.openWork.work();
    if (work && !opensInWindow(place, { nodes: work.nodes, documents: work.documents })) return this.engine.revealInFinder({ kind: 'work', workId: work.id });
    return this.openPart(place, block);
  }

  /** A part opens at the paragraph that tells the retired phrase: the one chosen, or the first. */
  private openPart(place: RetiredPlace, block: number | null): Promise<void> {
    const hit = place.hits.find((found) => block === null || found.block === block) ?? place.hits[0];
    const at = block ?? hit?.block;
    return at === undefined ? this.work.openBranch(place.id) : this.work.openBranchAt(place.id, at, hit?.quote ?? '');
  }

  protected async propose(): Promise<void> {
    const work = this.openWork.id();
    if (!work || this.running()) return;
    this.notice.set(null);
    this.stage.set(null);
    this.running.set(true);
    try {
      const ended = await this.runs.propagate(work, this.rootId());
      // One she stopped has nothing to say: the page is at rest.
      this.stage.set(ended === 'cancelled' ? null : ended);
    } catch {
      this.stage.set('error');
    } finally {
      this.running.set(false);
      this.tick.update((value) => value + 1);
      this.changed.emit();
    }
  }

  /** «Parar»: the run ends and the decision is at rest again. */
  protected stop(): void {
    void this.runs.stop();
  }

  protected async choose(id: string, choice: CloseDecision): Promise<void> {
    const work = this.openWork.id();
    if (!work || this.saving()) return;
    this.notice.set(null);
    this.saving.set(true);
    try {
      await this.runs.decidePropagation(work, this.rootId(), id, choice);
    } catch (error) {
      this.notice.set(error instanceof EngineError && error.code === 'externalEditConflict' ? this.copy.stale : this.copy.decisionFailed);
    } finally {
      this.saving.set(false);
      this.tick.update((value) => value + 1);
      this.changed.emit();
    }
  }
}
