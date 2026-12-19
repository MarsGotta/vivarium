import { ChangeDetectionStrategy, Component, afterNextRender, computed, inject, input, output, signal } from '@angular/core';
import { KiButton, KiDialog, KiIcon } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { BranchView, PublishInfo } from '../../engine/bindings';
import { Engine } from '../../engine/engine.service';
import { outputsNotice } from '../../rules/outputs';
import { copyNotice, publishWords } from '../../rules/phrases';
import { WorkStore } from '../../state/work.store';
import { ConflictDialog } from './conflict-dialog';

/** How many facts the dialog names before it says how many more there are. */
const MOST_FACTS = 3;

/** The confirmation and its publication details, as drawn in Publicar.dc.html. */
@Component({
  selector: 'vv-publish-dialog',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiDialog, KiIcon, ConflictDialog],
  templateUrl: './publish-dialog.html',
  styleUrl: './publish-dialog.css',
})
export class PublishDialog {
  private readonly engine = inject(Engine);
  private readonly store = inject(WorkStore);

  readonly workId = input.required<string>();
  readonly branch = input.required<BranchView>();
  readonly closed = output<void>();
  readonly published = output<void>();

  protected readonly copy = es.publish;
  protected readonly closeLine = es.publish.cycleClose;
  protected readonly copyLabel = es.cycle.copy;
  protected readonly outputsLabel = es.outputs.button;
  protected readonly coverCopy = es.cover;
  protected readonly info = signal<PublishInfo | null>(null);
  protected readonly notice = signal<string | null>(null);
  protected readonly failure = signal<'outside' | 'failed' | null>(null);
  protected readonly busy = signal(false);
  protected readonly conflict = computed(() => this.failure() === 'outside' && this.store.conflict() !== null);
  protected readonly title = computed(() => publishWords(this.branch(), this.copy.title));
  protected readonly reading = computed(() => {
    const minutes = this.info()?.readingMinutes ?? 0;
    return minutes === 1 ? this.copy.oneMinute : fill(this.copy.reading, { minutes: String(minutes) });
  });
  protected readonly factsText = computed(() => {
    const facts = this.info()?.facts ?? [];
    if (facts.length === 0) return null;
    const shown = facts.slice(0, MOST_FACTS);
    const list = [...shown, ...(facts.length > shown.length ? [fill(this.copy.moreFacts, { count: String(facts.length - shown.length) })] : [])].join('; ');
    return fill(facts.length === 1 ? this.copy.oneFact : this.copy.facts, { count: String(facts.length), list });
  });
  protected readonly commentText = computed(() => {
    const count = this.info()?.openComments ?? 0;
    if (count === 0) return null;
    return count === 1 ? this.copy.oneComment : fill(this.copy.comments, { count: String(count) });
  });
  protected readonly failureText = computed(() => {
    const failed = this.failure();
    return failed ? publishWords(this.branch(), this.copy[failed]) : null;
  });

  constructor() {
    afterNextRender(() => void this.loadInfo());
  }

  private async loadInfo(): Promise<void> {
    try {
      this.info.set(await this.engine.publishInfo(this.workId(), this.branch().id));
    } catch {
      this.closed.emit();
    }
  }

  protected async copyToClipboard(): Promise<void> {
    if (this.busy()) return;
    this.busy.set(true);
    this.notice.set(null);
    try {
      const branch = this.branch();
      const result = await this.store.copyForPublishing(this.workId(), branch.id);
      this.notice.set(copyNotice(branch, result));
    } finally {
      this.busy.set(false);
    }
  }

  /** A header image the PDF cannot hold (a SVG has no rasteriser here, an AVIF no decoder): only the HTML carries it. */
  protected readonly coverOutOfPdf = computed(() => /\.(svg|avif)$/i.test(this.info()?.cover?.path ?? ''));

  /** The header image of the part is uploaded in Wattpad by hand: the Finder shows where its file is. */
  protected showCover(): void {
    void this.engine.revealInFinder({ kind: 'partCover', workId: this.workId(), branchId: this.branch().id }).catch(() => undefined);
  }

  protected async saveOutputs(): Promise<void> {
    if (this.busy()) return;
    this.busy.set(true);
    this.notice.set(null);
    try {
      const branch = this.branch();
      this.notice.set(outputsNotice(branch, await this.store.saveOutputs(this.workId(), branch.id)));
    } finally {
      this.busy.set(false);
    }
  }

  protected async confirm(): Promise<void> {
    if (this.busy()) return;
    this.busy.set(true);
    this.failure.set(null);
    this.notice.set(null);
    const result = await this.store.publishCurrent(this.workId(), this.branch().id);
    this.busy.set(false);
    if (result === 'published') this.published.emit();
    else if (result === 'alreadyPublished') this.closed.emit();
    else this.failure.set(result);
  }

  protected cancel(): void {
    if (!this.busy()) this.closed.emit();
  }
}
