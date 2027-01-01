import { booleanAttribute, ChangeDetectionStrategy, Component, computed, effect, inject, input, untracked } from '@angular/core';
import { KiButton, KiDivider, KiIcon, KiMenu, KiMenuGroup, KiMenuItem } from '@kimen/angular';
import { es } from '../../../copy/es';
import type { Model } from '../../../engine/bindings';
import { Engine } from '../../../engine/engine.service';
import { type ModelGroup, modelGroups, nameOf } from '../../../rules/team/task-models';
import { ChatStore } from '../../../state/team/chat.store';
import { ModelListStore } from '../../../state/team/model-list.store';
import { ModelsStore } from '../../../state/team/models.store';

/** The name of the model that answers in this conversation, with the menu that changes it. */
@Component({
  selector: 'vv-chat-model',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiDivider, KiIcon, KiMenu, KiMenuGroup, KiMenuItem],
  templateUrl: './model-menu.html',
  styles: `
    :host { display: inline-flex; flex: none; }
    /* In the card of focus mode it is the name in its title row, with no button around it. */
    :host(.plain) ki-button { --ki-button-border-width: 0px; --ki-button-label-padding-inline: 0px; }
    :host(.plain) ki-button::part(button) { padding-inline: 0; gap: 4px; color: var(--vv-ink); }
    :host(.plain) ki-icon { width: 13px; height: 13px; }
  `,
  host: { '[class.plain]': 'plain()' },
})
export class ChatModelMenu {
  protected readonly chat = inject(ChatStore);
  private readonly engine = inject(Engine);
  private readonly settings = inject(ModelsStore);
  private readonly offered = inject(ModelListStore);
  protected readonly copy = es.chat;
  /** The id the menu hangs from: one for each place that shows it. */
  readonly anchor = input('chat-model');
  readonly plain = input(false, { transform: booleanAttribute });
  /** The chip of the title row of a narrow panel (Main). */
  readonly chip = input(false);
  readonly size = input<'sm' | 'xs'>('sm');
  readonly placement = input<'bottom-end' | 'bottom-start'>('bottom-end');
  /** The model she chose by its name; the tool's when it answers with the tool's own choice. */
  protected readonly modelName = computed(() => {
    const [tool, name] = [this.chat.model(), this.chat.modelName()];
    return name === tool ? es.settings.modelNames[tool] : nameOf(name, this.offered.list(), es.taskModels.models);
  });
  /** Claude and Codex, each with its models and whether it can answer the chat, as the model menu lists them. */
  protected readonly groups = computed(() => {
    const chosen = `${this.chat.model()}:${this.chat.modelName()}`;
    const offered = this.settings.connected();
    const connected = { claude: this.chat.connection.connected(), codex: this.settings.codexConnected() };
    return this.listed().map(({ tool, label, choices }) => ({
      tool, label,
      items: choices.map(({ value, label: name, ruled }) => ({
        ruled,
        value: `${tool}:${value}`, name, checked: chosen === `${tool}:${value}`, offered: offered.includes(tool),
        state: value === tool ? (connected[tool] ? this.copy.modelConnected : this.copy.modelOff) : '',
      })),
    }));
  });

  constructor() {
    // The button names the model she chose, which only the tool's list can say.
    effect(() => {
      if (this.chat.modelName() !== this.chat.model()) untracked(() => this.load());
    });
  }

  /** Each tool's models; Codex away keeps its own line, which cannot be chosen. */
  private listed(): ModelGroup[] {
    const words = es.taskModels.models;
    const codex = this.settings.connected().includes('codex');
    const groups = modelGroups(this.chat.modelName(), codex, this.offered.list(), words);
    if (groups.some((group) => group.tool === 'codex')) return groups;
    return [...groups, { tool: 'codex', label: words.codex, choices: [{ value: 'codex', label: words.codex }] }];
  }

  /** The menu opens with what is known and is filled in when the tools answer. */
  protected load(): void {
    void this.offered.load();
  }

  /**
   * The menu opens with the keyboard on its first row. It is long, so it is taken to the model she chose, which
   * brings it into view; from there the arrows go on as they do.
   */
  protected reveal(event: FocusEvent): void {
    const menu = event.currentTarget as HTMLElement;
    if (menu.contains(event.relatedTarget as Node | null)) return;
    const rows = [...menu.querySelectorAll<HTMLElement & { checked?: boolean }>('ki-menu-item')];
    const chosen = rows.find((row) => row.checked);
    // A menu item is reached through its own button, as Kimen's menu reaches it.
    requestAnimationFrame(() => chosen?.shadowRoot?.querySelector<HTMLElement>('[part~="item"]')?.focus());
  }

  /** What the model menu chose: the model of the chat, or the settings where each task has its own. */
  protected chose(event: Event): void {
    const { value } = (event as CustomEvent<{ value: string }>).detail;
    if (value === 'settings') {
      void this.engine.openSettings();
      return;
    }
    const at = value.indexOf(':');
    this.chat.moveTo(value.slice(0, at) as Model, value.slice(at + 1));
  }
}
