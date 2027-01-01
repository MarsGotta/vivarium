import { ChangeDetectionStrategy, Component, computed, inject } from '@angular/core';
import { KiButton } from '@kimen/angular';
import { es } from '../../../copy/es';
import { MemoryStore } from '../../../state/team/memory.store';
import { Markdown } from '../../../shared/markdown';
import { Waits } from '../../../shared/waits';

/** One memory, as the file holds it, with the only way to delete it: the author's own. */
@Component({
  selector: 'vv-memory-reader',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, Markdown, Waits],
  templateUrl: './memory-reader.html',
  styleUrl: './memory-reader.css',
})
export class MemoryReader {
  protected readonly store = inject(MemoryStore);
  protected readonly copy = es.memory;
  protected readonly memory = computed(() => {
    const view = this.store.view();
    return view.kind === 'memory' ? view : null;
  });
}
