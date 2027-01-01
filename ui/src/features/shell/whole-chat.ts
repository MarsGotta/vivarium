import { ChangeDetectionStrategy, Component, inject, output } from '@angular/core';
import { ChatStore } from '../../state/team/chat.store';
import { ChatWindow } from '../team';

/** The chat in the place of everything but the bars. */
@Component({
  selector: 'vv-whole-chat',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [ChatWindow],
  template: `
    @if (chat.whole()) {
      <vv-chat-window (leave)="leave.emit()" />
    }
  `,
  styles: ':host { display: contents; }',
})
export class WholeChat {
  readonly leave = output();
  protected readonly chat = inject(ChatStore);
}
