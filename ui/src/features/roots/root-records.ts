import { ChangeDetectionStrategy, Component, computed, inject, input } from '@angular/core';
import { es, fill } from '../../copy/es';
import type { RootCell, RootValue } from '../../engine/bindings';
import { RootStore } from '../../state/root.store';
import { RootRecordEditor } from './root-record-editor';

/** The word the format writes for «known from the start» in a list of who knows a thing. */
const FROM_THE_START = 'always';

@Component({
  selector: 'vv-root-records',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [RootRecordEditor],
  templateUrl: './root-records.html',
  styleUrl: './root-fields.css',
})
export class RootRecords {
  protected readonly roots = inject(RootStore);
  protected readonly rootId = computed(() => this.roots.view()?.summary.id);
  readonly field = input.required<RootValue>();
  protected readonly editing = computed(() => {
    const target = this.roots.recordTarget();
    return target && target.key === this.field().field.key ? [target] : [];
  });

  protected editLabel(value: string): string {
    return fill(es.roots.editRecord, { value });
  }

  /** What a cell says: the word a list gives for «from the start» is said in Spanish, never shown as it is written. */
  protected cellLabel(cell: RootCell): string {
    return cell.value === FROM_THE_START ? es.roots.fromTheStart : cell.label;
  }

  protected canEdit(record: RootCell[]): boolean {
    return record.some((cell) => cell.editable);
  }
}
