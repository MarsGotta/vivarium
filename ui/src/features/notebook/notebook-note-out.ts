import { ChangeDetectionStrategy, Component, computed, input, output, signal } from '@angular/core';
import { KiButton } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { NotebookEntry } from '../../engine/bindings';
import { NoteRemoval } from './note-removal';
import { titleOf } from '../../rules/notebook/entries';

/** «Quitar» at the foot of an open loose note, which asks first. No other kind of entry goes: a decision is retired instead. */
@Component({
  selector: 'vv-notebook-note-out',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, NoteRemoval],
  template: `
    @if (entry().kind === 'note') {
      <ki-button variant="quaternary" size="sm" [attr.aria-label]="label()" (click)="removing.set(entry())">{{ copy.noteRemove }}</ki-button>
      <vv-note-removal [note]="removing()" [workId]="workId()" (kept)="removing.set(null)" (removed)="removed.emit()" />
    }
  `,
})
export class NotebookNoteOut {
  readonly entry = input.required<NotebookEntry>();
  readonly workId = input.required<string | null>();
  readonly removed = output<void>();
  protected readonly copy = es.whoKnows;
  protected readonly removing = signal<NotebookEntry | null>(null);
  protected readonly label = computed(() => fill(this.copy.noteRemoveLabel, { title: titleOf(this.entry()) }));
}
