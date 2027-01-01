import { ChangeDetectionStrategy, Component, input, output } from '@angular/core';
import type { BranchMenuItem } from '../../../rules/tree/tree';
import { MenuKeys } from '../../../shared/menu-keys';

/** The menu a branch row opens, as MenusEscribir draws it: the entries, with a line between the groups. */
@Component({
  selector: 'vv-branch-menu',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [MenuKeys],
  templateUrl: './branch-menu.html',
  styleUrl: './branch-menu.css',
})
export class BranchMenu {
  readonly label = input.required<string>();
  readonly left = input.required<number>();
  readonly top = input.required<number>();
  readonly items = input.required<readonly BranchMenuItem[]>();
  /** The row it was asked of. */
  readonly row = input.required<HTMLElement>();
  readonly chosen = output<BranchMenuItem>();
  readonly dismissed = output<void>();
}
