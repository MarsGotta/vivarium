import { ChangeDetectionStrategy, Component, computed, inject } from '@angular/core';
import { es, fill } from '../../copy/es';
import { ChatStore } from '../../state/chat.store';
import { NotebookStore } from '../../state/notebook.store';
import { Toast } from './toast';

/**
 * «Propuesta aplicada en Las cartas · Deshacer», the passing notice after an acceptance (EstadosEditor), and
 * «Conversación eliminada · Deshacer» after a conversation of the chat is deleted. What the Cuaderno says of something kept
 * in it from elsewhere passes here too, while its own page is not what she sees.
 */
@Component({
  selector: 'vv-applied-notice',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [Toast],
  template: '<vv-toast [text]="text()" [icon]="chat.applied() || kept() ? \'check\' : null" [action]="kept() && !kept()?.undo ? null : copy.undo" (acted)="undo()" />',
})
export class AppliedNotice {
  protected readonly chat = inject(ChatStore);
  private readonly notebook = inject(NotebookStore);
  protected readonly copy = es.chat;
  /** What the Cuaderno says, when the chat has nothing of its own to say. */
  protected readonly kept = computed(() => (this.chat.applied() || this.chat.deleted() ? null : this.notebook.notice()));
  protected readonly text = computed(() => {
    const applied = this.chat.applied();
    if (applied) return fill(this.copy.applied, { name: applied.name });
    return this.chat.deleted() ? this.copy.deleted : this.kept()?.text ?? null;
  });

  protected undo(): void {
    const applied = this.chat.applied();
    if (applied) void this.chat.undo(applied.id, applied.conversationId);
    else if (this.kept()) void this.notebook.undo();
    else void this.chat.restoreDeleted();
  }
}
