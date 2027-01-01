import { ChangeDetectionStrategy, Component, inject } from '@angular/core';
import { es, fill } from '../../../copy/es';
import { ConversationsStore } from '../../../state/team/conversations.store';
import { QuestionDialog } from '../../../shared/question-dialog';

/** «¿Eliminar «Plan del capítulo 8»?»: what goes and what stays (ChatVentanaEstados). */
@Component({
  selector: 'vv-conversation-removal',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [QuestionDialog],
  template: `
    @if (conversations.removal(); as row) {
      <vv-question-dialog alert cautious tone="danger" [heading]="title(row.title)" [cancel]="copy.cancel" [confirm]="copy.confirm"
        (kept)="conversations.keep()" (confirmed)="conversations.remove()">
        <p>{{ copy.body }}</p>
      </vv-question-dialog>
    }
  `,
  styles: `
    vv-question-dialog { --ki-dialog-min-width: 330px; --ki-dialog-max-width: 330px; }
    p { margin: 0; font-size: 13px; line-height: 20px; color: var(--vv-ink-2); }
  `,
})
export class ConversationRemoval {
  protected readonly conversations = inject(ConversationsStore);
  protected readonly copy = es.chat.whole.removal;

  protected title(name: string): string {
    return fill(this.copy.title, { title: name });
  }
}
