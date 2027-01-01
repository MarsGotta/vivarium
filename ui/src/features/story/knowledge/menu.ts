import { ChangeDetectionStrategy, Component, input, output } from '@angular/core';
import { discoveries as copy } from '../../../copy/discoveries';
import { MenuKeys } from '../../../shared/menu-keys';

/** What a right click on a moment that waits offers. */
@Component({
  selector: 'vv-discovery-menu',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [MenuKeys],
  template: `
    <div class="menu" role="menu" tabindex="-1" vvMenu [vvMenuBack]="row()" (vvDismissed)="dismissed.emit()" [style.left.px]="x()" [style.top.px]="y()">
      <button type="button" role="menuitem" class="vv-mi" (click)="chosen.emit('open')">{{ copy.chooseMenu }} <kbd>↵</kbd></button>
      <button type="button" role="menuitem" class="vv-mi" (click)="chosen.emit('root')">{{ copy.openRoot }} <kbd>⌘↵</kbd></button>
      <button type="button" role="menuitem" class="vv-mi" (click)="chosen.emit('remove')">{{ remove() }}</button>
    </div>
    <div class="veil" (click)="dismissed.emit()" aria-hidden="true"></div>
  `,
  styleUrl: './moments.css',
})
export class DiscoveryMenu {
  readonly x = input.required<number>();
  readonly y = input.required<number>();
  readonly remove = input.required<string>();
  /** The moment it was asked of. */
  readonly row = input.required<HTMLElement>();
  readonly chosen = output<'open' | 'root' | 'remove'>();
  readonly dismissed = output<void>();
  protected readonly copy = copy;
}
