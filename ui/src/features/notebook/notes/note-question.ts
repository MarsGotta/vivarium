import { ChangeDetectionStrategy, Component, input, output } from '@angular/core';
import { notes as copy } from '../../../copy/notes';
import { fill } from '../../../copy/es';
import { QuestionDialog } from '../../../shared/question-dialog';

/** «¿Quitar «…»?»: what goes and what stays (NotaQuitar), with the keyboard on «Cancelar». */
@Component({
  selector: 'vv-note-question',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [QuestionDialog],
  template: `
    <vv-question-dialog alert cautious tone="danger" [heading]="fill(copy.removeTitle, { title: title() })" [cancel]="copy.cancel"
      [confirm]="copy.remove" (kept)="kept.emit()" (confirmed)="confirmed.emit()">
      <p>{{ talk() ? copy.removeTalk : copy.removeNote }}</p>
      @if (failed()) { <p role="status">{{ copy.removeFailed }}</p> }
    </vv-question-dialog>
  `,
  styles: `
    vv-question-dialog { --ki-dialog-min-width: 400px; --ki-dialog-max-width: 400px; }
    p { margin: 0; font-size: 13px; line-height: 20px; color: var(--vv-ink-2); }
  `,
})
export class NoteQuestion {
  readonly title = input.required<string>();
  readonly talk = input(false);
  readonly failed = input(false);
  readonly kept = output();
  readonly confirmed = output();
  protected readonly copy = copy;
  protected readonly fill = fill;
}
