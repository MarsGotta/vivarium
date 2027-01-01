import { ChangeDetectionStrategy, Component, computed, inject } from '@angular/core';
import { es } from '../../../copy/es';
import { cutLine, sizeLine } from '../../../rules/team/memory';
import { MemoryStore } from '../../../state/team/memory.store';

/** What the last message sent: each piece that went, with its size, and the text of «dónde estás» as it was written. */
@Component({
  selector: 'vv-memory-last',
  changeDetection: ChangeDetectionStrategy.OnPush,
  templateUrl: './memory-last.html',
  styleUrl: './memory-section.css',
})
export class MemoryLast {
  private readonly store = inject(MemoryStore);
  protected readonly copy = es.memory;
  protected readonly last = computed(() => {
    const sent = this.store.context()?.last ?? null;
    return sent && { ...sent, pieces: sent.pieces.filter((piece) => piece.present) };
  });
  protected readonly size = sizeLine;
  protected readonly cut = cutLine;
}
