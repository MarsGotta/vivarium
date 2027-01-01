import { ChangeDetectionStrategy, Component, computed, inject, input, output } from '@angular/core';
import { KiIcon, KiIconButton, KiTooltip } from '@kimen/angular';
import { es } from '../../../copy/es';
import { ChatStore } from '../../../state/team/chat.store';
import { MemoryStore } from '../../../state/team/memory.store';
import { ShellActions } from '../../../state/shell/shell-actions';
import { ConversationPick } from './conversation-pick';
import { ChatModelMenu } from './model-menu';

/**
 * The title row of a conversation, as Chat.dc.html and Main.dc.html draw it: the conversation's name (a menu of the
 * work's conversations when the panel is narrow), the model that answers, with its menu, and the way to the whole window.
 */
@Component({
  selector: 'vv-chat-header',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [ChatModelMenu, ConversationPick, KiIcon, KiIconButton, KiTooltip],
  templateUrl: './header.html',
  styleUrl: './header.css',
  host: { '[class.scrolled]': 'scrolled()', '[class.narrow]': 'narrow()' },
})
export class ChatHeader {
  protected readonly chat = inject(ChatStore);
  protected readonly shell = inject(ShellActions);
  protected readonly copy = es.chat;
  protected readonly memoryLabel = es.memory.open;
  protected readonly trayLabel = es.tray.openLabel;
  private readonly memory = inject(MemoryStore);
  readonly title = input.required<string>();
  /** The thread has scrolled under this row. */
  readonly scrolled = input(false);
  /** The panel is narrow: the conversations are a menu under the name. */
  readonly narrow = input(false);
  /** The list is folded away in a panel with room for it. */
  readonly folded = input(false);
  readonly unfolded = output();
  protected readonly size = computed(() => (this.narrow() ? 'xs' : 'sm'));

  /** Opens what is waiting to be reviewed, in the memory panel. */
  protected openTray(): void {
    this.memory.showTray();
    this.chat.memoryOpen.set(true);
  }
}
