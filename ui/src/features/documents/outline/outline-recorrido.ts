import { ChangeDetectionStrategy, Component, ViewEncapsulation, input, output, signal } from '@angular/core';
import { es } from '../../../copy/es';
import type { OutlineView } from '../../../engine/bindings';
import { OutlineHead } from './outline-head';
import { OutlineLanes } from './outline-lanes';
import { OutlineRoute } from './outline-route';
import { OutlineRows } from './outline-rows';
import { OutlineStrip } from './outline-strip';
import { OutlineThreadForm } from './outline-thread-form';

/**
 * The Recorrido, as DocEscaleta draws it: the outline's head; the stations left to right with «Estás aquí», and under each,
 * aligned, its groups by point of view, who tells its eve, the threads and its units by state; then the open station unit by
 * unit.
 */
@Component({
  selector: 'vv-outline-recorrido',
  changeDetection: ChangeDetectionStrategy.OnPush,
  encapsulation: ViewEncapsulation.None,
  imports: [OutlineHead, OutlineRoute, OutlineRows, OutlineLanes, OutlineStrip, OutlineThreadForm],
  template: `
    <vv-outline-head [outline]="outline()" />
    <section class="de-card" [attr.aria-label]="label">
      <vv-outline-route [workId]="workId()" [outline]="outline()" (thread)="threading.set(true)" />
      <vv-outline-rows [workId]="workId()" [outline]="outline()" part="groups" />
      <vv-outline-rows [workId]="workId()" [outline]="outline()" part="eves" />
      <vv-outline-lanes [workId]="workId()" [outline]="outline()" />
      <vv-outline-rows [workId]="workId()" [outline]="outline()" part="units" />
      @if (threading()) {
        <vv-outline-thread-form [outline]="outline()" (closed)="threading.set(false)" />
      }
    </section>
    <vv-outline-strip [workId]="workId()" [outline]="outline()" (board)="board.emit()" />
  `,
  styleUrl: './outline-recorrido.css',
})
export class OutlineRecorrido {
  readonly workId = input.required<string>();
  readonly outline = input.required<OutlineView>();
  /** «Mover en el Tablero». */
  readonly board = output<void>();
  protected readonly label = es.outlineViews.recorridoLabel;
  protected readonly threading = signal(false);
}
