import { ChangeDetectionStrategy, Component, inject, signal } from '@angular/core';
import { KiAlert, KiButton, KiDiff, KiStatus } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { ConflictChoice, ConflictTexts, MigrationConflict } from '../../engine/bindings';
import { MigrationStore } from '../../state/bring-in/migration.store';

/**
 * What the author decides before the conversion: what happens to a file that cannot be read, and what
 * happens to a file that is already in the tree with other bytes than the bible brings.
 */
@Component({
  selector: 'vv-bring-in-decisions',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiAlert, KiButton, KiDiff, KiStatus],
  templateUrl: './decisions.html',
  styleUrl: './decisions.css',
})
export class BringInDecisions {
  protected readonly store = inject(MigrationStore);
  protected readonly copy = es.bringIn;
  /** The two versions of the file shown side by side, by its path. */
  protected readonly shown = signal<{ path: string; texts: ConflictTexts } | null>(null);

  protected title(conflict: MigrationConflict): string {
    return fill(this.copy.conflict.title[conflict.kind], { name: conflict.name });
  }

  protected chosen(choice: ConflictChoice): string {
    return choice === 'keep' ? this.copy.conflict.kept : this.copy.conflict.used;
  }

  protected async toggle(conflict: MigrationConflict): Promise<void> {
    if (this.shown()?.path === conflict.path) {
      this.shown.set(null);
      return;
    }
    const texts = await this.store.conflictTexts(conflict.path);
    this.shown.set(texts ? { path: conflict.path, texts } : null);
  }
}
