import { ChangeDetectionStrategy, Component, computed, inject, output } from '@angular/core';
import { KiButton, KiIcon } from '@kimen/angular';
import { es } from '../../copy/es';
import type { FolderOffer } from '../../engine/bindings';
import { folderLine, foundLine } from '../../rules/library';
import { AddTreeStore } from '../../state/add-tree.store';

const STEPS: Readonly<Record<string, number>> = { ArrowDown: 1, ArrowRight: 1, ArrowUp: -1, ArrowLeft: -1 };

/** The folders that are not in the library: what each holds and what can be done with it. One nobody knows how to import is seen and cannot be chosen (E80). */
@Component({
  selector: 'vv-folder-offers',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiIcon],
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
  /** The one folder of the group the Tab key stops at. */
  protected readonly stop = computed(() => this.adding.chosen() ?? this.adding.offers()?.[0]?.folder ?? null);

  /** The arrows go from one folder to the next that can be chosen, as in any group of options. */
  protected move(event: KeyboardEvent, from: FolderOffer): void {
    const step = STEPS[event.key];
    const can = (this.adding.offers() ?? []).filter((offer) => offer.can !== 'unknown');
    if (step === undefined || can.length === 0) return;
    event.preventDefault();
    const at = can.findIndex((offer) => offer.folder === from.folder);
    const next = can[(at + step + can.length) % can.length];
    if (!next || !(event.currentTarget instanceof HTMLElement)) return;
    this.adding.choose(next);
    const rows = event.currentTarget.parentElement?.querySelectorAll<HTMLElement>('[role="radio"]');
    rows?.[(this.adding.offers() ?? []).indexOf(next)]?.focus();
  }
}
