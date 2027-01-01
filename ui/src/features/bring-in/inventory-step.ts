import { ChangeDetectionStrategy, Component, computed, inject } from '@angular/core';
import { KiButton, KiIcon } from '@kimen/angular';
import { es } from '../../copy/es';
import { fileCount } from '../../rules/bring-in/bring-in';
import { MigrationStore } from '../../state/bring-in/migration.store';

const ICONS = ['book-marked', 'file-text', 'audio-lines', 'circle-alert'] as const;

/** Step 1: what the folder holds, read with no AI. */
@Component({
  selector: 'vv-inventory-step',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiIcon],
  templateUrl: './inventory-step.html',
  styleUrl: './inventory-step.css',
})
export class InventoryStep {
  protected readonly store = inject(MigrationStore);
  protected readonly copy = es.bringIn;
  protected readonly rows = computed(() => {
    const inventory = this.store.view()?.inventory;
    if (!inventory) return [];
    const counts = [inventory.bible, inventory.manuscript, inventory.toneAndSkills, inventory.unrecognized.length];
    return this.copy.inventoryRows.map((label, at) => ({ label, icon: ICONS[at] ?? 'file-text', count: fileCount(counts[at] ?? 0) }));
  });
}
