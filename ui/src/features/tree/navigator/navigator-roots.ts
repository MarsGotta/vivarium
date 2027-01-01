import { ChangeDetectionStrategy, Component, output, viewChild } from '@angular/core';
import { RootNavigator } from '../../roots';

/** The tab Raíces of the lateral, as PropLateral draws it: the search of the roots and the roots by type, the source of the truth. */
@Component({
  selector: 'vv-navigator-roots',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [RootNavigator],
  templateUrl: './navigator-roots.html',
  styleUrl: './navigator-mode.css',
})
export class NavigatorRoots {
  /** A place the lateral opened, so that any view standing in the centre gives way to it. */
  readonly opened = output<void>();

  private readonly list = viewChild(RootNavigator);

  /** Opens the menu of new roots from outside, as «Nueva raíz…» of the macOS menu asks. */
  openAddMenu(): void {
    this.list()?.openAddMenu();
  }
}
