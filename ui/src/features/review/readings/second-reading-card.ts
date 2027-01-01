import { ChangeDetectionStrategy, Component, DestroyRef, ElementRef, afterRenderEffect, inject, output, untracked, viewChild } from '@angular/core';
import { KiButton } from '@kimen/angular';
import { es } from '../../../copy/es';
import { Copa } from '../../../shared/copa';
import { Waits } from '../../../shared/waits';
import { ApprovalStore } from '../../../state/publishing/approval.store';
import { OutsidePassages } from '../../outside';

/**
 * The card under a part's title while another model reads it before it is approved (P23): who reads and how far it is, what it
 * left, or why it could not. It never holds the author back: every one of its states has a way to approve or to go on.
 */
@Component({
  selector: 'vv-second-reading',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, Copa, OutsidePassages, Waits],
  templateUrl: './second-reading-card.html',
  styleUrl: './second-reading-card.css',
  host: { '[class.shown]': 'approval.card() !== null' },
})
export class SecondReadingCard {
  /** How much further down the text starts now: its owner keeps the line she is writing where it was. */
  readonly grew = output<number>();
  protected readonly approval = inject(ApprovalStore);
  protected readonly copy = es.secondReading;
  private readonly host = inject<ElementRef<HTMLElement>>(ElementRef).nativeElement;
  private readonly box = viewChild<ElementRef<HTMLElement>>('box');
  private answered = this.approval.called();
  private height = 0;

  constructor() {
    const observer = new ResizeObserver(() => this.measure());
    observer.observe(this.host, { box: 'border-box' });
    inject(DestroyRef).onDestroy(() => observer.disconnect());
    // What she asked for is answered here: the button she pressed is gone, and the focus comes to the card.
    afterRenderEffect(() => {
      const [called, box] = [this.approval.called(), this.box()];
      if (!box || called === untracked(() => this.answered)) return;
      this.answered = called;
      box.nativeElement.focus();
    });
  }

  private measure(): void {
    const { marginTop } = getComputedStyle(this.host);
    const height = this.host.offsetHeight + (Number.parseFloat(marginTop) || 0);
    const by = height - this.height;
    this.height = height;
    if (by) this.grew.emit(by);
  }
}
