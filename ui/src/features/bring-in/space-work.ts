import { ChangeDetectionStrategy, Component, inject, input } from '@angular/core';
import { KiIcon, KiInput, KiOption, KiSelect, KiSwitch } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { KitOption, PlannedWork } from '../../engine/bindings';
import { fileCount } from '../../rules/bring-in/bring-in';
import { MigrationStore } from '../../state/bring-in/migration.store';

/** One work of the plan of the space: its name, its kit, how many files it holds and whether it is brought in. */
@Component({
  selector: 'vv-space-work',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiIcon, KiInput, KiOption, KiSelect, KiSwitch],
  templateUrl: './space-work.html',
  styleUrl: './space-work.css',
  host: { role: 'row', class: 'work', '[class.out]': '!work().included' },
})
export class SpaceWork {
  private readonly store = inject(MigrationStore);
  protected readonly copy = es.bringIn.space;
  readonly work = input.required<PlannedWork>();
  readonly kits = input.required<readonly KitOption[]>();

  protected count(): string {
    return this.work().how === 'novel' ? '' : fileCount(this.work().files);
  }

  protected label(template: string): string {
    return fill(template, { name: this.work().title });
  }

  protected from(): string {
    return fill(this.copy.from, { source: this.work().source });
  }

  protected rename(input: { value: string }): void {
    const title = input.value.trim();
    if (title !== this.work().title) void this.store.setWorkTitle(this.work().source, title);
  }

  protected chooseKit(kit: string): void {
    const work = this.work();
    if (kit !== work.kit || work.kitBy === 'asked') void this.store.setWorkKit(work.source, kit);
  }

  protected toggle(event: Event): void {
    void this.store.setWorkIncluded(this.work().source, (event.currentTarget as HTMLInputElement).checked);
  }
}
