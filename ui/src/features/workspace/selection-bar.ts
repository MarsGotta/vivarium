import { ChangeDetectionStrategy, Component, input, output } from '@angular/core';
import { KiButton, KiIcon, KiIconButton } from '@kimen/angular';
import { es } from '../../copy/es';

/** What the bar over a selection offers; the editor says which of its actions work here. */
export interface SelectionBarState {
  readonly top: number;
  readonly left: number;
  readonly comment: boolean;
  readonly ask: boolean;
  readonly listen: boolean;
}

/** The bar that opens over selected text, as Revision.dc.html and SinIA.dc.html draw it. */
@Component({
  selector: 'vv-selection-bar',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiIcon, KiIconButton],
  template: `
    <div class="vv-pop bar" role="toolbar" [attr.aria-label]="comments.selection"
      [style.top.px]="point().top" [style.left.px]="point().left">
      <div class="row">
        <ki-icon-button variant="quaternary" size="sm" [label]="editor.bold" (pointerdown)="keep($event)" (click)="mark.emit('bold')">
          <ki-icon name="bold" />
        </ki-icon-button>
        <ki-icon-button variant="quaternary" size="sm" [label]="editor.italic" (pointerdown)="keep($event)" (click)="mark.emit('italic')">
          <ki-icon name="italic" />
        </ki-icon-button>
        <span class="divider" aria-hidden="true"></span>
        @if (point().comment) {
          <ki-button variant="quaternary" size="sm" (pointerdown)="keep($event)" (click)="commented.emit()">
            <ki-icon slot="start" name="message-square-plus" />{{ comments.comment }}
          </ki-button>
          <ki-button variant="quaternary" size="sm" [disabled]="!point().ask" (pointerdown)="keep($event)" (click)="asked.emit()">
            <ki-icon slot="start" name="message-circle-question" />{{ chat.ask }}
          </ki-button>
          <ki-button variant="quaternary" size="sm" (pointerdown)="keep($event)" (click)="voiced.emit()">
            <ki-icon slot="start" name="bookmark-check" />{{ voice.mark }}
          </ki-button>
        }
        @if (point().listen) {
          <ki-button variant="quaternary" size="sm" (pointerdown)="keep($event)" (click)="listened.emit()">
            <ki-icon slot="start" name="headphones" />{{ listen.selection }}
          </ki-button>
        }
      </div>
      @if (point().comment && !point().ask) {
        <span class="vv-meta hint">{{ editor.askNeedsAi }}</span>
      }
    </div>
  `,
  styles: `
    .bar {
      position: absolute;
      display: flex;
      flex-direction: column;
      gap: 4px;
      padding: var(--vv-s1);
      border-radius: var(--vv-review-toolbar-radius);
      z-index: 1;
    }

    .row {
      display: flex;
      align-items: center;
      gap: 2px;
    }

    .divider {
      flex: none;
      width: 1px;
      height: 18px;
      margin: 0 4px;
      background: var(--vv-line-2);
    }

    .hint {
      padding: 2px 8px 4px;
    }
  `,
})
export class SelectionBar {
  readonly point = input.required<SelectionBarState>();
  readonly mark = output<'bold' | 'italic'>();
  readonly commented = output();
  readonly asked = output();
  readonly voiced = output();
  readonly listened = output();
  protected readonly comments = es.comments;
  protected readonly editor = es.editor;
  protected readonly chat = es.chat;
  protected readonly voice = es.voice;
  protected readonly listen = es.listen;

  /** The selection stays where it is: the press never moves the focus out of the text. */
  protected keep(event: PointerEvent): void {
    event.preventDefault();
  }
}
