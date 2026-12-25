import { ChangeDetectionStrategy, Component, inject, output } from '@angular/core';
import { ChatStore } from '../../state/chat.store';
import { ChatWindow } from '../chat';
import { AppliedNotice } from './applied-notice';

/** The chat in the place of everything but the bars, with the passing notices the editor gives when it is there. */
@Component({
  selector: 'vv-whole-chat',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [AppliedNotice, ChatWindow],
  template: `
    @if (chat.whole()) {
      <vv-chat-window (leave)="leave.emit()" />
      <vv-applied-notice />
    }
  `,
  styles: `
    :host { display: contents; }
    /* Above the field, where she may be writing already. */
    vv-applied-notice { --vv-toast-inset: 230px; }
  `,
})
export class WholeChat {
  readonly leave = output();
  protected readonly chat = inject(ChatStore);
}
