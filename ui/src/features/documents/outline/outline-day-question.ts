import { ChangeDetectionStrategy, Component, ViewEncapsulation, computed, inject, signal } from '@angular/core';
import { KiButton, KiDialog } from '@kimen/angular';
import { es, fill } from '../../../copy/es';
import { longDay } from '../../../rules/outline-edit';
import { OutlineEditStore } from '../../../state/outline-edit.store';

/**
 * A move that broke the order of the days (EscaletaEstados, «Rompe el orden de los días»): it asks once, on dropping, what
 * happens with the date. It never stops the move.
 */
@Component({
  selector: 'vv-outline-day-question',
  changeDetection: ChangeDetectionStrategy.OnPush,
  encapsulation: ViewEncapsulation.None,
  imports: [KiButton, KiDialog],
  template: `
    @if (edit.asking(); as ask) {
      <ki-dialog class="dt-ask" open [heading]="ask.title" (ki-close)="done()">
        <p class="dt-ask-text">{{ ask.text }}</p>
        <fieldset class="dt-ask-choices">
          <label><input type="radio" name="outline-day" value="follow" [checked]="follow()" (change)="follow.set(true)" /><span>{{ copy.changeDay }}<small>{{ followSaid() }}</small></span></label>
          <label><input type="radio" name="outline-day" value="keep" [checked]="!follow()" (change)="follow.set(false)" /><span>{{ copy.jumpBack }}<small>{{ keepSaid() }}</small></span></label>
        </fieldset>
        <ki-button slot="footer" class="dt-undo" variant="quaternary" size="sm" (click)="takeBack()">{{ copy.undo }}</ki-button>
        <ki-button slot="footer" class="dt-confirm" variant="primary" size="sm" (click)="done()">{{ copy.done }}</ki-button>
      </ki-dialog>
    }
  `,
  styles: `
    .dt-ask .dt-ask-text { margin: 0; font-size: 14px; line-height: 21px; color: var(--vv-ink); }
    .dt-ask-choices { border: 0; margin: 12px 0 0; padding: 0; display: grid; gap: 10px; }
    .dt-ask-choices label { display: flex; gap: 10px; align-items: flex-start; font-size: 13px; line-height: 18px; color: var(--vv-ink); text-align: left; }
    .dt-ask-choices input { accent-color: var(--vv-moss); margin: 2px 0 0; }
    .dt-ask-choices small { display: block; font-size: 12px; color: var(--vv-ink-3); }
  `,
})
export class OutlineDayQuestion {
  protected readonly edit = inject(OutlineEditStore);
  protected readonly copy = es.outlineViews;
  protected readonly follow = signal(true);
  protected readonly followSaid = computed(() => fill(this.copy.changeDaySub, { day: longDay(this.edit.asking()?.follow ?? null) }));
  protected readonly keepSaid = computed(() => fill(this.copy.jumpBackSub, { day: longDay(this.edit.asking()?.keep ?? null) }));

  /** «Listo», and leaving the question any other way: what is chosen is what happens. */
  protected done(): void {
    const follow = this.follow();
    this.follow.set(true);
    void this.edit.answer(follow);
  }

  protected takeBack(): void {
    this.follow.set(true);
    void this.edit.takeBack();
  }
}
