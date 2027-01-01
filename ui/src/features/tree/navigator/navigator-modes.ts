import { ChangeDetectionStrategy, Component, input, output } from '@angular/core';
import { es } from '../../../copy/es';
import type { LateralMode } from './navigator-places';
import { Segments, type Segment } from '../../../shared/segments';

/** The three tabs of the lateral, as PropLateral draws them: macOS's segmented control, the chosen one raised. */
@Component({
  selector: 'vv-navigator-modes',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [Segments],
  template: `
    <vv-segments [segments]="modes" [value]="mode()" [label]="copy.modesLabel" (chosen)="chosen.emit($event)" />
  `,
  styles: ':host { display: block; flex: none; padding: 8px 10px; }',
})
export class NavigatorModes {
  readonly mode = input.required<LateralMode>();
  readonly chosen = output<LateralMode>();
  protected readonly copy = es.navigator;
  protected readonly modes: readonly Segment<LateralMode>[] = [
    { value: 'ramas', label: es.navigator.tab },
    { value: 'raices', label: es.roots.tab },
    { value: 'cuaderno', label: es.notebook.name },
  ];
}
