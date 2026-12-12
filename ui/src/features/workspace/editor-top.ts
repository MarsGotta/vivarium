import { ChangeDetectionStrategy, Component, input, output } from '@angular/core';
import { KiIcon, KiIconButton, KiTooltip } from '@kimen/angular';
import { es } from '../../copy/es';
import { EditorActions } from './editor-actions';

/** The row above the title, as Main.dc.html draws it: where the branch sits, and the two actions at the far side. */
@Component({
  selector: 'vv-editor-top',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [EditorActions, KiIcon, KiIconButton, KiTooltip],
  template: `
    <p class="vv-meta caption">{{ trail() }}
      @if (help()) {
        <ki-tooltip [label]="help()" placement="bottom">
          <ki-icon-button variant="quaternary" size="xs" [label]="copy.help"><ki-icon name="circle-help" /></ki-icon-button>
        </ki-tooltip>
      }
    </p>
    @if (actions()) {
      <vv-editor-actions [canListen]="canListen()" [canScene]="canScene()" [busy]="busy()" (sceneRequested)="sceneRequested.emit()" (listenRequested)="listenRequested.emit()" (focusRequested)="focusRequested.emit()" />
    }
  `,
  styles: `
    :host {
      display: flex;
      align-items: center;
      justify-content: space-between;
      gap: 12px;
      box-sizing: border-box;
      margin: 0 -32px;
      padding: 16px 20px 0 32px;
    }

    .caption {
      display: flex;
      align-items: center;
      gap: 4px;
      margin: 0;
    }
  `,
})
export class EditorTop {
  readonly trail = input.required<string>();
  /** The tooltip that says what a branch is; empty while the part is read aloud, which draws the caption alone. */
  readonly help = input('');
  readonly actions = input(false);
  readonly canListen = input(false);
  readonly canScene = input(false);
  readonly busy = input(false);
  readonly listenRequested = output();
  readonly focusRequested = output();
  readonly sceneRequested = output();
  protected readonly copy = es.navigator;
}
