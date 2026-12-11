import { ChangeDetectionStrategy, Component, input, output } from '@angular/core';
import type { BranchMenuItem } from '../../rules/tree';

/** The menu a branch row opens, as MenusEscribir draws it: the entries, with a line between the groups. */
@Component({
  selector: 'vv-branch-menu',
  changeDetection: ChangeDetectionStrategy.OnPush,
  templateUrl: './branch-menu.html',
  styleUrl: './branch-menu.css',
})
export class BranchMenu {
  readonly label = input.required<string>();
  readonly left = input.required<number>();
  readonly top = input.required<number>();
  readonly items = input.required<readonly BranchMenuItem[]>();
  readonly chosen = output<BranchMenuItem>();
}
