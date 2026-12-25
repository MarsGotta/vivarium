import { ChangeDetectionStrategy, Component, DestroyRef, computed, effect, inject, linkedSignal, signal, untracked } from '@angular/core';
import { KiButton, KiIcon } from '@kimen/angular';
import { notes as copy } from '../../../copy/notes';
import type { NotebookEntry, NotebookSection } from '../../../engine/bindings';
import { Engine } from '../../../engine/engine.service';
import { type NoteFilter, type NoteRow, draftRow, filtered, keptOrder, noteFilters, noteRow, todayIso } from '../../../rules/notes';
import { Wait } from '../../../shared/wait';
import { type OpenNote, isDirty, saysNothingYet, wordsOf } from '../../../state/note-writing';
import { NotebookStore } from '../../../state/notebook.store';
import { NotesStore } from '../../../state/notes.store';
import { NoteConflict } from './note-conflict';
import { NoteQuestion } from './note-question';
import { NoteView } from './note-view';

/** A note that could not be read has a line with no day. */
const unreadableRow = (key: string, title: string): NoteRow => ({ key, title, day: '', line: copy.unreadableRow, talk: false });

/** The rows of the notes she holds that the list as read does not have yet. */
function newRows(held: readonly OpenNote[], listed: ReadonlySet<string>): NoteRow[] {
  return held
    .filter((note) => (note.id === null ? !saysNothingYet(note) : !listed.has(note.id) && isDirty(note)))
    .map((note) => draftRow(note.key, note.title, note.held.flatMap(wordsOf), note.state === 'failed'));
}

/**
 * Notas: the list at the left and the chosen one at the right, written where it is read. Nothing is decided here.
 */
@Component({
  selector: 'vv-notes-page',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiIcon, NoteConflict, NoteQuestion, NoteView, Wait],
  templateUrl: './notes-page.html',
  styleUrl: './notes-page.css',
})
export class NotesPage {
  protected readonly store = inject(NotebookStore);
  protected readonly notes = inject(NotesStore);
  private readonly engine = inject(Engine);
  protected readonly copy = copy;
  private readonly section = computed<NotebookSection | null>(() => this.store.sections().find((one) => one.kind === 'note') ?? null);
  private readonly entries = computed(() => new Map((this.section()?.entries ?? []).map((entry) => [this.notes.keyOf(entry.id), entry])));
  private readonly read = computed(() => {
    const today = todayIso(Math.floor(Date.now() / 1000));
    const held = this.notes.held();
    const unsaved = new Set(held.filter((note) => note.state === 'failed' || note.state === 'conflict').map((note) => note.key));
    const listed = new Set((this.section()?.entries ?? []).map((entry) => entry.id));
    return [
      ...newRows(held, listed),
      ...[...this.entries()].map(([key, entry]) => noteRow(key, entry, today, unsaved.has(key))),
      ...(this.section()?.unreadable ?? []).map((note) => unreadableRow(note.id, note.title)),
    ];
  });
  /** The order stays while a note is open: the one she writes in goes up when she leaves it. */
  private readonly order = linkedSignal<{ keys: readonly string[]; open: string | null }, readonly string[]>({
    source: () => ({ keys: this.read().map((row) => row.key), open: this.notes.open() }),
    computation: (now, previous) => (previous && previous.source.open === now.open ? keptOrder(now.keys, previous.value) : now.keys),
  });
  protected readonly rows = computed(() => {
    const rows = new Map(this.read().map((row) => [row.key, row]));
    return this.order().flatMap((key) => rows.get(key) ?? []);
  });
  protected readonly filters = computed(() => noteFilters(this.rows()));
  private readonly asked = signal<NoteFilter>('all');
  protected readonly filter = computed<NoteFilter>(() => (this.filters().length ? this.asked() : 'all'));
  protected readonly shown = computed(() => filtered(this.rows(), this.filter()));
  protected readonly unreadable = computed(() => {
    const open = this.notes.open();
    return open !== null && (this.notes.unreadable().has(open) || (this.section()?.unreadable.some((note) => note.id === open) ?? false));
  });
  /** The row whose note she is asked about taking out, and whether it could not be. */
  protected readonly removing = signal<{ row: NoteRow; failed: boolean } | null>(null);

  constructor() {
    // The first of the list is open while nothing else is.
    effect(() => {
      const [rows, open, loaded] = [this.shown(), this.notes.open(), this.store.loaded()];
      if (!loaded) return;
      untracked(() => {
        if (open === null || (!this.rows().some((row) => row.key === open) && !this.notes.note(open))) this.notes.show(rows[0]?.key ?? null);
        else if (!this.notes.note(open) && !this.unreadable()) void this.notes.read(open);
      });
    });
    // A note asked for from elsewhere in the app opens.
    effect(() => {
      const [id, loaded] = [this.store.selected(), this.store.loaded()];
      if (!id || !loaded) return;
      untracked(() => {
        this.store.selected.set(null);
        this.notes.show(this.notes.keyOf(id));
      });
    });
    effect(() => {
      const entries: NotebookEntry[] = this.section()?.entries ?? [];
      untracked(() => entries.forEach((entry) => this.notes.follows(entry)));
    });
    this.watch(inject(DestroyRef));
  }

  private watch(destroyed: DestroyRef): void {
    let stop: (() => void) | null = null;
    let gone = false;
    void this.engine.onOutsideFiles(() => this.store.reload()).then((unlisten) => {
      if (gone) unlisten();
      else stop = unlisten;
    }).catch(() => undefined);
    destroyed.onDestroy(() => {
      gone = true;
      stop?.();
      // Leaving the page is leaving the note.
      this.notes.show(null);
    });
  }

  protected choose(filter: NoteFilter): void {
    this.asked.set(filter);
  }

  protected write(): void {
    this.asked.set('all');
    this.notes.begin();
  }

  /** The arrows go from one line to the next. */
  protected walk(event: KeyboardEvent): void {
    const step = event.key === 'ArrowDown' ? 1 : event.key === 'ArrowUp' ? -1 : 0;
    const row = event.target as HTMLElement;
    const next = step === 1 ? row.nextElementSibling : step === -1 ? row.previousElementSibling : null;
    if (!(next instanceof HTMLButtonElement) || !next.classList.contains('row')) return;
    event.preventDefault();
    next.focus();
  }

  protected ask(): void {
    const row = this.rows().find((one) => one.key === this.notes.open());
    const note = this.notes.current();
    if (row) this.removing.set({ row, failed: false });
    else if (note) this.removing.set({ row: draftRow(note.key, note.title, note.held.flatMap(wordsOf), false), failed: false });
  }

  /** Takes it out and opens the next one. */
  protected async remove(row: NoteRow): Promise<void> {
    const shown = this.shown();
    const at = shown.findIndex((one) => one.key === row.key);
    const next = shown[at + 1] ?? shown[at - 1];
    if (!await this.notes.remove(row.key, this.entries().get(row.key) ?? null)) return this.removing.set({ row, failed: true });
    this.removing.set(null);
    this.notes.show(next?.key ?? null);
    this.store.told(copy.removed);
  }

  protected retryRead(): void {
    const open = this.notes.open();
    this.store.reload();
    if (open) void this.notes.read(open);
  }

  protected openHealth(): void {
    (document.getElementById('project-health-details') as (HTMLElement & { showPopover?: () => void }) | null)?.showPopover?.();
  }
}
