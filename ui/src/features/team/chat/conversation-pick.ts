import { afterNextRender, booleanAttribute, ChangeDetectionStrategy, Component, computed, ElementRef, inject, Injector, input, signal } from '@angular/core';
import { KiButton, KiDivider, KiIcon, KiMenu, KiMenuGroup, KiMenuItem } from '@kimen/angular';
import { es } from '../../../copy/es';
import { answered } from '../../../rules/team/conversations';
import { versionDay } from '../../../rules/writing/versions';
import { focusSoon } from '../../../rules/focus-soon';
import { ChatStore } from '../../../state/team/chat.store';
import { ConversationsStore } from '../../../state/team/conversations.store';
import { ConversationName } from './conversation-name';

/**
 * The name of the open conversation, which opens the work's conversations as a menu (Main, ChatVentanaPlegado, MenusEscribir) with
 * what can be done with the open one after them. Its name is changed where it stands.
 */
@Component({
  selector: 'vv-conversation-pick',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [ConversationName, KiButton, KiDivider, KiIcon, KiMenu, KiMenuGroup, KiMenuItem],
  template: `
    @if (renaming() && chat.current(); as open) {
      <vv-conversation-name class="field" [row]="open" (closed)="named($event)" />
    } @else {
      <ki-button id="chat-conversations" class="pick" variant="quaternary" [size]="wide() ? 'sm' : 'xs'" [attr.aria-label]="copy.pick" [attr.title]="title()">
        <span class="pick-title">{{ title() }}</span><ki-icon slot="end" name="chevron-down" />
      </ki-button>
      <ki-menu anchor="chat-conversations" placement="bottom-start" [label]="copy.conversations" (ki-select)="picked($event)">
        <ki-menu-group>
          @for (row of chat.listed(); track row.id) {
            <ki-menu-item type="radio" [value]="row.id" [checked]="row.id === chat.selectedId()" [shortcut]="when(row.updatedAt)">{{ row.title }}</ki-menu-item>
          }
        </ki-menu-group>
        <ki-divider />
        <ki-menu-item value="new" [disabled]="chat.busy()"><ki-icon slot="start" name="plus" />{{ copy.newTitle }}</ki-menu-item>
        @if (chat.current(); as open) {
          <ki-divider />
          <ki-menu-item value="rename">{{ copy.whole.rename }}</ki-menu-item>
          <ki-menu-item value="pin">{{ open.pinned ? copy.whole.unpin : copy.whole.pin }}</ki-menu-item>
          <ki-menu-item value="note" [disabled]="!answered(open)">{{ copy.whole.note }}</ki-menu-item>
          <ki-divider />
          <ki-menu-item value="delete" tone="danger" [disabled]="chat.busy()">{{ copy.whole.remove }}</ki-menu-item>
        }
      </ki-menu>
    }
  `,
  styles: `
    :host { display: inline-flex; min-width: 0; }
    .pick { display: inline-flex; flex: 0 1 auto; min-width: 0; max-width: 100%; --ki-button-border-width: 0px; --ki-button-label-padding-inline: 0px; --ki-button-xs-padding-inline: 0px; }
    .pick::part(button) { max-width: 100%; min-width: 0; color: var(--vv-ink); }
    .pick::part(label) { min-width: 0; overflow: hidden; }
    .pick-title { display: block; overflow: hidden; white-space: nowrap; text-overflow: ellipsis; }
    ki-icon[slot='end'] { width: 13px; height: 13px; color: var(--vv-ink-3); }
    /* The name as a field: its words stay where they were. */
    .field { flex: 1 1 auto; margin-inline: -6px; padding: 2px 6px; border-radius: var(--vv-r-sm); background: var(--vv-raised); box-shadow: 0 0 0 1px var(--vv-moss); font-size: var(--vv-text-sm); font-weight: 600; }
    :host(.naming) { flex: 1 1 auto; }
    :host(.wide) .field { max-width: 320px; margin-inline: 2px; font-size: 14px; }
    :host(.wide) .pick { --ki-button-sm-font-size: 14px; font-size: 14px; }
    :host(.wide) ki-icon[slot='end'] { width: 14px; height: 14px; }
  `,
  host: { '[class.wide]': 'wide()', '[class.naming]': 'renaming()' },
})
export class ConversationPick {
  protected readonly chat = inject(ChatStore);
  private readonly conversations = inject(ConversationsStore);
  protected readonly copy = es.chat;
  readonly wide = input(false, { transform: booleanAttribute });
  protected readonly title = computed(() => this.chat.current()?.title ?? this.copy.newTitle);

  protected readonly answered = answered;
  protected readonly renaming = signal(false);
  private readonly root = inject<ElementRef<HTMLElement>>(ElementRef);
  private readonly injector = inject(Injector);

  /** «hoy», «ayer», then «2 dic». */
  protected when(iso: string): string {
    return versionDay(Date.parse(iso) / 1000, Date.now() / 1000).toLowerCase();
  }

  /** What the menu chose: another conversation, a new one, or something to do with the open one. */
  protected picked(event: Event): void {
    const { value } = (event as CustomEvent<{ value: string }>).detail;
    const open = this.chat.current();
    if (value === 'new') this.chat.choose(null);
    else if (open && value === 'rename') this.renaming.set(true);
    else if (open && ['pin', 'note', 'delete'].includes(value)) this.conversations.act(open, value);
    else this.chat.choose(value);
  }

  /** The name opens the conversations again, with the keys on it when she stays there. */
  protected named(back: boolean): void {
    this.renaming.set(false);
    if (back) afterNextRender(() => focusSoon(() => this.root.nativeElement.querySelector<HTMLElement>('.pick')), { injector: this.injector });
  }
}
