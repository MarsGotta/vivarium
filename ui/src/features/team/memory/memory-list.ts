import { ChangeDetectionStrategy, Component, computed, inject, input } from '@angular/core';
import { KiButton } from '@kimen/angular';
import { es } from '../../../copy/es';
import type { MemoryEntry } from '../../../engine/bindings';
import { visibleMemories } from '../../../rules/team/memory';
import { MemoryStore } from '../../../state/team/memory.store';

/** The memories the author keeps, one line each, with the way to open one. */
@Component({
  selector: 'vv-memory-list',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton],
  templateUrl: './memory-list.html',
  styleUrl: './memory-section.css',
})
export class MemoryList {
  private readonly store = inject(MemoryStore);
  protected readonly copy = es.memory;
  readonly space = input(false);
  protected readonly memories = computed(() => visibleMemories(this.store.context()?.memories ?? [], this.space()));

  protected kindOf(memory: MemoryEntry): string {
    return memory.kind ? ` · ${this.copy.kinds[memory.kind]}` : '';
  }

  protected open(memory: MemoryEntry): void {
    void this.store.open(memory.layer, memory.slug);
  }
}
