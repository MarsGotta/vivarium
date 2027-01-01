import { afterNextRender, ChangeDetectionStrategy, Component, ElementRef, inject, input, output, signal, viewChild } from '@angular/core';
import { es } from '../../../copy/es';
import type { Conversation } from '../../../engine/bindings';
import { ConversationsStore } from '../../../state/team/conversations.store';

/** The longest name a conversation takes. */
const NAME = 120;

/** The name of a conversation as a field, where the name stands: Enter saves it, Esc takes the change back and leaving it keeps a good one. */
@Component({
  selector: 'vv-conversation-name',
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: `
    <input #field type="text" [value]="row().title" [maxLength]="longest" [readOnly]="saving()" [attr.aria-label]="copy.nameOf" [attr.aria-invalid]="problem() ? 'true' : null"
      spellcheck="false" autocorrect="off" autocapitalize="off" (keydown.enter)="save()" (keydown.escape)="leave($event)" (blur)="left()" />
    @if (problem(); as why) { <small role="status">{{ why }}</small> } @else { <ng-content /> }
  `,
  styles: `
    :host { display: block; min-width: 0; }
    input { display: block; box-sizing: border-box; width: 100%; height: 1lh; margin: 0; padding: 0; border: 0; outline: 0; background: transparent; color: var(--vv-ink); font: inherit; caret-color: var(--vv-moss); }
    small { display: block; font-size: var(--vv-text-sm); font-weight: 400; color: var(--vv-ink-2); }
  `,
})
export class ConversationName {
  readonly row = input.required<Conversation>();
  /** The field is done with. `true` when the keys go back to the name. */
  readonly closed = output<boolean>();
  private readonly conversations = inject(ConversationsStore);
  private readonly field = viewChild.required<ElementRef<HTMLInputElement>>('field');
  protected readonly copy = es.chat.whole;
  protected readonly longest = NAME;
  protected readonly saving = signal(false);
  protected readonly problem = signal<string | null>(null);
  private open = true;

  constructor() {
    afterNextRender(() => {
      this.field().nativeElement.focus();
      this.field().nativeElement.select();
    });
  }

  protected async save(focus = true): Promise<void> {
    if (this.saving() || !this.open) return;
    const name = this.field().nativeElement.value.trim();
    if (name === '') this.problem.set(es.editableTitle.empty);
    else if (name === this.row().title) this.close(focus);
    else {
      this.saving.set(true);
      const saved = await this.conversations.rename(this.row().id, name);
      this.saving.set(false);
      if (saved) this.close(focus);
      else this.problem.set(es.editableTitle.failed);
    }
  }

  protected leave(event: Event): void {
    event.preventDefault();
    event.stopPropagation();
    this.close(true);
  }

  /** Going somewhere else keeps a good name; an empty one goes back to what it was. */
  protected left(): void {
    if (this.saving() || !this.open) return;
    if (this.field().nativeElement.value.trim() === '') this.close(false);
    else void this.save(false);
  }

  /** The field going away also leaves it, and that saves nothing. */
  private close(focus: boolean): void {
    this.open = false;
    this.closed.emit(focus);
  }
}
