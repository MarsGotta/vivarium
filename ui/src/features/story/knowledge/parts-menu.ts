import { ChangeDetectionStrategy, Component, input, output } from '@angular/core';
import { discoveries as copy } from '../../../copy/discoveries';
import { MenuKeys } from '../../../shared/menu-keys';

export interface PartChoice {
  readonly part: number;
  readonly label: string;
}

/** The parts a dropped moment could fall in, when there are several (board «Arrastrarlo en Recorrido»). */
@Component({
  selector: 'vv-discovery-parts',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [MenuKeys],
  template: `
    <div class="menu parts" role="menu" tabindex="-1" vvMenu (vvDismissed)="dismissed.emit()" [attr.aria-label]="title() || copy.whichPart"
      [style.left.px]="x()" [style.top.px]="y()">
      @if (title()) {<span class="heading">{{ title() }}</span>}
      @for (choice of parts(); track choice.part) {
        <button type="button" role="menuitem" class="vv-mi" (click)="chosen.emit(choice.part)">{{ choice.label }}</button>
      }
    </div>
    <div class="veil" (click)="dismissed.emit()" aria-hidden="true"></div>
  `,
  styleUrl: './moments.css',
})
export class DiscoveryParts {
  readonly x = input.required<number>();
  readonly y = input.required<number>();
  readonly title = input('');
  readonly parts = input.required<readonly PartChoice[]>();
  readonly chosen = output<number>();
  readonly dismissed = output<void>();
  protected readonly copy = copy;
}
