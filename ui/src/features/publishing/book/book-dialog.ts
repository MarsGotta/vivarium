import { savedLine, lowerFirst } from '../../../rules/phrases';
import { ChangeDetectionStrategy, Component, DestroyRef, computed, inject, input, output, signal } from '@angular/core';
import { KiButton, KiDialog } from '@kimen/angular';
import { bookCopy } from '../../../copy/book';
import { agree, es, fill } from '../../../copy/es';
import type { BookChoice, BookReceipt, BookSummary } from '../../../engine/bindings';
import { Engine } from '../../../engine/engine.service';
import { EngineError } from '../../../engine/error';
import * as words from '../../../rules/publishing/book';
import { longDate } from '../../../rules/dates';
import { BookStore } from '../../../state/publishing/book.store';
import { EditorSessionStore } from '../../../state/writing/editor-session.store';
import { OpenWorkStore } from '../../../state/tree/open-work.store';

/** What is shorter than this says nothing while it lasts. */
const QUIET_MS = 1000;

/**
 * «Publicar la obra…» (P27): the whole work as an HTML and a PDF in a folder, what stays here, and the record that the
 * author published it. Vivarium publishes nothing by itself.
 */
@Component({
  selector: 'vv-book-dialog',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiDialog],
  templateUrl: './book-dialog.html',
  styleUrl: './book-dialog.css',
})
export class BookDialog {
  readonly workId = input.required<string>();
  readonly closed = output<void>();

  private readonly engine = inject(Engine);
  private readonly book = inject(BookStore);
  private readonly session = inject(EditorSessionStore);
  private readonly openWork = inject(OpenWorkStore);
  protected readonly copy = bookCopy;
  protected readonly words = words;
  protected readonly summary = signal<BookSummary | null>(null);
  protected readonly unread = signal(false);
  protected readonly choice = signal<BookChoice>({ all: false, front: true, index: true, tables: true, sources: false });
  protected readonly savedLine = savedLine;
  protected readonly receipt = signal<BookReceipt | null>(null);
  /** Why the last «Marcar como publicada» did not. */
  protected readonly refused = signal<string | null>(null);
  protected readonly busy = signal(false);
  protected readonly slow = signal(false);
  protected readonly failure = computed(() => {
    const receipt = this.receipt();
    return receipt ? words.failureOf(receipt) : null;
  });
  protected readonly heading = computed(() => fill(bookCopy.title, { work: this.summary()?.title ?? '' }));
  protected readonly nothingHint = computed(() => {
    const summary = this.summary();
    return summary ? fill(bookCopy.nothingHint, { article: lowerFirst(agree(es.outside.article, summary.gender)), noun: summary.noun }) : '';
  });
  protected readonly byline = computed(() => {
    const summary = this.summary();
    if (!summary) return '';
    return summary.author ? fill(bookCopy.frontBy, { work: summary.title, author: summary.author }) : summary.title;
  });
  protected readonly publishedOn = computed(() => {
    const day = this.summary()?.publishedOn;
    return day ? fill(bookCopy.marked, { day: longDate(day) }) : null;
  });
  private timer: ReturnType<typeof setTimeout> | undefined;

  constructor() {
    inject(DestroyRef).onDestroy(() => clearTimeout(this.timer));
    queueMicrotask(() => void this.load());
  }

  private async load(): Promise<void> {
    // What is on screen is saved first, so the files say what the author sees.
    if (this.openWork.id() === this.workId() && !await this.session.flushPending()) return this.unread.set(true);
    const summary = await this.engine.bookSummary(this.workId()).catch(() => null);
    this.summary.set(summary);
    this.unread.set(summary === null);
  }

  protected pick(change: Partial<BookChoice>): void {
    this.choice.update((choice) => ({ ...choice, ...change }));
  }

  protected async save(ask: boolean): Promise<void> {
    if (this.busy()) return;
    const id = this.workId();
    if (ask && !await this.book.chooseFolder(id).catch(() => null)) return;
    this.busy.set(true);
    this.timer = setTimeout(() => this.slow.set(true), QUIET_MS);
    const receipt = await this.book.save(id, this.choice()).catch(() => null);
    clearTimeout(this.timer);
    this.slow.set(false);
    this.busy.set(false);
    // Cancelled in time, nothing was written: back to what goes out.
    if (receipt && receipt.files.length === 0 && receipt.failed.length === 0) return;
    this.receipt.set(receipt ?? { folder: null, picturesLeft: 0, files: [], failed: [{ name: `${id}.html`, why: 'other' }, { name: `${id}.pdf`, why: 'other' }] });
  }

  protected cancelSaving(): void {
    void this.book.cancel().catch(() => undefined);
  }

  protected reveal(): void {
    void this.engine.revealInFinder({ kind: 'outputs', workId: this.workId(), branchId: this.workId() }).catch(() => undefined);
  }

  protected async mark(): Promise<void> {
    if (this.busy()) return;
    this.busy.set(true);
    this.refused.set(null);
    const refusal = await this.book.markPublished(this.workId())
      .then(() => null, (error: unknown) => words.markRefused(error instanceof EngineError ? error.code : null, this.summary()?.recordUnread === true));
    this.busy.set(false);
    if (refusal) return this.refused.set(refusal);
    this.receipt.set(null);
    await this.load();
  }

  protected close(): void {
    if (!this.busy()) this.closed.emit();
  }
}
