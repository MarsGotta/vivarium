import { ChangeDetectionStrategy, Component, computed, inject, input } from '@angular/core';
import { KiButton } from '@kimen/angular';
import { es } from '../../../copy/es';
import type { Piece } from '../../../engine/bindings';
import { cutLine, editable, sizeLine, visiblePieces } from '../../../rules/team/memory';
import { MemoryStore } from '../../../state/team/memory.store';

/** The pieces the team receives in every message, each with its size against its cap, where it comes from and, when it has one, the button that edits it. */
@Component({
  selector: 'vv-memory-pieces',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton],
  templateUrl: './memory-pieces.html',
  styleUrl: './memory-section.css',
})
export class MemoryPieces {
  private readonly store = inject(MemoryStore);
  protected readonly copy = es.memory;
  readonly space = input(false);
  protected readonly pieces = computed(() => visiblePieces(this.store.context()?.pieces ?? [], this.space()));
  protected readonly size = sizeLine;
  protected readonly cut = cutLine;

  protected documentOf(piece: Piece) {
    return editable(piece);
  }

  protected edit(document: 'identity' | 'author' | 'work'): void {
    void this.store.edit(document);
  }
}
