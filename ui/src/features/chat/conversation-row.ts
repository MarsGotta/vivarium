import { afterRenderEffect, ChangeDetectionStrategy, Component, computed, ElementRef, inject, input, output, signal, untracked, viewChild } from '@angular/core';
import { KiDivider, KiIcon, KiIconButton, KiMenu, KiMenuItem } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { Conversation } from '../../engine/bindings';
import { lastWords } from '../../rules/conversations';
import { ChatStore } from '../../state/chat.store';
import { ConversationsStore } from '../../state/conversations.store';

/** The longest name a conversation takes. */
const NAME = 120;

/** A conversation in the list of the window: its name, how it ended and what can be done with it, from «⋯» or with the right click. */
@Component({
  selector: 'vv-conversation-row',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiDivider, KiIcon, KiIconButton, KiMenu, KiMenuItem],
  template: `
    @if (editing()) {
      <div class="row editing">
        <input #field type="text" [value]="row().title" [maxLength]="longest" [readOnly]="saving()" [attr.aria-label]="copy.nameOf" [attr.aria-invalid]="problem() ? 'true' : null"
          spellcheck="false" autocorrect="off" autocapitalize="off" (keydown.enter)="save(field)" (keydown.escape)="leave($event)" (blur)="left(field)" />
        <small [attr.role]="problem() ? 'status' : null">{{ problem() ?? words() }}</small>
      </div>
    } @else {
      <button #opener type="button" class="vv-plain row" [attr.aria-current]="current() ? 'page' : null" (click)="chosen.emit()">
        <span class="name">@if (row().pinned) {<ki-icon name="pin" [attr.aria-label]="copy.pinned" />}<span>{{ row().title }}</span></span><small>{{ words() }}</small>
      </button>
      <ki-icon-button #more class="more" [attr.id]="anchor()" variant="quaternary" size="xs" [label]="actions()"><ki-icon name="ellipsis" /></ki-icon-button>
      <ki-menu #menu [anchor]="anchor()" placement="bottom-end" [label]="actions()" (ki-select)="chose($event)">
        <ki-menu-item value="rename">{{ copy.rename }}</ki-menu-item>
        <ki-menu-item value="pin">{{ row().pinned ? copy.unpin : copy.pin }}</ki-menu-item>
        <ki-menu-item value="note" [disabled]="!answered()">{{ copy.note }}</ki-menu-item>
        <ki-divider />
        <ki-menu-item value="remove" tone="danger" [disabled]="chat.busy()">{{ copy.remove }}</ki-menu-item>
      </ki-menu>
    }
  `,
  styleUrl: './conversation-row.css',
  host: { '(contextmenu)': 'show($event)', '(keydown)': 'key($event)', '[attr.data-conversation]': 'row().id' },
})
export class ConversationRow {
  readonly row = input.required<Conversation>();
  readonly chosen = output();
  protected readonly chat = inject(ChatStore);
  private readonly conversations = inject(ConversationsStore);
  private readonly field = viewChild<ElementRef<HTMLInputElement>>('field');
  private readonly opener = viewChild<ElementRef<HTMLButtonElement>>('opener');
  private readonly menu = viewChild<string, ElementRef<HTMLKiMenuElement>>('menu', { read: ElementRef });
  private readonly more = viewChild<string, ElementRef<HTMLElement>>('more', { read: ElementRef });
  protected readonly copy = es.chat.whole;
  protected readonly longest = NAME;
  protected readonly anchor = computed(() => `chat-whole-${this.row().id}`);
  protected readonly actions = computed(() => fill(es.chat.rowActions, { title: this.row().title }));
  protected readonly current = computed(() => this.chat.selectedId() === this.row().id);
  protected readonly words = computed(() => lastWords(this.row()));
  /** Whether there is something to keep: a question nobody has answered yet is no note. */
  protected readonly answered = computed(() => this.row().turns.some((turn) => turn.answer.trim() !== ''));
  protected readonly editing = computed(() => this.conversations.renaming() === this.row().id);
  protected readonly saving = signal(false);
  protected readonly problem = signal<string | null>(null);
  private back = false;

  constructor() {
    afterRenderEffect(() => {
      const field = this.field()?.nativeElement;
      const opener = this.opener()?.nativeElement;
      untracked(() => {
        if (field) {
          field.focus();
          field.select();
        } else if (this.back) opener?.focus();
        this.back = false;
      });
    });
  }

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
    else if (value === 'pin') void this.conversations.pin(this.row());
    else if (value === 'note') void this.conversations.saveAsNote(this.row().id);
    else this.conversations.ask(this.row().id);
  }

  protected async save(field: HTMLInputElement, focus = true): Promise<void> {
    if (this.saving()) return;
    const name = field.value.trim();
    if (name === '') this.problem.set(es.editableTitle.empty);
    else if (name === this.row().title) this.finish(focus);
    else {
      this.saving.set(true);
      const saved = await this.conversations.rename(this.row().id, name);
      this.saving.set(false);
      if (saved) this.finish(focus);
      else this.problem.set(es.editableTitle.failed);
    }
  }

  protected leave(event: Event): void {
    event.preventDefault();
    event.stopPropagation();
    this.finish(true);
  }

  /** Going somewhere else keeps a good name; an empty one goes back to what it was. */
  protected left(field: HTMLInputElement): void {
    if (this.saving() || !this.editing()) return;
    if (field.value.trim() === '') this.finish(false);
    else void this.save(field, false);
  }

  private finish(focus: boolean): void {
    this.back = focus;
    this.problem.set(null);
    this.conversations.renaming.set(null);
  }
}
