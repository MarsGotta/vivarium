import { afterRenderEffect, ChangeDetectionStrategy, Component, computed, ElementRef, inject, viewChild } from '@angular/core';
import { KiButton, KiIcon, KiIconButton } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import { clockOf } from '../../rules/time';
import { ChatStore } from '../../state/chat.store';

@Component({
  selector: 'vv-chat-composer',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiIcon, KiIconButton],
  templateUrl: './composer.html',
  styleUrl: './composer.css',
})
export class ChatComposer {
  protected readonly chat = inject(ChatStore);
  protected readonly copy = es.chat;
  protected readonly thinking = computed(() => this.chat.turn()?.stage === 'thinking');
  protected readonly branchLabel = computed(() => {
    const branch = this.chat.branch();
    return branch ? fill(this.copy.at, { branch: branch.label }) : '';
  });
  protected readonly waiting = computed(() => this.thinking() && !this.chat.turn()?.answer);
  protected readonly usageLimit = computed(() => this.chat.turn()?.stage === 'usageLimit');
  protected readonly returns = computed(() => {
    const reset = this.chat.turn()?.resetAt;
    return reset ? fill(this.copy.returns, { time: clockOf(reset).time }) : this.copy.limit;
  });
  protected readonly inputDisabled = computed(() => this.thinking() || this.chat.busy());
  private readonly input = viewChild<ElementRef<HTMLTextAreaElement>>('input');

  constructor() {
    afterRenderEffect(() => {
      if (this.chat.draft().selection) this.focus();
    });
  }

  focus(): void {
    this.input()?.nativeElement.focus();
  }

  protected onKey(event: Event): void {
    if (!(event instanceof KeyboardEvent) || event.isComposing || event.shiftKey || this.inputDisabled()) return;
    event.preventDefault();
    void this.chat.send();
  }
}
