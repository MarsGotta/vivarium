import { ChangeDetectionStrategy, Component, input, output } from '@angular/core';
import { KiIcon, KiIconButton, KiTooltip } from '@kimen/angular';
import { es } from '../../../copy/es';
import { Waits } from '../../../shared/waits';

/** The two icons of the writing's header, as Main.dc.html draws them: Escuchar and Modo foco. «Nueva escena» is in the bar's «⋯». */
@Component({
  selector: 'vv-editor-actions',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiIcon, KiIconButton, KiTooltip, Waits],
  template: `
    @if (canListen()) {
      <ki-tooltip [label]="listen.shortcut" placement="bottom">
        <ki-icon-button variant="quaternary" size="sm" [label]="listen.start" aria-keyshortcuts="Alt+Meta+L"
          [waits]="busy()" (click)="listenRequested.emit()">
          <ki-icon name="headphones" />
        </ki-icon-button>
      </ki-tooltip>
    }
    <ki-icon-button variant="quaternary" size="sm" [label]="focus.enter" [waits]="busy()"
      (click)="focusRequested.emit()">
      <ki-icon name="maximize-2" />
    </ki-icon-button>
  `,
  styles: ':host { display: flex; gap: 2px; }',
})
export class EditorActions {
  readonly canListen = input.required<boolean>();
  readonly busy = input.required<boolean>();
  readonly listenRequested = output();
  readonly focusRequested = output();
  protected readonly listen = es.listen;
  protected readonly focus = es.focus;
}
