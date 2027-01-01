import { ChangeDetectionStrategy, Component, ElementRef, computed, effect, inject, input, output, signal, viewChild, viewChildren } from '@angular/core';
import { KiButton } from '@kimen/angular';
import { notes as copy } from '../../../copy/notes';
import { fill } from '../../../copy/es';
import { noteDay, todayIso } from '../../../rules/notebook/notes';
import { SelectionBar, type SelectionBarState } from '../../../shared/selection-bar';
import { AddToRoot } from '../../../state/roots/add-to-root.store';
import { ChatStore } from '../../../state/team/chat.store';
import { CommentsStore } from '../../../state/review/comments.store';
import { type OpenNote, isDirty, saysNothingYet } from '../../../rules/notebook/note-writing';
import { NotesStore } from '../../../state/notebook/notes.store';
import { WorkspaceStore } from '../../../state/shell/workspace.store';
import { NoteText, type NoteWords } from './note-text';

/**
 * The note at the right of the list, written where it is read: its title and its text, or the messages of a saved
 * conversation, each in its own place under who said it.
 */
@Component({
  selector: 'vv-note-view',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, NoteText, SelectionBar],
  templateUrl: './note-view.html',
  styleUrl: './note-view.css',
  host: { '(document:pointerdown)': 'pressed($event)', '(scroll)': 'place()' },
})
export class NoteView {
  readonly note = input.required<OpenNote>();
  /** «Quitar». */
  readonly removing = output<void>();
  private readonly notes = inject(NotesStore);
  private readonly workspace = inject(WorkspaceStore);
  private readonly chat = inject(ChatStore);
  private readonly comments = inject(CommentsStore);
  private readonly addToRoot = inject(AddToRoot);
  private readonly host = inject<ElementRef<HTMLElement>>(ElementRef);
  private readonly title = viewChild<ElementRef<HTMLTextAreaElement>>('titleField');
  private readonly texts = viewChildren(NoteText);
  protected readonly copy = copy;
  private over: NoteText | null = null;
  protected readonly bar = signal<SelectionBarState | null>(null);
  /** Each part with the key that tells its editor apart: a new one is made when the note is read again. */
  protected readonly parts = computed(() => {
    const note = this.note();
    return note.voices.map((voice, at) => ({ ...voice, at, key: `${note.key}/${note.loads}/${at}` }));
  });
  protected readonly talk = computed(() => this.note().voices.some((voice) => voice.speaker !== null));
  protected readonly inChat = computed(() => this.chat.rows().some((row) => row.id === this.note().conversation));
  protected readonly empty = computed(() => this.note().id === null && saysNothingYet(this.note()));
  protected readonly head = computed(() => {
    const note = this.note();
    if (this.empty()) return copy.newNote;
    const state = this.state();
    const today = todayIso(Math.floor(Date.now() / 1000));
    if (this.talk()) return `${fill(copy.talkSaved, { date: noteDay(note.date, '') })} · ${state}`;
    return `${noteDay(note.edited ?? note.date ?? today, today, copy.todayHead)} · ${state}`;
  });
  protected readonly failed = computed(() => this.note().state === 'failed');

  constructor() {
    // The title field takes the height of its words, and a new note starts in it.
    effect(() => {
      const field = this.title()?.nativeElement;
      const title = this.note().title;
      if (!field) return;
      if (field.value !== title) field.value = title;
      grow(field);
    });
    effect(() => {
      const field = this.title()?.nativeElement;
      if (field && this.empty()) queueMicrotask(() => { if (document.activeElement === document.body) field.focus(); });
    });
  }

  private state(): string {
    const note = this.note();
    if (note.state === 'failed' || note.state === 'conflict') return copy.unsaved;
    return this.notes.slow().has(note.key) && isDirty(note) ? copy.saving : copy.saved;
  }

  protected titled(field: HTMLTextAreaElement): void {
    if (field.value.includes('\n')) field.value = field.value.replace(/\n+/g, ' ');
    grow(field);
    this.notes.titled(this.note().key, field.value);
  }

  /** Enter in the title goes to the text. */
  protected toText(event: Event): void {
    event.preventDefault();
    this.texts()[0]?.focus();
  }

  protected written(part: number, words: NoteWords): void {
    this.notes.typed(this.note().key, part, words.edits, words.held);
  }

  protected retry(): void {
    void this.notes.flush(this.note().work, this.note().key);
  }

  protected selected(text: NoteText): void {
    this.over = text;
    this.place();
  }

  /** The bar stands over the words selected, while there are any. */
  protected place(): void {
    const selected = this.over?.prose?.selection.point();
    if (!selected) return this.bar.set(null);
    const area = this.host.nativeElement.getBoundingClientRect();
    this.bar.set({
      ...selected, floor: area.top, away: selected.bottom < area.top || selected.top > area.bottom,
      comment: false, listen: false, note: true, ask: !this.chat.noAi(),
    });
  }

  protected pressed(event: Event): void {
    const inside = event.composedPath().some((node) => node instanceof HTMLElement && node.matches('vv-note-text, vv-selection-bar'));
    if (!inside) this.bar.set(null);
  }

  protected mark(mark: 'bold' | 'italic'): void {
    this.over?.prose?.writing.toggleMark(mark);
    this.place();
  }

  protected async keep(): Promise<void> {
    const selection = this.over?.prose?.selection.forRoot();
    const note = this.note();
    if (!selection || !await this.notes.flush(note.work, note.key)) return;
    this.bar.set(null);
    await this.addToRoot.open({ ...selection, block: null, from: 'note', path: this.notes.note(note.key)?.id ?? null, title: note.title || null });
  }

  /** The words go quoted to the field of the chat, which opens beside the note. */
  protected ask(): void {
    const words = this.over?.prose?.selection.forRoot()?.words;
    if (!words) return;
    this.chat.suggest(`«${words}»\n`);
    this.showChat();
    this.bar.set(null);
  }

  protected openTalk(): void {
    this.chat.choose(this.note().conversation);
    this.showChat();
  }

  private showChat(): void {
    this.comments.showTab('chat');
    this.workspace.showRootPanel(true);
    this.workspace.showPanel(true);
  }
}

function grow(field: HTMLTextAreaElement): void {
  field.style.height = 'auto';
  if (field.scrollHeight) field.style.height = `${field.scrollHeight}px`;
}
