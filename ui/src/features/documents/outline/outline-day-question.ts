import { ChangeDetectionStrategy, Component, ViewEncapsulation, computed, inject, signal } from '@angular/core';
import { KiButton, KiDialog } from '@kimen/angular';
import { es, fill } from '../../../copy/es';
import { longDay } from '../../../rules/documents/outline-edit';
import { OutlineEditStore } from '../../../state/documents/outline-edit.store';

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
      <ki-dialog class="vv-dlg dt-ask" open [heading]="ask.title" (ki-close)="done()">
        <p>{{ ask.text }}</p>
        <fieldset>
          <label class="vv-ar-r" [attr.data-on]="follow() ? '' : null">
            <input type="radio" name="outline-day" value="follow" [checked]="follow()" (change)="follow.set(true)" /><i></i>
            <span>{{ copy.changeDay }}<small>{{ followSaid() }}</small></span>
          </label>
          <label class="vv-ar-r" [attr.data-on]="follow() ? null : ''">
            <input type="radio" name="outline-day" value="keep" [checked]="!follow()" (change)="follow.set(false)" /><i></i>
            <span>{{ copy.jumpBack }}<small>{{ keepSaid() }}</small></span>
          </label>
        </fieldset>
        <div slot="footer" class="vv-dlg-f">
          <ki-button class="dt-confirm" variant="secondary" size="sm" (click)="done()">{{ copy.done }}</ki-button>
          <ki-button class="dt-undo" variant="quaternary" size="sm" (click)="takeBack()">{{ copy.undo }}</ki-button>
        </div>
      </ki-dialog>
    }
  `,
  styles: `
    ki-dialog.dt-ask {
      --ki-dialog-heading-font-family: var(--vv-font-ui); --ki-dialog-heading-font-size: 15px; --ki-dialog-heading-line-height: 20px; --ki-dialog-heading-font-weight: 600;
      --ki-dialog-heading-padding-block-start: 20px; --ki-dialog-heading-padding-block-end: 5px; --ki-dialog-heading-padding-inline: 20px;
      --ki-dialog-body-padding-inline: 20px;
      --ki-dialog-footer-padding-block-start: 10px; --ki-dialog-footer-padding-block-end: 20px; --ki-dialog-footer-padding-inline: 20px;
    }
    ki-dialog.dt-ask::part(heading) { font-weight: 600; }
    ki-dialog.dt-ask::part(body) { font-size: 13px; line-height: 20px; }
    ki-dialog.dt-ask > .vv-dlg-f { justify-content: flex-start; gap: 6px; }
    .dt-ask p { margin: 0 0 12px; color: var(--vv-ink-2); }
    .dt-ask fieldset { margin: 0; padding: 0; border: 0; }
    /* The ring drawn is the board's; the radio under it keeps the keys and what is read aloud. */
    .dt-ask input { position: absolute; margin: 0; opacity: 0; }
    .dt-ask input:focus-visible + i { outline: 2px solid var(--vv-moss); outline-offset: 2px; }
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
