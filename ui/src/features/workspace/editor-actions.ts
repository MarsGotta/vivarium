import { ChangeDetectionStrategy, Component, input, output } from '@angular/core';
import { KiIcon, KiIconButton, KiTooltip } from '@kimen/angular';
import { es } from '../../copy/es';

@Component({
  selector: 'vv-editor-actions',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiIcon, KiIconButton, KiTooltip],
  template: `
    @if (canListen()) {
      <ki-tooltip [label]="listen.shortcut" placement="bottom">
        <ki-icon-button variant="quaternary" size="sm" [label]="listen.start" aria-keyshortcuts="Alt+Meta+L"
          [disabled]="busy()" (click)="listenRequested.emit()">
          <ki-icon name="headphones" />
        </ki-icon-button>
      </ki-tooltip>
    }
    @if (canScene()) {
      <ki-tooltip [label]="scenes.newSceneHint" placement="bottom">
        <ki-icon-button variant="quaternary" size="sm" [label]="scenes.newScene" [disabled]="busy()"
          (click)="sceneRequested.emit()">
          <ki-icon name="between-vertical-end" />
        </ki-icon-button>
      </ki-tooltip>
    }
    <ki-icon-button variant="quaternary" size="sm" [label]="focus.enter" [disabled]="busy()"
      (click)="focusRequested.emit()">
      <ki-icon name="maximize-2" />
    </ki-icon-button>
  `,
  styles: ':host { display: flex; gap: 2px; }',
})
export class EditorActions {
  readonly canListen = input.required<boolean>();
  readonly busy = input.required<boolean>();
  /** Whether the part in the editor can have a scene started in it. */
  readonly canScene = input(false);
  readonly sceneRequested = output();
  readonly listenRequested = output();
  readonly focusRequested = output();
  protected readonly listen = es.listen;
  protected readonly focus = es.focus;
  protected readonly scenes = es.scenes;
}
