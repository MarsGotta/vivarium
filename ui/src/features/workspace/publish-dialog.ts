import { ChangeDetectionStrategy, Component, DestroyRef, afterNextRender, computed, inject, input, output, signal } from '@angular/core';
import { KiButton, KiDialog, KiIcon } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { BranchView, PublishInfo } from '../../engine/bindings';
import { Engine } from '../../engine/engine.service';
import { askedAnew, mediaUrl } from '../../engine/media';
import { copyNotice, joinWith, publishWords } from '../../rules/phrases';
import { changedLine } from '../../rules/review';
import { countLine } from '../../rules/norm';
import { CommentsStore } from '../../state/comments.store';
import { NormStore } from '../../state/norm.store';
import { ReadingStore } from '../../state/reading.store';
import { WorkStore } from '../../state/work.store';
import { ConflictDialog } from './conflict-dialog';
import { OutputsSave } from './outputs-save';
import { Toast } from './toast';
import { ActionButton, type ActionOutcome } from '../../shared/action-button';
import { Waits } from '../../shared/waits';

/** How many facts the dialog names before it says how many more there are. */
const MOST_FACTS = 3;
/** How long the notice of a copy stays, as the one of the title bar. */
const NOTICE_MS = 5_000;

/** The confirmation and its publication details, as drawn in Publicar.dc.html. */
@Component({
  selector: 'vv-publish-dialog',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiDialog, KiIcon, ActionButton, ConflictDialog, OutputsSave, Toast, Waits],
  templateUrl: './publish-dialog.html',
  styleUrl: './publish-dialog.css',
})
export class PublishDialog {
  private readonly engine = inject(Engine);
  private readonly store = inject(WorkStore);
  private readonly comments = inject(CommentsStore);
  private readonly norm = inject(NormStore);
  private readonly readings = inject(ReadingStore);

  readonly workId = input.required<string>();
  readonly branch = input.required<BranchView>();
  readonly closed = output<void>();
  readonly published = output<void>();
  /** «Revisar», from what is still open. */
  readonly review = output<void>();

  protected readonly copy = es.publish;
  protected readonly closeLine = es.publish.cycleClose;
  protected readonly copyLabel = es.cycle.copy;
  protected readonly coverCopy = es.cover;
  protected readonly info = signal<PublishInfo | null>(null);
  protected readonly notice = signal<string | null>(null);
  private noticeTimer: ReturnType<typeof setTimeout> | undefined;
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
  private readonly slips = signal({ misspelled: 0, slips: 0 });
  /** «1 falta y 1 comentario de historia»: what «Revisar» would show; null when nothing is left. */
  protected readonly openText = computed(() => {
    const { misspelled, slips } = this.slips();
    const words = [
      ...(misspelled ? [countLine(misspelled, es.norm.misspelled)] : []),
      ...(slips ? [countLine(slips, es.norm.slips)] : []),
      ...this.comments.openByGroup().map(({ group, count }) => {
        const says = group.own ? this.copy.openOwn : this.copy.openComments;
        return fill(count === 1 ? says.one : says.many, { n: String(count), label: group.label.toLowerCase() });
      }),
    ];
    return words.length ? fill(this.copy.open, { list: joinWith(words, es.review.and) }) : null;
  });
  /** «Has cambiado 2 párrafos desde la última lectura. No impide publicar.» */
  protected readonly sinceText = computed(() => [changedLine(this.readings.lastRead()), this.copy.notBlocking].filter(Boolean).join(' '));
  protected readonly failureText = computed(() => {
    const failed = this.failure();
    return failed ? publishWords(this.branch(), this.copy[failed]) : null;
  });

  constructor() {
    afterNextRender(() => void this.loadInfo());
    inject(DestroyRef).onDestroy(() => clearTimeout(this.noticeTimer));
  }

  private async loadInfo(): Promise<void> {
    try {
      const [info, slips] = await Promise.all([this.engine.publishInfo(this.workId(), this.branch().id), this.norm.count(this.branch().id)]);
      this.slips.set(slips);
      this.info.set(info);
    } catch {
      this.closed.emit();
    }
  }

  /** What was copied is told in the passing notice; why it could not be, beside its button. */
  protected readonly copyToClipboard = async (): Promise<ActionOutcome> => {
    this.say(null);
    const branch = this.branch();
    const result = await this.store.copyForPublishing(this.workId(), branch.id);
    const words = copyNotice(branch, result, this.thumbnail() !== null);
    if (typeof result === 'string') return words;
    this.say(words);
    return null;
  };

  private say(words: string | null): void {
    clearTimeout(this.noticeTimer);
    this.notice.set(words);
    if (words) this.noticeTimer = setTimeout(() => this.notice.set(null), NOTICE_MS);
  }

  /** The address of the part's header image, when it names one that is there. */
  protected readonly thumbnail = computed(() => {
    const cover = this.info()?.cover;
    const src = cover ? askedAnew(mediaUrl(this.workId(), this.branch().id, cover.path)) : null;
    return this.lost() ? null : src;
  });
  protected readonly coverAlt = computed(() => this.info()?.cover?.alt ?? '');
  /** A header image that did not load is not there: there is nothing to upload. */
  protected readonly lost = signal(false);

  /** The header image of the part is uploaded by hand where she publishes: the Finder shows where its file is. */
  protected showCover(): void {
    void this.engine.revealInFinder({ kind: 'partCover', workId: this.workId(), branchId: this.branch().id }).catch(() => undefined);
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
