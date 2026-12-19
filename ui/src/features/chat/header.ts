import { ChangeDetectionStrategy, Component, computed, inject, input } from '@angular/core';
import { KiButton, KiDivider, KiIcon, KiIconButton, KiMenu, KiMenuGroup, KiMenuItem } from '@kimen/angular';
import { es } from '../../copy/es';
import type { Model } from '../../engine/bindings';
import { Engine } from '../../engine/engine.service';
import { daysBefore } from '../../rules/time';
import { versionDay } from '../../rules/versions';
import { ChatStore } from '../../state/chat.store';
import { MemoryStore } from '../../state/memory.store';
import { ModelsStore } from '../../state/models.store';

/**
 * The title row of a conversation, as Chat.dc.html and Main.dc.html draw it: the conversation's name (a menu of the
 * work's conversations when the panel is narrow) and the model that answers, with its menu.
 */
@Component({
  selector: 'vv-chat-header',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiDivider, KiIcon, KiIconButton, KiMenu, KiMenuGroup, KiMenuItem],
  templateUrl: './header.html',
  styleUrl: './header.css',
  host: { '[class.scrolled]': 'scrolled()', '[class.narrow]': 'narrow()' },
})
export class ChatHeader {
  protected readonly chat = inject(ChatStore);
  private readonly engine = inject(Engine);
  private readonly settings = inject(ModelsStore);
  protected readonly copy = es.chat;
  protected readonly memoryLabel = es.memory.open;
  protected readonly trayLabel = es.tray.openLabel;
  private readonly memory = inject(MemoryStore);
  readonly title = input.required<string>();
  /** The thread has scrolled under this row. */
  readonly scrolled = input(false);
  /** The panel is narrow: the conversations are a menu under the name. */
  readonly narrow = input(false);
  protected readonly modelName = computed(() => es.settings.modelNames[this.chat.model()]);
  /** Claude and Codex, as the model menu lists them: the one this task has, and whether each can answer the chat. */
  protected readonly models = computed(() => {
    const current = this.chat.model();
    const offered = this.settings.connected();
    const connected = { claude: this.chat.connection.connected(), codex: this.settings.codexConnected() };
    return (['claude', 'codex'] as const).map((model) => ({
      model, name: es.settings.modelNames[model], checked: model === current, offered: offered.includes(model),
      state: connected[model] ? this.copy.modelConnected : this.copy.modelOff,
    }));
  });

  protected when(iso: string): string {
    const at = Date.parse(iso) / 1000;
    const now = Date.now() / 1000;
    return daysBefore(at, now) === 0 ? es.versions.now : versionDay(at, now);
  }

  /** What the conversation menu chose: another conversation, a new one, or deleting the open one. */
  protected picked(event: Event): void {
    const { value } = (event as CustomEvent<{ value: string }>).detail;
    const open = this.chat.selectedId();
    if (value === 'delete') {
      if (open) void this.chat.deleteConversation(open);
      return;
    }
    this.chat.choose(value === 'new' ? null : value);
  }

  /** What the model menu chose: the model of the chat, or the settings where each task has its own. */
  protected chose(event: Event): void {
    const { value } = (event as CustomEvent<{ value: string }>).detail;
    if (value === 'settings') void this.engine.openSettings();
    else this.chat.moveTo(value as Model);
  }

  /** Opens what is waiting to be reviewed, in the memory panel. */
  protected openTray(): void {
    this.memory.view.set({ kind: 'tray' });
    this.chat.memoryOpen.set(true);
  }
}
