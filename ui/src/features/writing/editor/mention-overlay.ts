import { ChangeDetectionStrategy, Component, computed, inject } from '@angular/core';
import { KiBadge } from '@kimen/angular';
import { MediaImage } from '../../../shared/media-image';
import { es, fill } from '../../../copy/es';
import { OpenWorkStore } from '../../../state/tree/open-work.store';
import { MentionController } from './mention-controller';

@Component({
  selector: 'vv-mention-overlay',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiBadge, MediaImage],
  templateUrl: './mention-overlay.html',
  styleUrl: './mention-overlay.css',
})
export class MentionOverlay {
  protected readonly mentions = inject(MentionController);
  protected readonly copy = es.mentions;
  private readonly openWork = inject(OpenWorkStore);
  protected readonly previewLabel = computed(() => fill(this.copy.preview, { name: this.preview()?.name ?? '' }));
  protected readonly preview = computed(() => this.mentions.candidates()[0]?.root);
  protected readonly latest = computed(() => this.mentions.report()?.rows[0]);
  /** The part named as everywhere else («18 · Aida (III)»), by its short name in the tree. */
  private readonly where = computed(() => {
    const row = this.latest();
    return row ? (this.openWork.work()?.nodes.find((node) => node.id === row.branchId)?.short ?? row.location) : '';
  });
  protected readonly latestLabel = computed(() => fill(this.copy.latest, { location: this.where() }));
  protected readonly badge = computed(() => {
    const status = this.preview()?.status;
    if (status === 'stable') return es.roots.firm;
    if (status === 'deprecated') return es.roots.deprecated;
    return es.roots.draft;
  });
  protected readonly count = computed(() => {
    const count = this.mentions.report()?.rows.length;
    return count === undefined ? null : fill(count === 1 ? this.copy.countOne : this.copy.countMany, { count: String(count) });
  });
  protected readonly groups = computed(() => {
    const report = this.mentions.report();
    if (!report?.groups) return null;
    return fill(this.copy.appears, { groups: String(report.groups), level: report.groups === 1 ? report.noun : report.plural });
  });
  protected readonly totals = computed(() => [this.count(), this.groups()].filter((total): total is string => total !== null));
  protected pointY(top: number, bottom: number): number {
    return this.above(bottom) ? top : bottom;
  }

  protected above(bottom: number): boolean {
    return bottom + 320 > window.innerHeight;
  }
}
