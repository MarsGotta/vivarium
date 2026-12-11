import { ChangeDetectionStrategy, Component, computed, inject, output, signal } from '@angular/core';
import { KiButton, KiStatus } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import { describeFinding, fixOfFinding } from '../../rules/health';
import { MetricsStore } from '../../state/metrics.store';

@Component({
  selector: 'vv-project-health',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiStatus],
  templateUrl: './project-health.html',
  styleUrl: './project-health.css',
})
export class ProjectHealth {
  readonly openRoot = output<string>();
  private readonly store = inject(MetricsStore);
  protected readonly copy = es.health;
  protected readonly open = signal(false);
  protected readonly findings = computed(() => this.store.health.hasValue() ? this.store.health.value() : null);
  protected readonly failed = computed(() => !!this.store.health.error());
  protected readonly label = computed(() => {
    const findings = this.findings();
    if (!findings) return this.failed() ? this.copy.unavailable : this.copy.loading;
    if (findings.length === 0) return this.copy.healthy;
    return findings.length === 1 ? this.copy.one : fill(this.copy.many, { count: String(findings.length) });
  });

  protected readonly description = describeFinding;
  protected readonly detail = fixOfFinding;
}
