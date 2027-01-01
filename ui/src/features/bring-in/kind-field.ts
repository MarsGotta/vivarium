import { ChangeDetectionStrategy, Component, inject, input } from '@angular/core';
import { KiOption, KiSelect } from '@kimen/angular';
import { es } from '../../copy/es';
import type { BibleKind, MigrationItem } from '../../engine/bindings';
import { MigrationStore } from '../../state/bring-in/migration.store';

/** What a file of the bible, a section of a cast or a type of graph notes becomes: the author's to choose. */
@Component({
  selector: 'vv-bring-in-kind-field',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiOption, KiSelect],
  templateUrl: './kind-field.html',
  styleUrl: './kind-field.css',
})
export class KindField {
  private readonly store = inject(MigrationStore);
  protected readonly copy = es.bringIn;
  readonly item = input.required<MigrationItem>();

  protected name(kind: BibleKind): string {
    return this.copy.kinds[kind];
  }

  protected choose(kind: string): void {
    if (kind !== this.item().kind) void this.store.setKind(this.item().id, kind as BibleKind);
  }
}
