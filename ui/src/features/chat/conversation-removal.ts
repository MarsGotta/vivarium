import { ChangeDetectionStrategy, Component, inject } from '@angular/core';
import { KiButton, KiDialog } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import { ConversationsStore } from '../../state/conversations.store';

/** «¿Eliminar «Plan del capítulo 8»?»: what goes and what stays (ChatVentanaEstados). */
@Component({
  selector: 'vv-conversation-removal',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiDialog],
  template: `
    @if (conversations.removal(); as row) {
      <ki-dialog open class="vv-dlg" [heading]="title(row.title)" (ki-close)="conversations.keep()">
        <p>{{ copy.body }}</p>
        <div slot="footer" class="vv-dlg-f">
          <ki-button variant="secondary" size="sm" autofocus (click)="conversations.keep()">{{ copy.cancel }}</ki-button>
          <ki-button variant="primary" tone="danger" size="sm" (click)="conversations.remove()">{{ copy.confirm }}</ki-button>
        </div>
      </ki-dialog>
    }
  `,
  styles: `
    ki-dialog { --ki-dialog-min-width: 330px; --ki-dialog-max-width: 330px; }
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
