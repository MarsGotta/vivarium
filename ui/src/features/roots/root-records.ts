import { ChangeDetectionStrategy, Component, computed, inject, input } from '@angular/core';
import { es, fill } from '../../copy/es';
import type { RootCell, RootValue } from '../../engine/bindings';
import { RootStore } from '../../state/root.store';
import { RootRecordEditor } from './root-record-editor';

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

  protected canEdit(record: RootCell[]): boolean {
    return record.some((cell) => cell.editable);
  }
}
