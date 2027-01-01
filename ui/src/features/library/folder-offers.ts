import { ChangeDetectionStrategy, Component, computed, inject, output } from '@angular/core';
import { KiButton, KiIcon } from '@kimen/angular';
import { es } from '../../copy/es';
import type { FolderOffer } from '../../engine/bindings';
import { folderLine, foundLine } from '../../rules/library/library';
import { AddTreeStore } from '../../state/bring-in/add-tree.store';
import { OneStop } from '../../shared/one-stop';

/** The folders that are not in the library: what each holds and what can be done with it. One nobody knows how to import is seen and cannot be chosen (E80). */
@Component({
  selector: 'vv-folder-offers',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiIcon, OneStop],
  templateUrl: './folder-offers.html',
  styleUrl: './folder-offers.css',
})
export class FolderOffers {
  readonly newTree = output();
  protected readonly adding = inject(AddTreeStore);
  protected readonly copy = es.library.add;
  protected readonly startNew = es.library.newTree;
  protected readonly holds = (offer: FolderOffer) => folderLine(offer.holds);
  protected readonly found = computed(() => foundLine(this.adding.offers()?.length ?? 0));
  protected readonly note = computed(() => this.copy.note[this.adding.offer()?.can ?? 'unknown']);
}
