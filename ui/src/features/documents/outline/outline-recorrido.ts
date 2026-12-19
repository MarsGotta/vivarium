import { ChangeDetectionStrategy, Component, ViewEncapsulation, input, output } from '@angular/core';
import { es } from '../../../copy/es';
import type { OutlineView } from '../../../engine/bindings';
import { OutlineHead } from './outline-head';
import { OutlineLanes } from './outline-lanes';
import { OutlineRoute } from './outline-route';
import { OutlineRows } from './outline-rows';
import { OutlineStrip } from './outline-strip';

/**
 * The Recorrido, as DocEscaleta draws it: the outline's head (its name, the work's title, the work in one sentence, how many
 * stations, groups and units it has, how many are published and the story's days); the stations left to right with «Estás
 * aquí», and under each, aligned, its groups by point of view, who tells its eve, the lines the author draws and its units by
 * state; then the open station unit by unit, the outline's reading rules folded and «Abrir en el tablero».
 */
@Component({
  selector: 'vv-outline-recorrido',
  changeDetection: ChangeDetectionStrategy.OnPush,
  encapsulation: ViewEncapsulation.None,
  imports: [OutlineHead, OutlineRoute, OutlineRows, OutlineLanes, OutlineStrip],
  template: `
    <vv-outline-head [outline]="outline()" />
    <section class="de-card" [attr.aria-label]="label">
      <vv-outline-route [workId]="workId()" [outline]="outline()" />
      @if (outline().stations.length) {
        <vv-outline-rows [outline]="outline()" part="groups" />
        <vv-outline-rows [outline]="outline()" part="eves" />
        <vv-outline-lanes [workId]="workId()" [outline]="outline()" />
        <vv-outline-rows [outline]="outline()" part="units" />
      }
    </section>
    <vv-outline-strip [workId]="workId()" [outline]="outline()" (board)="board.emit()" />
  `,
  styleUrl: './outline-recorrido.css',
})
export class OutlineRecorrido {
  readonly workId = input.required<string>();
  readonly outline = input.required<OutlineView>();
  /** «Abrir en el tablero». */
  readonly board = output<void>();
  protected readonly label = es.outlineViews.recorridoLabel;
}
