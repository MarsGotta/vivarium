import { ChangeDetectionStrategy, Component, computed, inject, input } from '@angular/core';
import { KiBadge } from '@kimen/angular';
import { es, fill } from '../../../copy/es';
import type { OutlineRow } from '../../../engine/bindings';
import { type OutlineColumns, wordsText } from '../../../rules/documents/outline';
import { WorkStore } from '../../../state/writing/work.store';
import { rowStatusText } from './outline-words';

const INDENT = 18;
const BASE = 8;

/** One branch of a section, compact: its title, its type, its status with its day, who tells it and how long it is. */
@Component({
  selector: 'vv-outline-row',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiBadge],
  templateUrl: './outline-row.html',
  styleUrl: './outline-row.css',
})
export class OutlineRowView {
  private readonly store = inject(WorkStore);
  protected readonly copy = es.outline;
  readonly row = input.required<OutlineRow>();
  readonly columns = input.required<OutlineColumns>();
  protected readonly indent = computed(() => BASE + this.row().depth * INDENT);
  protected readonly status = computed(() => rowStatusText(this.row()));
  protected readonly words = computed(() => {
    const words = this.row().words;
    return words === null ? null : fill(this.copy.words, { words: wordsText(words) });
  });

  protected open(): void {
    void this.store.openBranch(this.row().id);
  }
}
