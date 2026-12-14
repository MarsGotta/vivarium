import { ChangeDetectionStrategy, Component, DestroyRef, type ElementRef, afterRenderEffect, computed, inject, linkedSignal, signal, viewChild } from '@angular/core';
import { KiButton } from '@kimen/angular';
import { agree, es, fill } from '../../copy/es';
import type { Model, SecondReadingRecord } from '../../engine/bindings';
import { isIsoDate, longDate } from '../../rules/planned';
import { lowerFirst } from '../../rules/phrases';
import { SecondReadingStore } from '../../state/second-reading.store';
import { ShellActions } from '../../state/shell-actions';
import { WorkStore } from '../../state/work.store';

/**
 * What changes the state of the open part: a draft is approved, an approved part is given a day, a
 * scheduled part keeps it or goes back. Published is reached only by marking it published. The state
 * is the badge of the part's header; this popover opens from «⋯» («Aprobar…», «Programar…») and hangs
 * from that badge. The state lives in the part's own front matter; this only asks the engine to change it.
 */
@Component({
  selector: 'vv-publication-state',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton],
  templateUrl: './publication-state.html',
  styleUrl: './publication-state.css',
  host: { '(document:keydown.escape)': 'close()' },
})
export class PublicationState {
  private readonly store = inject(WorkStore);
  protected readonly reading = inject(SecondReadingStore);
  protected readonly copy = es.control;
  protected readonly readingCopy = es.secondReading;
  protected readonly open = linkedSignal({ source: () => this.store.current()?.id, computation: () => false });
  protected readonly busy = signal(false);
  protected readonly failed = signal(false);
  protected readonly text = signal('');
  protected readonly status = computed(() => this.store.current()?.status ?? null);
  /** Published parts keep their state: the control is for drafts, approved and scheduled parts. */
  protected readonly available = computed(() => {
    const status = this.status();
    return status === 'draft' || status === 'approved' || status === 'scheduled';
  });
  protected readonly dialog = computed(() => {
    const level = this.store.current()?.level;
    return level ? fill(this.copy.dialog, { article: lowerFirst(agree(es.outside.article, level.gender)), noun: level.noun }) : '';
  });
  protected readonly body = computed(() => {
    const status = this.status();
    if (status === 'scheduled') {
      const day = this.store.current()?.planned;
      return fill(this.copy.scheduledBody, { date: day ? longDate(day) : '' });
    }
    return status === 'approved' ? this.copy.approvedBody : this.copy.draftBody;
  });
  protected readonly valid = computed(() => isIsoDate(this.text()));

  private readonly popover = viewChild<ElementRef<HTMLFormElement>>('popover');

  constructor() {
    afterRenderEffect({ write: () => this.popover()?.nativeElement.showPopover() });
    const released = inject(ShellActions).register('state', () => this.toggle(), () => this.available());
    inject(DestroyRef).onDestroy(released);
  }

  /** What the second reading says in the popover of a draft: that it runs, that it ran, or why it did not. */
  protected readonly readingLine = computed(() => {
    const state = this.reading.state();
    if (!state) return null;
    if (this.reading.running()) return this.line('running', state.reader, this.readingCopy.runningHint);
    const record = state.record;
    if (record?.outcome === 'ran') return this.ranLine(record);
    if (record?.reason) return { text: this.readingCopy.skipped[record.reason], hint: '' };
    if (this.reading.failed()) return { text: this.readingCopy.failed, hint: '' };
    return state.reader ? { text: this.readingCopy.heading, hint: this.readingCopy.offerHint } : { text: this.readingCopy.noModel, hint: this.readingCopy.explained };
  });
  /** The author can ask for the reading when it is not running and the text has none yet. */
  protected readonly canOffer = computed(() => {
    const state = this.reading.state();
    return Boolean(state?.reader && !state.record && !this.reading.running());
  });

  protected toggle(): void {
    if (this.open()) {
      this.close();
      return;
    }
    this.text.set(this.store.current()?.planned ?? '');
    this.failed.set(false);
    this.open.set(true);
    if (this.status() === 'draft') void this.readBeforeApproving();
  }

  private line(key: 'running', model: Model | null, hint: string) {
    return { text: fill(this.readingCopy[key], { model: this.reading.name(model) }), hint };
  }

  private ranLine(record: SecondReadingRecord) {
    const model = this.reading.name(record.reader);
    const same = record.sameModel ? fill(this.readingCopy.sameModel, { model }) : '';
    return { text: fill(this.readingCopy.ran, { model, found: this.reading.found(record.comments) }), hint: same };
  }

  /** Opening the control on a draft starts the second reading by itself while the setting is on. */
  private async readBeforeApproving(): Promise<void> {
    await this.reading.load();
    if (this.reading.due()) await this.reading.start('approve');
  }

  protected askReading(): Promise<void> {
    return this.reading.start('approve');
  }

  protected close(): void {
    if (!this.busy()) this.open.set(false);
  }

  /** Approving is never held back: what the second reading did, or why it did not, goes to the part's history first. */
  protected async approve(): Promise<void> {
    if (this.busy()) return;
    this.busy.set(true);
    try {
      await this.reading.decline('approve');
    } finally {
      this.busy.set(false);
    }
    await this.write({ kind: 'approved' });
  }

  protected async schedule(): Promise<void> {
    if (this.valid()) await this.write({ kind: 'scheduled', day: this.text() });
  }

  protected unschedule(): Promise<void> {
    return this.write({ kind: 'approved' }, true);
  }

  protected draft(): Promise<void> {
    return this.write({ kind: 'draft' });
  }

  private async write(change: Parameters<WorkStore['setPublicationState']>[0], clearDay = false): Promise<void> {
    if (this.busy()) return;
    this.busy.set(true);
    let result = true;
    if (clearDay) result = await this.store.setPlanned(null);
    if (result) result = await this.store.setPublicationState(change);
    this.busy.set(false);
    if (result) this.open.set(false);
    else this.failed.set(true);
  }
}
