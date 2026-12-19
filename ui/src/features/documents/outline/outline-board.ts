import { ChangeDetectionStrategy, Component, ViewEncapsulation, computed, inject, input, output } from '@angular/core';
import { KiButton, KiDialog, KiIcon, KiIconButton, KiTooltip } from '@kimen/angular';
import { agree, es, fill } from '../../../copy/es';
import type { OutlineView } from '../../../engine/bindings';
import { agreeing, documentName } from '../../../rules/outline-views';
import { OutlineViewsStore } from '../../../state/outline-views.store';
import { WorkStore } from '../../../state/work.store';
import { BoardDrag } from './board-drag';
import { OutlineColumn } from './outline-column';

/**
 * The Tablero, as DocEscaletaTablero draws it: the outline's name with what dragging does, «Color por: Punto de vista | Hilo»
 * and «Ocultar publicadas», then one column per station. A part is dragged to another place, or moved with ⌥↑ and ⌥↓ as in
 * the navigator; before it lands Vivarium says when the move breaks the story's chronology, and the author confirms or
 * cancels. «Ver el recorrido» goes back to the Recorrido.
 */
@Component({
  selector: 'vv-outline-board',
  changeDetection: ChangeDetectionStrategy.OnPush,
  encapsulation: ViewEncapsulation.None,
  imports: [KiButton, KiDialog, KiIcon, KiIconButton, KiTooltip, OutlineColumn],
  providers: [BoardDrag],
  template: `
    <div class="dt-main">
      <div class="dt-top">
        <h1 class="dt-title">{{ name() }}</h1>
        <span class="vv-meta dt-hint">{{ hint() }}</span>
        <span class="dt-controls">
          <ki-tooltip [label]="copy.openRecorrido" placement="bottom">
            <ki-icon-button class="dt-recorrido" variant="quaternary" size="xs" [label]="copy.openRecorrido" (click)="recorrido.emit()"><ki-icon name="route" /></ki-icon-button>
          </ki-tooltip>
          <span class="vv-meta">{{ copy.colourBy }}</span>
          <div class="vv-seg dt-colour" role="group" [attr.aria-label]="copy.colourLabel">
            <button type="button" [attr.aria-pressed]="views.colour() === 'pov'" (click)="views.colour.set('pov')">{{ copy.colourPov }}</button>
            <button type="button" [attr.aria-pressed]="views.colour() === 'line'" (click)="views.colour.set('line')">{{ copy.colourLine }}</button>
          </div>
          <button type="button" class="vv-chip dt-hide" [attr.aria-pressed]="views.hidePublished()" (click)="views.hidePublished.set(!views.hidePublished())"><ki-icon name="eye-off" aria-hidden="true" />{{ hideLabel() }}</button>
        </span>
      </div>
      @if (drag.failed()) {
        <p class="vv-meta dt-failed" role="status">{{ copy.moveFailed }}</p>
      }
      <div class="dt-scroll">
        <div class="dt-board" [attr.aria-label]="copy.board" (dragend)="drag.end()">
          @for (station of outline().stations; track station.id) {
            <vv-outline-column [workId]="workId()" [outline]="outline()" [station]="station" [at]="$index" />
          }
        </div>
      </div>
    </div>
    @if (drag.asking(); as ask) {
      <ki-dialog class="dt-ask" open [heading]="copy.breaksHeading" (ki-close)="drag.cancel()">
        <p class="dt-ask-text">{{ ask.message }}</p>
        <p class="vv-meta dt-ask-question">{{ askLabel() }}</p>
        <ki-button slot="footer" class="dt-cancel" variant="quaternary" size="sm" (click)="drag.cancel()">{{ copy.cancel }}</ki-button>
        <ki-button slot="footer" class="dt-confirm" variant="primary" size="sm" (click)="drag.confirm()">{{ confirmLabel() }}</ki-button>
      </ki-dialog>
    }
  `,
  styleUrl: './outline-board.css',
})
export class OutlineBoard {
  readonly workId = input.required<string>();
  readonly outline = input.required<OutlineView>();
  /** «Ver el recorrido». */
  readonly recorrido = output<void>();
  protected readonly copy = es.outlineViews;
  protected readonly views = inject(OutlineViewsStore);
  protected readonly drag = inject(BoardDrag);
  private readonly work = inject(WorkStore);
  protected readonly name = computed(() => documentName(this.work.work()?.documents, 'outline'));
  private readonly gender = computed(() => this.outline().unitType.gender);
  protected readonly hint = computed(() => fill(agree(this.copy.boardHint, this.gender()), { noun: this.outline().unitType.noun }));
  protected readonly hideLabel = computed(() => fill(this.copy.hide, { done: agreeing(this.outline().states[0] ?? '', this.gender(), true) }));
  protected readonly confirmLabel = computed(() => agree(this.copy.moveAnyway, this.gender()));
  protected readonly askLabel = computed(() => agree(this.copy.breaksAsk, this.gender()));
}
