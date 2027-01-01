import { ChangeDetectionStrategy, Component, computed, effect, inject, input, output } from '@angular/core';
import { KiButton, KiIcon } from '@kimen/angular';
import { es } from '../../../copy/es';
import { MemoryStore } from '../../../state/team/memory.store';
import { MemoryDocument } from './memory-document';
import { MemoryOverview } from './memory-overview';
import { MemoryReader } from './memory-reader';
import { MemoryTray } from './memory-tray';

/**
 * The memory panel, as MemoriaEquipo.dc.html draws it: what the editorial team receives before every message
 * (each piece with its size against its cap and where it comes from), what the last message sent, the
 * documents the author writes for the team and the memories she keeps. It opens from the chat and from Ajustes.
 */
@Component({
  selector: 'vv-memory-panel',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiIcon, MemoryDocument, MemoryOverview, MemoryReader, MemoryTray],
  templateUrl: './memory-panel.html',
  styleUrl: './memory-panel.css',
  host: { '[class.in-settings]': '!closable()' },
})
export class MemoryPanel {
  protected readonly store = inject(MemoryStore);
  protected readonly copy = es.memory;
  protected readonly trayCopy = es.tray;
  /** The open work; none in Ajustes, where only the author space's own layer is shown. */
  readonly work = input<string | null>(null);
  /** The turn the chat is on, so what the last message sent is read again after each one. */
  readonly turn = input<string | null>(null);
  /** Whether the panel has a way back to the chat. */
  readonly closable = input(false);
  readonly closed = output<void>();
  protected readonly space = computed(() => this.work() === null);

  constructor() {
    effect(() => this.store.use(this.work(), this.turn()));
  }
}
