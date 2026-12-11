import { ChangeDetectionStrategy, Component, computed, inject, output } from '@angular/core';
import { KiBadge, KiButton, KiIcon, KiIconButton, KiProgress } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import { fixLabel, normLine } from '../../rules/norm';
import { ConsistencyStore } from '../../state/consistency.store';
import { ConsistencyFinding } from './consistency-finding';
import { NormStore } from '../../state/norm.store';
import { WorkStore } from '../../state/work.store';

@Component({
  selector: 'vv-check-panel',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiBadge, KiButton, KiIcon, KiIconButton, KiProgress, ConsistencyFinding],
  templateUrl: './check-panel.html',
  styleUrl: './check-panel.css',
})
export class CheckPanel {
  protected readonly copy = es.norm;
  protected readonly consistencyCopy = es.consistency;
  protected readonly consistency = inject(ConsistencyStore);
  protected readonly norm = inject(NormStore);
  private readonly store = inject(WorkStore);

  readonly publish = output<void>();

  protected readonly count = this.norm.count;
  protected readonly line = computed(() => (this.norm.stale() ? es.norm.stale : normLine(this.norm.slips())));
  protected readonly fixText = computed(() => fixLabel(this.count()));

  protected readonly countLine = computed(() => fill(this.copy.count, { n: String(this.count()) }));
  protected readonly publishable = computed(() => this.store.current()?.publishable === true);

  protected readonly findings = computed(() => {
    const found = this.consistency.found();
    const seen = new Set<string>();
    return (this.store.commentCards() ?? [])
      .filter(({ comment, ranges }) => comment.label === 'continuidad' && comment.status === 'open' && ranges.length
        && found.has(comment.id))
      .map(({ comment }) => comment)
      .filter(({ quote, root }) => {
        const key = JSON.stringify([quote, root]);
        return !seen.has(key) && !!seen.add(key);
      });
  });
  protected readonly continuityCount = computed(() => fill(this.consistencyCopy.count, { n: String(this.findings().length) }));
  protected readonly providerNotice = computed(() => {
    const run = this.consistency.result();
    if (run?.provider !== 'claude') return null;
    const { fallback, sameModel } = this.consistencyCopy;
    return run.fallback ? `${fallback} ${sameModel}` : sameModel;
  });
  protected readonly consistencyNotice = computed(() => {
    const run = this.consistency.result();
    if (run?.stage === 'integrityError') return this.consistencyCopy.integrity;
    if (run?.stage === 'cancelled') return this.consistencyCopy.cancelled;
    if (run?.stage === 'done' || this.consistency.busy() || !run || run.stage === 'missing') return null;
    return this.consistencyCopy.failed;
  });

  protected fix(): void {
    void this.norm.fix();
  }

  protected close(): void {
    this.norm.close();
  }

  protected markPublished(): void {
    this.publish.emit();
  }
}
