import { ChangeDetectionStrategy, Component, computed, inject } from '@angular/core';
import { KiButton, KiTextarea } from '@kimen/angular';
import { es, fill } from '../../../copy/es';
import { characters } from '../../../rules/team/memory';
import { MemoryStore } from '../../../state/team/memory.store';
import { Waits } from '../../../shared/waits';

/** One of the author's documents for the team, as plain text: she writes it, and Vivarium keeps it as a file of her folder. */
@Component({
  selector: 'vv-memory-document',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiTextarea, Waits],
  templateUrl: './memory-document.html',
  styleUrl: './memory-document.css',
})
export class MemoryDocument {
  protected readonly store = inject(MemoryStore);
  protected readonly copy = es.memory;
  protected readonly edit = computed(() => {
    const view = this.store.view();
    return view.kind === 'edit' ? view : null;
  });
  protected readonly name = computed(() => this.copy.editHeading[this.edit()?.view.document ?? 'identity']);
  protected readonly cap = computed(() => {
    const id = this.edit()?.view.document;
    const piece = this.store.context()?.pieces.find((candidate) => candidate.id === id);
    return fill(this.copy.capNote, { cap: characters(piece?.cap ?? 0) });
  });
  protected readonly label = computed(() => fill(this.copy.editLabel, { name: this.name() }));
  protected readonly restorable = computed(() => this.edit()?.view.document === 'identity' && this.edit()?.view.origin !== 'app');
}
