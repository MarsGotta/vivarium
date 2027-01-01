import { ChangeDetectionStrategy, Component, input, output } from '@angular/core';
import { KiButton } from '@kimen/angular';
import { es } from '../../../copy/es';
import { Waits } from '../../../shared/waits';

/** «Deshacer» on an accepted close proposal, offered while the acceptance can still be taken back. */
@Component({
  selector: 'vv-close-undo',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, Waits],
  template: `
    @if (shown()) {
      <ki-button variant="ghost" size="xs" [waits]="busy()" (click)="undone.emit()">{{ copy.undo }}</ki-button>
    }
  `,
  host: { style: 'display: contents' },
})
export class CloseUndo {
  readonly shown = input(false);
  readonly busy = input(false);
  readonly undone = output();
  protected readonly copy = es.cycleClose;
}
