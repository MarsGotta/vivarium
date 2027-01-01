import { ChangeDetectionStrategy, Component, ViewEncapsulation, computed, inject, input } from '@angular/core';
import { KiIcon } from '@kimen/angular';
import { agree, es, fill } from '../../../copy/es';
import type { OutlineView } from '../../../engine/bindings';
import { agreeing } from '../../../rules/documents/outline-views';
import { OutlineViewsStore } from '../../../state/documents/outline-views.store';
import { NoticeColumn } from '../../base';
import { BoardDrag } from './board-drag';
import { OutlineColumn } from './outline-column';

/**
 * The Tablero, as DocEscaletaTablero draws it: what dragging does and «Ocultar publicadas», then one column per station. A
 * part that is not published is dragged to another place, or moved with ⌥↑ and ⌥↓ as in the navigator, and «Deshacer»
 * takes it back.
 */
@Component({
  selector: 'vv-outline-board',
  changeDetection: ChangeDetectionStrategy.OnPush,
  encapsulation: ViewEncapsulation.None,
  imports: [KiIcon, NoticeColumn, OutlineColumn],
  providers: [BoardDrag],
  template: `
    <div class="dt-main" vvNoticeColumn>
      <div class="dt-top">
        <h1 class="dt-title">{{ copy.tablero }}</h1>
        <span class="vv-meta dt-hint">{{ hint() }}</span>
        <span class="dt-controls">
          <button type="button" class="vv-chip dt-hide" [attr.aria-pressed]="views.hidePublished()" (click)="views.hidePublished.set(!views.hidePublished())"><ki-icon name="eye-off" aria-hidden="true" />{{ hideLabel() }}</button>
        </span>
      </div>
      <div class="dt-scroll">
        <div class="dt-board" [attr.aria-label]="copy.board" (dragend)="drag.end()">
          @for (station of outline().stations; track station.id) {
            @if (!views.hidePublished() || station.state !== 'published') {
              <vv-outline-column [outline]="outline()" [station]="station" [at]="$index" />
            }
          }
        </div>
      </div>
    </div>
  `,
  styleUrl: './outline-board.css',
})
export class OutlineBoard {
  readonly outline = input.required<OutlineView>();
  protected readonly copy = es.outlineViews;
  protected readonly views = inject(OutlineViewsStore);
  protected readonly drag = inject(BoardDrag);
  private readonly gender = computed(() => this.outline().unitType.gender);
  protected readonly hint = computed(() => agree(this.copy.boardHint, this.gender()));
  protected readonly hideLabel = computed(() => fill(this.copy.hide, { done: agreeing(this.outline().states[0] ?? '', this.gender(), true) }));
}
