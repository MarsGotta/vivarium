import { ChangeDetectionStrategy, Component, computed, inject } from '@angular/core';
import { es, fill } from '../../copy/es';
import { ChatStore } from '../../state/chat.store';
import { Toast } from './toast';

/** «Propuesta aplicada en Las cartas · Deshacer», the passing notice after an acceptance (EstadosEditor). */
@Component({
  selector: 'vv-applied-notice',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [Toast],
  template: '<vv-toast [text]="text()" icon="check" [action]="copy.undo" (acted)="undo()" />',
})
export class AppliedNotice {
  private readonly chat = inject(ChatStore);
  protected readonly copy = es.chat;
  protected readonly text = computed(() => {
    const applied = this.chat.applied();
    return applied ? fill(this.copy.applied, { name: applied.name }) : null;
  });

  protected undo(): void {
    const applied = this.chat.applied();
    if (applied) void this.chat.undo(applied.id);
  }
}
