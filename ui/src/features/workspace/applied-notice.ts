import { ChangeDetectionStrategy, Component, computed, inject } from '@angular/core';
import { es, fill } from '../../copy/es';
import { ChatStore } from '../../state/chat.store';
import { Toast } from './toast';

/**
 * «Propuesta aplicada en Las cartas · Deshacer», the passing notice after an acceptance (EstadosEditor), and
 * «Conversación eliminada · Deshacer» after a conversation of the chat is deleted.
 */
@Component({
  selector: 'vv-applied-notice',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [Toast],
  template: '<vv-toast [text]="text()" [icon]="chat.applied() ? \'check\' : null" [action]="copy.undo" (acted)="undo()" />',
})
export class AppliedNotice {
  protected readonly chat = inject(ChatStore);
  protected readonly copy = es.chat;
  protected readonly text = computed(() => {
    const applied = this.chat.applied();
    if (applied) return fill(this.copy.applied, { name: applied.name });
    return this.chat.deleted() ? this.copy.deleted : null;
  });

  protected undo(): void {
    const applied = this.chat.applied();
    if (applied) void this.chat.undo(applied.id, applied.conversationId);
    else void this.chat.restoreDeleted();
  }
}
