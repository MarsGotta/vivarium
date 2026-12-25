import { booleanAttribute, ChangeDetectionStrategy, Component, computed, inject, input } from '@angular/core';
import { KiButton, KiDivider, KiIcon, KiMenu, KiMenuGroup, KiMenuItem } from '@kimen/angular';
import { es } from '../../copy/es';
import type { Model } from '../../engine/bindings';
import { Engine } from '../../engine/engine.service';
import { ChatStore } from '../../state/chat.store';
import { ModelsStore } from '../../state/models.store';

/** The name of the model that answers in this conversation, with the menu that changes it. */
@Component({
  selector: 'vv-chat-model',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiDivider, KiIcon, KiMenu, KiMenuGroup, KiMenuItem],
  templateUrl: './model-menu.html',
  styles: `
    :host { display: inline-flex; flex: none; }
    /* In the card of focus mode it is the name in its title row, with no button around it. */
    :host(.plain) ki-button::part(button) { padding-inline: 0; gap: 4px; color: var(--vv-ink); }
    :host(.plain) ki-icon { width: 13px; height: 13px; }
  `,
  host: { '[class.plain]': 'plain()' },
})
export class ChatModelMenu {
  protected readonly chat = inject(ChatStore);
  private readonly engine = inject(Engine);
  private readonly settings = inject(ModelsStore);
  protected readonly copy = es.chat;
  /** The id the menu hangs from: one for each place that shows it. */
  readonly anchor = input('chat-model');
  readonly plain = input(false, { transform: booleanAttribute });
  readonly size = input<'sm' | 'xs'>('sm');
  readonly placement = input<'bottom-end' | 'bottom-start'>('bottom-end');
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

  /** What the model menu chose: the model of the chat, or the settings where each task has its own. */
  protected chose(event: Event): void {
    const { value } = (event as CustomEvent<{ value: string }>).detail;
    if (value === 'settings') void this.engine.openSettings();
    else this.chat.moveTo(value as Model);
  }
}
