import { ChangeDetectionStrategy, Component, computed, inject, input, output, signal } from '@angular/core';
import { KiButton, KiDialog } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { NotebookEntry } from '../../engine/bindings';
import { Engine } from '../../engine/engine.service';
import { WorkStore } from '../../state/work.store';
import { KnowledgeFilters } from './knowledge-filters';
import { Waits } from '../../shared/waits';

/**
 * «Notas de antes» of Quién sabe qué: the old notes of the notebook about who knows what, each with who it is about and until when
 * (read from its file), filtered by those fields, and each able to be taken out: its file goes through the engine and a copy stays in
 * the versions.
 */
@Component({
  selector: 'vv-knowledge-notes',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiDialog, KnowledgeFilters, Waits],
  templateUrl: './knowledge-notes.html',
  styleUrl: './knowledge-notes.css',
})
export class KnowledgeNotes {
  readonly workId = input.required<string>();
  readonly notes = input.required<readonly NotebookEntry[]>();
  /** A note was taken out: the view reads again. */
  readonly removed = output<void>();
  private readonly engine = inject(Engine);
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
  /** The note she is about to take out, and whether taking it out failed. */
  protected readonly removing = signal<NotebookEntry | null>(null);
  protected readonly busy = signal(false);
  protected readonly failed = signal(false);

  /** What a note says about itself beside its title: who it is about and until when it holds. */
  protected line(note: NotebookEntry): string {
    return [note.who ? fill(this.copy.noteWho, { who: note.who }) : null, note.until ? fill(this.copy.noteUntil, { until: note.until }) : null]
      .filter((part) => part !== null).join(' · ');
  }

  protected openNote(note: NotebookEntry): void {
    void this.work.openNotebook(note.id);
  }

  protected ask(note: NotebookEntry): void {
    this.failed.set(false);
    this.removing.set(note);
  }

  protected cancel(): void {
    if (!this.busy()) this.removing.set(null);
  }

  /** Takes the note out through the engine: its file goes and a copy stays in the versions. */
  protected async remove(): Promise<void> {
    const note = this.removing();
    if (!note || this.busy()) return;
    this.busy.set(true);
    this.failed.set(false);
    try {
      await this.engine.deleteNotebookEntry(this.workId(), note.id, note.revision);
      this.removing.set(null);
      // A filter that only the removed note matched goes back to «Todos».
      const rest = this.notes().filter((other) => other.id !== note.id);
      if (this.person() && !rest.some((other) => other.who === this.person())) this.person.set('');
      if (this.until() && !rest.some((other) => other.until === this.until())) this.until.set('');
      this.removed.emit();
    } catch {
      this.failed.set(true);
    } finally {
      this.busy.set(false);
    }
  }

  protected removeLabel(note: NotebookEntry): string {
    return fill(this.copy.noteRemoveLabel, { title: note.title });
  }

  protected removeTitle(note: NotebookEntry): string {
    return fill(this.copy.noteRemoveTitle, { title: note.title });
  }
}
