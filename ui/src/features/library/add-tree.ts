import { ChangeDetectionStrategy, Component, computed, inject, input, output } from '@angular/core';
import { KiButton, KiDialog, KiIcon, KiIconButton } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import { AddTreeStore } from '../../state/add-tree.store';
import { Waits } from '../../shared/waits';
import { FolderOffers } from './folder-offers';
import { OutsideFolder } from './outside-folder';

/** «Añadir árbol»: the folders of the space that are not in the library, or how a folder from somewhere else comes in (AnadirArbol, EstadosArbol). */
@Component({
  selector: 'vv-add-tree',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [FolderOffers, KiButton, KiDialog, KiIcon, KiIconButton, OutsideFolder, Waits],
  templateUrl: './add-tree.html',
  styleUrl: './add-tree.css',
})
export class AddTree {
  /** The folder of the author space. */
  readonly space = input.required<string>();
  readonly newTree = output();
  protected readonly adding = inject(AddTreeStore);
  protected readonly copy = es.library.add;
  protected readonly startNew = es.library.newTree;
  protected readonly none = computed(() => this.adding.offers()?.length === 0 && !this.adding.notice());
  protected readonly heading = computed(() => {
    const picked = this.adding.outside();
    return picked ? fill(this.copy.outside, { name: picked.offer.name, place: picked.place }) : this.copy.title;
  });

  protected begin(): void {
    this.adding.close();
    this.newTree.emit();
  }
}
