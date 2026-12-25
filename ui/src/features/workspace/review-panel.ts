import { ChangeDetectionStrategy, Component, computed, inject, resource, signal } from '@angular/core';
import { KiIcon, KiIconButton } from '@kimen/angular';
import { agree, es, fill } from '../../copy/es';
import type { PresenceScope } from '../../engine/bindings';
import { Engine } from '../../engine/engine.service';
import { NormStore } from '../../state/norm.store';
import { ReadingStore } from '../../state/reading.store';
import { WorkStore } from '../../state/work.store';
import { lastReadLine } from '../../rules/review';
import { GuideChecklist } from '../documents';
import { PresenceCheck } from '../presence';
import { ReviewNow } from './review-now';
import { ReviewReadings } from './review-readings';
import { StyleFindings } from './style-findings';

/**
 * «Revisar» (Revisar.dc.html): one panel beside the part. Above, what Vivarium sees by itself, at once; below, the readings the AI
 * makes when the author asks. Then what the practice guide says to look at before publishing, and when the part was last read.
 */
@Component({
  selector: 'vv-review-panel',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiIcon, KiIconButton, GuideChecklist, PresenceCheck, ReviewNow, ReviewReadings, StyleFindings],
  templateUrl: './review-panel.html',
  styleUrl: './review-panel.css',
})
export class ReviewPanel {
  protected readonly copy = es.norm;
  protected readonly guideCopy = es.guideView;
  protected readonly norm = inject(NormStore);
  private readonly store = inject(WorkStore);
  private readonly reading = inject(ReadingStore);
  private readonly engine = inject(Engine);

  /** «Revisar la parte (III)». */
  protected readonly title = computed(() => {
    const part = this.store.current();
    return part ? fill(es.review.title, { article: agree(es.review.article, part.level.gender), branch: part.reference }) : es.review.action;
  });
  protected readonly publishable = computed(() => this.store.current()?.publishable === true);
  protected readonly presenceScope = computed<PresenceScope | null>(() => {
    const id = this.store.current()?.id;
    return id ? { kind: 'part', branch: id } : null;
  });
  /** When it was last read, how much has changed since and that nothing blocks; a published part has nothing left to publish. */
  protected readonly foot = computed(() => {
    const last = this.reading.lastRead();
    const said = last && !this.reading.upToDate() && !this.reading.active() ? [lastReadLine(last, Date.now() / 1000)] : [];
    return [...said, ...(this.store.current()?.status === 'published' ? [] : [es.review.nothingBlocks])].join(' ');
  });

  private readonly ticks = signal(0);
  /** The practice guide's list before publishing, when the space has a guide that writes one. */
  private readonly guide = resource({
    params: () => (this.publishable() ? { ticks: this.ticks() } : undefined),
    loader: async () => {
      const data = await this.engine.guideView();
      const list = data.view.kind === 'guide' ? data.view.guide.checklist : null;
      return list ? { list, revision: data.revision } : null;
    },
  });
  protected readonly checklist = computed(() => (this.guide.hasValue() ? this.guide.value() : null));

  protected reread(): void {
    this.ticks.update((count) => count + 1);
  }
}
