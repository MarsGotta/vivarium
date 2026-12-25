import { ChangeDetectionStrategy, Component, computed, inject, input, output, signal } from '@angular/core';
import { KiButton } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { NotebookEntry } from '../../engine/bindings';
import { WorkStore } from '../../state/work.store';
import { KnowledgeFilters } from './knowledge-filters';
import { NoteRemoval } from '../../shared/note-removal';

/**
 * «Notas de antes» of Quién sabe qué: the old notes of the notebook about who knows what, each with who it is about and until when
 * (read from its file), filtered by those fields, and each able to be taken out: its file goes through the engine and a copy stays in
 * the versions.
 */
@Component({
  selector: 'vv-knowledge-notes',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KnowledgeFilters, NoteRemoval],
  templateUrl: './knowledge-notes.html',
  styleUrl: './knowledge-notes.css',
})
export class KnowledgeNotes {
  readonly workId = input.required<string>();
  readonly notes = input.required<readonly NotebookEntry[]>();
  /** A note was taken out: the view reads again. */
  readonly removed = output<void>();
  private readonly work = inject(WorkStore);
  protected readonly copy = es.whoKnows;
  /** Who the old notes are about, and until when they hold, once each and in the order they come, to filter them. */
  protected readonly people = computed(() => [...new Set(this.notes().flatMap((note) => (note.who ? [note.who] : [])))]);
  protected readonly untils = computed(() => [...new Set(this.notes().flatMap((note) => (note.until ? [note.until] : [])))]);
  /** The person and the moment the notes are filtered by; none shows them all. */
  protected readonly person = signal('');
  protected readonly until = signal('');
  protected readonly shown = computed(() => {
    const [person, until] = [this.person(), this.until()];
    return this.notes().filter((note) => (!person || note.who === person) && (!until || note.until === until));
  });
  protected readonly filtered = computed(() => this.people().length > 1 || this.untils().length > 1);
  /** The note she is about to take out. */
  protected readonly removing = signal<NotebookEntry | null>(null);

  /** What a note says about itself beside its title: who it is about and until when it holds. */
  protected line(note: NotebookEntry): string {
    return [note.who ? fill(this.copy.noteWho, { who: note.who }) : null, note.until ? fill(this.copy.noteUntil, { until: note.until }) : null]
      .filter((part) => part !== null).join(' · ');
  }

  protected openNote(note: NotebookEntry): void {
    void this.work.openNotebook(note.id);
  }

  /** The note was taken out. A filter that only it matched goes back to «Todos». */
  protected gone(note: NotebookEntry): void {
    this.removing.set(null);
    const rest = this.notes().filter((other) => other.id !== note.id);
    if (this.person() && !rest.some((other) => other.who === this.person())) this.person.set('');
    if (this.until() && !rest.some((other) => other.until === this.until())) this.until.set('');
    this.removed.emit();
  }

  protected removeLabel(note: NotebookEntry): string {
    return fill(this.copy.noteRemoveLabel, { title: note.title });
  }
}
