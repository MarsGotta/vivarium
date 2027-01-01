import { ChangeDetectionStrategy, Component, DestroyRef, ElementRef, afterNextRender, afterRenderEffect, inject, input, output, viewChild } from '@angular/core';
import { KiButton, KiIcon, KiIconButton } from '@kimen/angular';
import { addToRoot } from '../copy/add-to-root';
import { es } from '../copy/es';
import { type SelectionPlace, barPlace } from '../rules/writing/selection-bar';

/** What the bar over a selection offers; the editor says which of its actions work here. */
export interface SelectionBarState extends SelectionPlace {
  /** The words are out of sight, over or under the text's area. */
  readonly away: boolean;
  readonly comment: boolean;
  readonly ask: boolean;
  readonly listen: boolean;
  /** Over the words of a note: its bar is Negrita, Cursiva, Añadir a una raíz and Preguntar a la IA, with no drawings and no line. */
  readonly note?: boolean;
}

/**
 * The bar that opens over selected text, as Revision.dc.html and SinIA.dc.html draw it. It stands over the whole window, always
 * whole and on one line, whatever the width of the text and of the columns beside it.
 */
@Component({
  selector: 'vv-selection-bar',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiIcon, KiIconButton],
  template: `
    <div #bar class="vv-pop bar" popover="manual" role="toolbar" [attr.aria-label]="comments.selection">
      <div class="row">
        <ki-icon-button variant="quaternary" size="sm" [label]="editor.bold" (pointerdown)="keep($event)" (click)="mark.emit('bold')">
          <ki-icon name="bold" />
        </ki-icon-button>
        <ki-icon-button variant="quaternary" size="sm" [label]="editor.italic" (pointerdown)="keep($event)" (click)="mark.emit('italic')">
          <ki-icon name="italic" />
        </ki-icon-button>
        @if (!point().note) { <span class="divider" aria-hidden="true"></span> }
        @if (point().comment) {
          <ki-button variant="quaternary" size="sm" (pointerdown)="keep($event)" (click)="commented.emit()">
            <ki-icon slot="start" name="message-square-plus" />{{ comments.comment }}
          </ki-button>
        }
        <ki-button variant="quaternary" size="sm" (pointerdown)="keep($event)" (click)="kept.emit()">
          @if (!point().note) { <ki-icon slot="start" name="network" /> }{{ roots.title }}
        </ki-button>
        @if (point().comment || point().note) {
          <ki-button variant="quaternary" size="sm" [disabled]="!point().ask" (pointerdown)="keep($event)" (click)="asked.emit()">
            @if (!point().note) { <ki-icon slot="start" name="message-circle-question" /> }{{ chat.ask }}
          </ki-button>
        }
        @if (point().listen) {
          <ki-button variant="quaternary" size="sm" (pointerdown)="keep($event)" (click)="listened.emit()">
            <ki-icon slot="start" name="headphones" />{{ listen.selection }}
          </ki-button>
        }
        @if (point().comment) {
          <ki-button variant="quaternary" size="sm" (pointerdown)="keep($event)" (click)="voiced.emit()">
            <ki-icon slot="start" name="bookmark-check" />{{ voice.mark }}
          </ki-button>
        }
      </div>
      @if ((point().comment || point().note) && !point().ask) {
        <span class="vv-meta hint">{{ editor.askNeedsAi }}</span>
      }
    </div>
  `,
  styles: `
    .bar {
      position: fixed;
      inset: auto;
      margin: 0;
      border: 0;
      color: var(--vv-ink);
      overflow: visible;
      width: max-content;
      max-width: calc(100vw - 16px);
      flex-direction: column;
      gap: 4px;
      padding: var(--vv-s1);
      border-radius: var(--vv-review-toolbar-radius);
    }

    .bar:popover-open {
      display: flex;
    }

    /* A question covers the window: the bar is under it. */
    :host-context([inert]) .bar {
      display: none;
    }

    .row {
      display: flex;
      align-items: center;
      gap: 2px;
    }

    .row ki-button {
      white-space: nowrap;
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
  private readonly bar = viewChild.required<ElementRef<HTMLElement>>('bar');
  readonly mark = output<'bold' | 'italic'>();
  readonly commented = output();
  readonly kept = output();
  readonly asked = output();
  readonly voiced = output();
  readonly listened = output();
  protected readonly comments = es.comments;
  protected readonly editor = es.editor;
  protected readonly chat = es.chat;
  protected readonly voice = es.voice;
  protected readonly listen = es.listen;
  protected readonly roots = addToRoot;

  constructor() {
    afterRenderEffect(() => this.place(this.point()));
    // Its buttons take their size after it opens, and their number changes with what is selected.
    const observer = new ResizeObserver(() => this.place(this.point()));
    afterNextRender(() => observer.observe(this.bar().nativeElement));
    inject(DestroyRef).onDestroy(() => observer.disconnect());
  }

  private place(point: SelectionBarState): void {
    const bar = this.bar().nativeElement;
    if (!bar.matches(':popover-open')) bar.showPopover();
    const { top, left } = barPlace(point, { width: bar.offsetWidth, height: bar.offsetHeight }, { width: innerWidth, height: innerHeight });
    bar.style.top = `${top}px`;
    bar.style.left = `${left}px`;
  }

  /** The selection stays where it is: the press never moves the focus out of the text. */
  protected keep(event: PointerEvent): void {
    event.preventDefault();
  }
}
