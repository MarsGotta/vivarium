import { ChangeDetectionStrategy, Component, input, output } from '@angular/core';
import { es } from '../../copy/es';
import type { LateralMode } from './navigator-places';

/** The control of the three modes of the lateral, as PropLateral draws it: macOS's segmented control, the chosen one raised. */
@Component({
  selector: 'vv-navigator-modes',
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: `
    <div class="vv-seg" role="tablist" [attr.aria-label]="copy.modesLabel">
      @for (item of modes; track item.id) {
        <button type="button" role="tab" [attr.data-mode]="item.id" [attr.aria-selected]="mode() === item.id" (click)="chosen.emit(item.id)">{{ item.label }}</button>
      }
    </div>
  `,
  styles: ':host { display: block; flex: none; padding: 12px 10px 10px; }',
})
export class NavigatorModes {
  readonly mode = input.required<LateralMode>();
  readonly chosen = output<LateralMode>();
  protected readonly copy = es.navigator;
  protected readonly modes: readonly { readonly id: LateralMode; readonly label: string }[] = [
    { id: 'ramas', label: es.navigator.tab },
    { id: 'raices', label: es.roots.tab },
    { id: 'cuaderno', label: es.notebook.name },
  ];
}
