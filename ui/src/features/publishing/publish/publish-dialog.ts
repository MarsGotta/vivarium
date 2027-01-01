import { ChangeDetectionStrategy, Component, DestroyRef, afterNextRender, computed, inject, input, output, signal } from '@angular/core';
import { KiButton, KiDialog, KiIcon } from '@kimen/angular';
import { agree, es } from '../../../copy/es';
import type { BranchView, PublishInfo } from '../../../engine/bindings';
import { Engine } from '../../../engine/engine.service';
import { askedAnew, mediaUrl } from '../../../engine/media';
import { copyNotice, publishWords } from '../../../rules/phrases';
import { factsLine, openLine, readingLine, sinceLine } from '../../../rules/publishing/publish';
import { CommentsStore } from '../../../state/review/comments.store';
import { NormStore } from '../../../state/language/norm.store';
import { ReadingStore } from '../../../state/review/reading.store';
import { PublicationStore } from '../../../state/publishing/publication.store';
import { EditorSessionStore } from '../../../state/writing/editor-session.store';
import { ConflictDialog } from '../../writing';
import { OutputsSave } from './outputs-save';
import { type Notice, Notices } from '../../../state/base/notices.store';
import { NoticesHost } from '../../base';
import { ActionButton, type ActionOutcome } from '../../../shared/action-button';
import { Waits } from '../../../shared/waits';

/** The confirmation and its publication details, as drawn in Publicar.dc.html. */
@Component({
  selector: 'vv-publish-dialog',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiDialog, KiIcon, ActionButton, ConflictDialog, OutputsSave, NoticesHost, Waits],
  templateUrl: './publish-dialog.html',
  styleUrl: './publish-dialog.css',
})
export class PublishDialog {
  private readonly engine = inject(Engine);
  private readonly publication = inject(PublicationStore);
  private readonly session = inject(EditorSessionStore);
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
  private readonly notices = inject(Notices);
  /** The notice of the copy, which goes with the dialog. */
  private told: Notice | null = null;
  protected readonly failure = signal<'outside' | 'failed' | null>(null);
  protected readonly busy = signal(false);
  protected readonly conflict = computed(() => this.failure() === 'outside' && this.session.conflict() !== null);
  protected readonly title = computed(() => publishWords(this.branch(), this.copy.title));
  protected readonly confirmLabel = computed(() => agree(es.norm.mark, this.branch().level.gender));
  protected readonly reading = computed(() => readingLine(this.info()?.readingMinutes ?? 0));
  protected readonly factsText = computed(() => factsLine(this.info()?.facts ?? []));
  private readonly slips = signal({ misspelled: 0, slips: 0 });
  protected readonly openText = computed(() => openLine(this.slips(), this.comments.openByGroup()));
  protected readonly sinceText = computed(() => sinceLine(this.readings.lastRead()));
  protected readonly failureText = computed(() => {
    const failed = this.failure();
    return failed ? publishWords(this.branch(), this.copy[failed]) : null;
  });

  constructor() {
    afterNextRender(() => void this.loadInfo());
    inject(DestroyRef).onDestroy(() => this.notices.drop(this.told));
  }

  private async loadInfo(): Promise<void> {
    try {
      const [info, slips] = await Promise.all([this.engine.publishInfo(this.workId(), this.branch().id), this.norm.count(this.branch().id)]);
      this.slips.set(slips);
      this.info.set(info);
    } catch {
      // Without them there is nothing to ask her: she is told, instead of a click that does nothing.
      this.notices.say({ text: publishWords(this.branch(), this.copy.unread) });
      this.closed.emit();
    }
  }

  /** What was copied is told in the passing notice; why it could not be, beside its button. */
  protected readonly copyToClipboard = async (): Promise<ActionOutcome> => {
    this.notices.drop(this.told);
    const branch = this.branch();
    const result = await this.publication.copyForPublishing(this.workId(), branch.id);
    const words = copyNotice(branch, result, this.thumbnail() !== null);
    if (typeof result === 'string') return words;
    this.told = this.notices.say({ text: words, icon: 'check' });
    return null;
  };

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
    this.notices.drop(this.told);
    const result = await this.publication.publishCurrent(this.workId(), this.branch().id);
    this.busy.set(false);
    if (result === 'published') this.published.emit();
    else if (result === 'alreadyPublished') this.closed.emit();
    else this.failure.set(result);
  }

  protected cancel(): void {
    if (!this.busy()) this.closed.emit();
  }
}
