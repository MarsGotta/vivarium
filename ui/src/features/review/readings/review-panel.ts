import { ChangeDetectionStrategy, Component, computed, inject, resource, signal } from '@angular/core';
import { KiIcon, KiIconButton } from '@kimen/angular';
import { agree, es, fill } from '../../../copy/es';
import type { PresenceScope } from '../../../engine/bindings';
import { Engine } from '../../../engine/engine.service';
import { NormStore } from '../../../state/language/norm.store';
import { ReadingStore } from '../../../state/review/reading.store';
import { EditorSessionStore } from '../../../state/writing/editor-session.store';
import { OpenWorkStore } from '../../../state/tree/open-work.store';
import { lastReadLine } from '../../../rules/review/review';
import { GuideChecklist } from '../../documents';
import { PresenceCheck } from '../../team';
import { ReviewNow } from './review-now';
import { ReviewReadings } from './review-readings';
import { StyleFindings } from './style-findings';
import { NamedEarly } from '../../story';

/**
 * «Revisar» (Revisar.dc.html): one panel beside the part. Above, what Vivarium sees by itself, at once; below, the readings the AI
 * makes when the author asks. Then what the practice guide says to look at before publishing, and when the part was last read.
 */
@Component({
  selector: 'vv-review-panel',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [NamedEarly, KiIcon, KiIconButton, GuideChecklist, PresenceCheck, ReviewNow, ReviewReadings, StyleFindings],
  templateUrl: './review-panel.html',
  styleUrl: './review-panel.css',
})
export class ReviewPanel {
  protected readonly copy = es.norm;
  protected readonly guideCopy = es.guideView;
  protected readonly norm = inject(NormStore);
  private readonly session = inject(EditorSessionStore);
  private readonly openWork = inject(OpenWorkStore);
  private readonly reading = inject(ReadingStore);
  private readonly engine = inject(Engine);

  /** «Revisar la parte (III)». */
  protected readonly title = computed(() => {
    const part = this.session.current();
    if (!part) return es.review.action;
    // Outside a narrative the panel names the text by its number alone.
    const branch = this.openWork.narrative() ? part.reference : part.reference.replace(/([\d)]) «.*»$/, '$1');
    return fill(es.review.title, { article: agree(es.review.article, part.level.gender), branch });
  });
  protected readonly publishable = computed(() => this.session.current()?.publishable === true);
  protected readonly presenceScope = computed<PresenceScope | null>(() => {
    const id = this.session.current()?.id;
    return id ? { kind: 'part', branch: id } : null;
  });
  /** When it was last read, how much has changed since and that nothing blocks; a published part has nothing left to publish. */
  protected readonly foot = computed(() => {
    const last = this.reading.lastRead();
    const stale = last && !this.reading.upToDate() ? lastReadLine(last, Date.now() / 1000) : '';
    const line = last ? stale : es.review.unread;
    const said = line && !this.reading.active() ? [line] : [];
    return [...said, ...(this.session.current()?.status === 'published' ? [] : [this.openWork.work()?.installments ? es.review.nothingBlocks : es.review.nothingBlocksTogether])].join(' ');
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
