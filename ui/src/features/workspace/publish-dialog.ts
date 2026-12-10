import { ChangeDetectionStrategy, Component, ElementRef, Injector, afterNextRender, computed, inject, input, output, signal, viewChild } from '@angular/core';
import { KiButton, KiIcon } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { BranchView, PublishInfo } from '../../engine/bindings';
import { Engine } from '../../engine/engine.service';
import { copyNotice, publishWords } from '../../rules/phrases';
import { WorkStore } from '../../state/work.store';
import { ConflictDialog } from './conflict-dialog';

/** The confirmation and its publication details, as drawn in Publicar.dc.html. */
@Component({
  selector: 'vv-publish-dialog',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiIcon, ConflictDialog],
  templateUrl: './publish-dialog.html',
  styleUrl: './publish-dialog.css',
  host: { '(document:keydown.escape)': 'cancel()' },
})
export class PublishDialog {
  private readonly engine = inject(Engine);
  private readonly store = inject(WorkStore);
  private readonly injector = inject(Injector);
  private readonly cancelButton = viewChild('cancelButton', { read: ElementRef<HTMLElement> });

  readonly workId = input.required<string>();
  readonly branch = input.required<BranchView>();
  readonly closed = output<void>();
  readonly published = output<void>();

  protected readonly copy = es.publish;
  protected readonly closeLine = es.publish.cycleClose;
  protected readonly copyLabel = es.cycle.copy;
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
      afterNextRender(() => this.cancelButton()?.nativeElement.focus(), { injector: this.injector });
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
