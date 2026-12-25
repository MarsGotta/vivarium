import { booleanAttribute, ChangeDetectionStrategy, Component, computed, inject, input } from '@angular/core';
import { KiButton, KiDivider, KiIcon, KiMenu, KiMenuGroup, KiMenuItem } from '@kimen/angular';
import { es } from '../../copy/es';
import { daysBefore } from '../../rules/time';
import { versionDay } from '../../rules/versions';
import { ChatStore } from '../../state/chat.store';
import { ConversationsStore } from '../../state/conversations.store';

/** The name of the open conversation, which opens the work's conversations as a menu (Main, ChatVentanaPlegado). */
@Component({
  selector: 'vv-conversation-pick',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiDivider, KiIcon, KiMenu, KiMenuGroup, KiMenuItem],
  template: `
    <ki-button id="chat-conversations" class="pick" variant="quaternary" size="sm" [attr.aria-label]="copy.pick" [attr.title]="title()">
      <span class="pick-title">{{ title() }}</span><ki-icon slot="end" name="chevron-down" />
    </ki-button>
    <ki-menu anchor="chat-conversations" placement="bottom-start" [label]="copy.conversations" (ki-select)="picked($event)">
      <ki-menu-group>
        @for (row of chat.listed(); track row.id) {
          <ki-menu-item type="radio" [value]="row.id" [checked]="row.id === chat.selectedId()" [shortcut]="when(row.updatedAt)">{{ row.title }}</ki-menu-item>
        }
      </ki-menu-group>
      <ki-divider />
      @if (chat.current()) {
        <ki-menu-item value="delete" [disabled]="chat.busy()"><ki-icon slot="start" name="trash-2" />{{ copy.deleteConversation }}</ki-menu-item>
      }
      <ki-menu-item value="new" [disabled]="chat.busy()"><ki-icon slot="start" name="plus" />{{ copy.newTitle }}</ki-menu-item>
    </ki-menu>
  `,
  styles: `
    :host { display: inline-flex; min-width: 0; }
    .pick { display: inline-flex; flex: 0 1 auto; min-width: 0; max-width: 100%; }
    .pick::part(button) { max-width: 100%; min-width: 0; }
    .pick::part(label) { min-width: 0; overflow: hidden; }
    .pick-title { min-width: 0; overflow: hidden; white-space: nowrap; text-overflow: ellipsis; }
    :host(.wide) .pick { --ki-button-sm-font-size: 14px; font-size: 14px; }
    :host(.wide) .pick::part(button) { color: var(--vv-ink); }
    :host(.wide) ki-icon[slot='end'] { width: 14px; height: 14px; color: var(--vv-ink-3); }
  `,
  host: { '[class.wide]': 'wide()' },
})
export class ConversationPick {
  protected readonly chat = inject(ChatStore);
  private readonly conversations = inject(ConversationsStore);
  protected readonly copy = es.chat;
  readonly wide = input(false, { transform: booleanAttribute });
  protected readonly title = computed(() => this.chat.current()?.title ?? this.copy.newTitle);

  protected when(iso: string): string {
    const at = Date.parse(iso) / 1000;
    const now = Date.now() / 1000;
    return daysBefore(at, now) === 0 ? es.versions.now : versionDay(at, now);
  }

  /** What the menu chose: another conversation, a new one, or deleting the open one. */
  protected picked(event: Event): void {
    const { value } = (event as CustomEvent<{ value: string }>).detail;
    const open = this.chat.selectedId();
    if (value !== 'delete') this.chat.choose(value === 'new' ? null : value);
    else if (open) this.conversations.ask(open);
  }
}
