import { NgTemplateOutlet } from '@angular/common';
import { ChangeDetectionStrategy, Component, booleanAttribute, input, output } from '@angular/core';
import { KiButton, KiDialog } from '@kimen/angular';
import { Waits } from './waits';

/**
 * A question over the window: its heading, what it says, «Cancelar» and the button that does it. `alert` is the window of
 * the library's boards (`.vv-dlg`); without it the question keeps the component library's own look. Whoever asks writes
 * the body, adds any button that stands before the two, and gives its width as custom properties of `vv-question-dialog`.
 */
@Component({
  selector: 'vv-question-dialog',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiDialog, NgTemplateOutlet, Waits],
  template: `
    <!-- Escape, and every other way of closing it, keeps things as they are. -->
    <ki-dialog open [class]="dress()" [class.vv-dlg]="alert()" [heading]="heading()" (ki-close)="kept.emit()">
      <ng-content />
      @if (alert()) {
        <div slot="footer" class="vv-dlg-f"><ng-container [ngTemplateOutlet]="ways" /></div>
      } @else {
        <ng-container [ngTemplateOutlet]="ways" />
      }
    </ki-dialog>
    <ng-template #ways>
      <ng-content select="[slot=footer]" />
      @if (cancel(); as words) {
        <ki-button slot="footer" [variant]="alert() ? 'secondary' : 'quaternary'" [size]="size()" [attr.autofocus]="cautious() ? '' : null"
          [waits]="cancelWaits()" [disabled]="cancelDisabled()" (click)="kept.emit()">{{ words }}</ki-button>
      }
      @if (confirm(); as words) {
        <ki-button slot="footer" variant="primary" [attr.tone]="tone()" [size]="size()" [waits]="busy()" [disabled]="confirmDisabled()"
          (click)="confirmed.emit()">{{ words }}</ki-button>
      }
    </ng-template>
  `,
  styles: ':host { display: contents; }',
})
export class QuestionDialog {
  readonly heading = input.required<string>();
  /** The words of each button; one that has none is not drawn. */
  readonly cancel = input<string | null>(null);
  readonly confirm = input<string | null>(null);
  readonly tone = input<'danger' | null>(null);
  readonly size = input<'sm' | 'md'>('sm');
  readonly alert = input(false, { transform: booleanAttribute });
  /** The classes of a window drawn on a board of its own. */
  readonly dress = input('');
  /** The keyboard starts on «Cancelar». */
  readonly cautious = input(false, { transform: booleanAttribute });
  /** What the question asked for is under way: the button that asked waits for it. */
  readonly busy = input(false);
  readonly cancelWaits = input(false);
  readonly cancelDisabled = input(false);
  readonly confirmDisabled = input(false);
  /** «Cancelar», or the question closed some other way. */
  readonly kept = output<void>();
  readonly confirmed = output<void>();
}
