import { ChangeDetectionStrategy, Component, input, output } from '@angular/core';
import { discoveries as copy } from '../../copy/discoveries';

/** What a right click on a moment that waits offers. */
@Component({
  selector: 'vv-discovery-menu',
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: `
    <div class="menu" role="menu" tabindex="-1" [style.left.px]="x()" [style.top.px]="y()" (keydown.escape)="dismissed.emit()">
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
  readonly chosen = output<'open' | 'root' | 'remove'>();
  readonly dismissed = output<void>();
  protected readonly copy = copy;
}
