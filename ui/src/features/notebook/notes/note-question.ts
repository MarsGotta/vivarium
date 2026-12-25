import { ChangeDetectionStrategy, Component, input, output } from '@angular/core';
import { KiButton, KiDialog } from '@kimen/angular';
import { notes as copy } from '../../../copy/notes';
import { fill } from '../../../copy/es';

/** «¿Quitar «…»?»: what goes and what stays (NotaQuitar), with the keyboard on «Cancelar». */
@Component({
  selector: 'vv-note-question',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiDialog],
  template: `
    <ki-dialog open class="vv-dlg" [heading]="fill(copy.removeTitle, { title: title() })" (ki-close)="kept.emit()">
      <p>{{ talk() ? copy.removeTalk : copy.removeNote }}</p>
      @if (failed()) { <p role="status">{{ copy.removeFailed }}</p> }
      <div slot="footer" class="vv-dlg-f">
        <ki-button variant="secondary" size="sm" autofocus (click)="kept.emit()">{{ copy.cancel }}</ki-button>
        <ki-button variant="primary" tone="danger" size="sm" (click)="confirmed.emit()">{{ copy.remove }}</ki-button>
      </div>
    </ki-dialog>
  `,
  styles: `
    ki-dialog { --ki-dialog-min-width: 400px; --ki-dialog-max-width: 400px; }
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
