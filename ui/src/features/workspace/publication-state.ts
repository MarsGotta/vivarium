import { ChangeDetectionStrategy, Component, DestroyRef, type ElementRef, afterRenderEffect, computed, inject, linkedSignal, signal, viewChild } from '@angular/core';
import { KiButton } from '@kimen/angular';
import { agree, es, fill } from '../../copy/es';
import { isIsoDate, longDate } from '../../rules/planned';
import { lowerFirst } from '../../rules/phrases';
import { ApprovalStore } from '../../state/approval.store';
import { ShellActions } from '../../state/shell-actions';
import { WorkStore } from '../../state/work.store';
import { Waits } from '../../shared/waits';

/**
 * What changes the state of the open part once it is approved: it is given a day, keeps it, loses it or goes back to draft.
 * Published is reached only by marking it published, and a draft is approved without a popover (P23). The state is the badge
 * of the part's header; this opens from «⋯» («Poner fecha…», «Cambiar la fecha…») and hangs from that badge. The state lives
 * in the part's own front matter; this only asks the engine to change it.
 */
@Component({
  selector: 'vv-publication-state',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, Waits],
  templateUrl: './publication-state.html',
  styleUrl: './publication-state.css',
  host: { '(document:keydown.escape)': 'close()' },
})
export class PublicationState {
  private readonly store = inject(WorkStore);
  private readonly approval = inject(ApprovalStore);
  protected readonly copy = es.control;
  protected readonly open = linkedSignal({ source: () => this.store.current()?.id, computation: () => false });
  protected readonly busy = signal(false);
  protected readonly failed = signal(false);
  protected readonly text = signal('');
  protected readonly status = computed(() => this.store.current()?.status ?? null);
  /** Published parts keep their state, and a draft has nothing to choose: the popover is for approved parts, with a day or without. */
  protected readonly available = computed(() => this.status() === 'approved' || this.status() === 'scheduled');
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
    return this.copy.approvedBody;
  });
  protected readonly valid = computed(() => isIsoDate(this.text()));

  private readonly popover = viewChild<ElementRef<HTMLFormElement>>('popover');

  constructor() {
    afterRenderEffect({ write: () => this.popover()?.nativeElement.showPopover() });
    const released = inject(ShellActions).register('state', () => this.change(), () => this.status() === 'draft' || this.available());
    inject(DestroyRef).onDestroy(released);
  }

  /** A draft is approved at once, or read first; an approved part opens its popover. */
  private change(): void {
    if (this.status() === 'draft') void this.approval.approve();
    else this.toggle();
  }

  private toggle(): void {
    if (this.open()) {
      this.close();
      return;
    }
    this.text.set(this.store.current()?.planned ?? '');
    this.failed.set(false);
    this.open.set(true);
  }

  protected close(): void {
    if (!this.busy()) this.open.set(false);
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
