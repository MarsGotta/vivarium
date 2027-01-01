import { ChangeDetectionStrategy, Component, input, output } from '@angular/core';
import { KiIcon } from '@kimen/angular';
import { es } from '../../copy/es';
import type { RootContext } from '../../engine/bindings';

/** The three ways a root goes to the team, as radio items of its menu (EstadosContextoRaiz.dc.html). */
@Component({
  selector: 'vv-root-context-items',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiIcon],
  templateUrl: './root-context-items.html',
  // Its rows are rows of the menu: they fill it, and their notes end on one edge.
  styles: ':host { display: contents; }',
})
export class RootContextItems {
  protected readonly copy = es.rootContext;
  protected readonly contexts: readonly RootContext[] = ['always', 'detected', 'never'];
  readonly current = input.required<RootContext>();
  readonly chosen = output<RootContext>();
}
