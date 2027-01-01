import { ChangeDetectionStrategy, Component, inject, input, signal } from '@angular/core';
import { KiButton, KiIcon, KiInput } from '@kimen/angular';
import { es } from '../../copy/es';
import type { MigrationItem } from '../../engine/bindings';
import { hasLabel } from '../../rules/bring-in/bring-in';
import { shortDayYear } from '../../rules/dates';
import { MigrationStore } from '../../state/bring-in/migration.store';
import { KindField } from './kind-field';

/** One root or branch of the proposal: what it says, and the name, label, day and kind the author may correct. */
@Component({
  selector: 'vv-bring-in-item',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiIcon, KiInput, KindField],
  templateUrl: './item-card.html',
  styleUrl: './item-card.css',
})
export class ItemCard {
  private readonly store = inject(MigrationStore);
  protected readonly copy = es.bringIn;
  protected readonly shortDayYear = shortDayYear;
  readonly item = input.required<MigrationItem>();
  readonly icon = input.required<string>();
  protected readonly editing = signal(false);
  protected readonly name = signal('');
  protected readonly label = signal('');
  protected readonly day = signal('');

  protected fieldName(kind: keyof typeof es.bringIn.fields): string {
    return this.copy.fields[kind];
  }

  protected edit(): void {
    const item = this.item();
    this.name.set(item.name);
    this.label.set(item.fields.find((field) => field.kind === 'label')?.value ?? '');
    this.day.set(item.published ?? '');
    this.editing.set(true);
  }

  protected labeled(): boolean {
    return hasLabel(this.item());
  }

  protected async save(): Promise<void> {
    const item = this.item();
    const name = this.name().trim();
    if (name === '') return;
    const label = hasLabel(item) ? this.label().trim() : null;
    if (!(await this.store.correct(item.id, name, label))) return;
    if (item.dated && this.day().trim() !== (item.published ?? '') && !(await this.store.setPublished(item.id, this.day().trim()))) return;
    this.editing.set(false);
  }
}
