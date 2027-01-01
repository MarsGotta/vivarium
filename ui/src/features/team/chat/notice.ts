import { booleanAttribute, ChangeDetectionStrategy, Component, computed, inject, input, output } from '@angular/core';
import { KiAlert, KiButton, KiIcon } from '@kimen/angular';
import { es, fill } from '../../../copy/es';
import { ChatStore } from '../../../state/team/chat.store';
import { Waits } from '../../../shared/waits';

const ISSUE = {
  change: es.chat.changeError,
  send: es.chat.sendError,
  decision: es.chat.decisionError,
  changed: es.chat.changed,
  undo: es.chat.undoChanged,
  delete: es.chat.deleteError,
  deleteRunning: es.chat.deleteRunning,
  restore: es.chat.restoreError,
  recorded: es.chat.decisionRecorded,
} as const;

@Component({
  selector: 'vv-chat-notice',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiAlert, KiButton, KiIcon, Waits],
  templateUrl: './notice.html',
  styleUrl: './notice.css',
})
export class ChatNotice {
  protected readonly chat = inject(ChatStore);
  protected readonly copy = es.chat;
  readonly limit = input.required<string>();
  /** The whole window says that she writes without an AI where the field was, not with a notice here. */
  readonly wide = input(false, { transform: booleanAttribute });
  /** She asked for the versions, which show in the panel: whatever hides it gives way. */
  readonly versions = output<void>();
  protected readonly offline = computed(() => this.chat.disconnected() && !(this.wide() && this.chat.turn()?.stage !== 'disconnected'));
  protected readonly heading = computed(() => fill(this.copy.limit, { model: es.settings.modelNames[this.chat.model()] }));
  protected readonly error = computed(() => {
    const issue = this.chat.issue();
    if (issue) return ISSUE[issue];
    const turn = this.chat.turn();
    switch (turn?.stage) {
      case 'integrityError': return this.copy.integrity;
      case 'launchRefused': return this.copy.refused;
      case 'stopped': return this.copy.stopped;
      case 'error': return turn.answer ? this.copy.interrupted : this.copy.failed;
      case 'disconnected': return this.chat.disconnected() ? '' : this.copy.failed;
      default: return '';
    }
  });

  protected openVersions(): void {
    this.chat.openVersions();
    this.versions.emit();
  }
}
