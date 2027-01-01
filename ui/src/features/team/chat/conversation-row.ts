import { afterNextRender, booleanAttribute, ChangeDetectionStrategy, Component, computed, ElementRef, inject, Injector, input, output, viewChild } from '@angular/core';
import { KiDivider, KiIcon, KiIconButton, KiMenu, KiMenuItem } from '@kimen/angular';
import { es, fill } from '../../../copy/es';
import type { Conversation } from '../../../engine/bindings';
import { answered, lastUsed, lastWords } from '../../../rules/team/conversations';
import { ChatStore } from '../../../state/team/chat.store';
import { ConversationsStore } from '../../../state/team/conversations.store';
import { ConversationName } from './conversation-name';

/**
 * A conversation in the lists of the panel (Chat) and of the window (ChatVentana): its name, when it was last used or how it ended,
 * and what can be done with it, from «⋯» or with the right click.
 */
@Component({
  selector: 'vv-conversation-row',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [ConversationName, KiDivider, KiIcon, KiIconButton, KiMenu, KiMenuItem],
  template: `
    @if (editing()) {
      <vv-conversation-name class="row editing" [row]="row()" (closed)="named($event)"><small>{{ under() }}</small></vv-conversation-name>
    } @else {
      <button #opener type="button" class="vv-plain row" [attr.aria-current]="current() ? 'page' : null" (click)="chosen.emit()">
        <span class="name">@if (row().pinned) {<ki-icon name="pin" [attr.aria-label]="copy.pinned" />}<span>{{ row().title }}</span></span><small>{{ under() }}</small>
      </button>
      <ki-icon-button #more class="more" [attr.id]="anchor()" variant="quaternary" size="xs" [label]="actions()"><ki-icon name="ellipsis" /></ki-icon-button>
      <ki-menu #menu [anchor]="anchor()" placement="bottom-end" [label]="actions()" (ki-select)="chose($event)">
        <ki-menu-item value="rename">{{ copy.rename }}</ki-menu-item>
        <ki-menu-item value="pin">{{ row().pinned ? copy.unpin : copy.pin }}</ki-menu-item>
        <ki-menu-item value="note" [disabled]="!answered()">{{ copy.note }}</ki-menu-item>
        <ki-divider />
        <ki-menu-item value="delete" tone="danger" [disabled]="chat.busy()">{{ copy.remove }}</ki-menu-item>
      </ki-menu>
    }
  `,
  styleUrl: './conversation-row.css',
  host: { '[class.panel]': 'panel()', '(contextmenu)': 'show($event)', '(keydown)': 'key($event)', '[attr.data-conversation]': 'row().id' },
})
export class ConversationRow {
  readonly row = input.required<Conversation>();
  /** In the list beside the panel's chat, which says the day under the name. */
  readonly panel = input(false, { transform: booleanAttribute });
  readonly chosen = output();
  protected readonly chat = inject(ChatStore);
  private readonly conversations = inject(ConversationsStore);
  private readonly injector = inject(Injector);
  private readonly opener = viewChild<ElementRef<HTMLButtonElement>>('opener');
  private readonly menu = viewChild<string, ElementRef<HTMLKiMenuElement>>('menu', { read: ElementRef });
  private readonly more = viewChild<string, ElementRef<HTMLElement>>('more', { read: ElementRef });
  protected readonly copy = es.chat.whole;
  protected readonly anchor = computed(() => `chat-row-${this.row().id}`);
  protected readonly actions = computed(() => fill(es.chat.rowActions, { title: this.row().title }));
  protected readonly current = computed(() => this.chat.selectedId() === this.row().id);
  protected readonly under = computed(() => (this.panel() ? lastUsed(this.row(), Date.now() / 1000) : lastWords(this.row())));
  protected readonly answered = computed(() => answered(this.row()));
  protected readonly editing = computed(() => this.conversations.renaming() === this.row().id);

  /** The row was right-clicked. The menu opens as its button does, with the keys on its first action. */
  protected show(event: Event): void {
    if (this.editing()) return;
    event.preventDefault();
    if (!this.menu()?.nativeElement.open) this.more()?.nativeElement.click();
  }

  /** The same, from the keyboard. */
  protected key(event: KeyboardEvent): void {
    if (event.key === 'ContextMenu' || (event.shiftKey && event.key === 'F10')) this.show(event);
  }

  protected chose(event: Event): void {
    const { value } = (event as CustomEvent<{ value: string }>).detail;
    if (value === 'rename') this.conversations.renaming.set(this.row().id);
    else this.conversations.act(this.row(), value);
  }

  /** The name is a name again, with the keys on it when she stays in the row. */
  protected named(back: boolean): void {
    this.conversations.renaming.set(null);
    if (back) afterNextRender(() => this.opener()?.nativeElement.focus(), { injector: this.injector });
  }
}
