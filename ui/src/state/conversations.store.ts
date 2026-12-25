import { Injectable, computed, inject, linkedSignal } from '@angular/core';
import type { Conversation } from '../engine/bindings';
import { groupedByAge, speakingOf } from '../rules/conversations';
import { ChatStore } from './chat.store';
import { NotebookStore } from './notebook.store';
import { WorkStore } from './work.store';

/** The list of the work's conversations: what is searched in it, the name being changed and the one she is asked about before it goes. */
@Injectable({ providedIn: 'root' })
export class ConversationsStore {
  private readonly chat = inject(ChatStore);
  private readonly work = inject(WorkStore);
  private readonly notebook = inject(NotebookStore);
  /** The words she looks for, in the names and inside the messages. */
  readonly query = linkedSignal<string>(() => this.forWork(''));
  private readonly found = computed(() => speakingOf(this.chat.rows(), this.query()));
  readonly groups = computed(() => groupedByAge(this.found(), Date.now() / 1000));
  /** What no conversation speaks of. */
  readonly missing = computed(() => (this.found().length === 0 ? this.query().trim() : ''));
  /** The conversation whose name is a field. */
  readonly renaming = linkedSignal<string | null>(() => this.forWork(null));
  /** The conversation the question «¿Eliminar…?» is about. */
  readonly removal = linkedSignal<Conversation | null>(() => this.forWork(null));

  private forWork<T>(value: T): T {
    this.work.servedWork();
    return value;
  }

  rename(id: string, title: string): Promise<boolean> {
    return this.chat.change(id, { kind: 'rename', title });
  }

  pin(row: Conversation): Promise<boolean> {
    return this.chat.change(row.id, { kind: 'pin', pinned: row.pinned !== true });
  }

  /** Keeps a conversation as a note of the Cuaderno. What is said in it from then on does not reach the note. */
  async saveAsNote(id: string): Promise<void> {
    this.chat.issue.set(null);
    // One notice at a time: what she has just done takes the place of the one before.
    if (await this.notebook.keepConversation(id)) this.chat.deleted.set(null);
    else this.chat.issue.set('note');
  }

  /** Asks before a conversation goes. One that is still answering is not deleted, and that is said at once. */
  ask(id: string): void {
    const row = this.chat.rows().find((one) => one.id === id);
    if (!row) return;
    if (row.turns.at(-1)?.stage === 'thinking') void this.chat.deleteConversation(id);
    else this.removal.set(row);
  }

  keep(): void {
    this.removal.set(null);
  }

  remove(): void {
    const row = this.removal();
    this.keep();
    if (row) void this.chat.deleteConversation(row.id);
  }
}
