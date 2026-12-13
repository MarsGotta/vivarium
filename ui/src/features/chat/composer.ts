import { afterRenderEffect, ChangeDetectionStrategy, Component, computed, ElementRef, inject, viewChild } from '@angular/core';
import { KiButton, KiIcon, KiIconButton, KiPromptInput } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import { clockOf } from '../../rules/time';
import { DictateButton } from '../dictation';
import { ChatStore } from '../../state/chat.store';

@Component({
  selector: 'vv-chat-composer',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [DictateButton, KiButton, KiIcon, KiIconButton, KiPromptInput],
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
    const model = es.settings.modelNames[this.chat.model()];
    return reset ? fill(this.copy.returns, { model, time: clockOf(reset).time }) : fill(this.copy.limit, { model });
  });
  private readonly input = viewChild<ElementRef<HTMLElement>>('input');

  constructor() {
    afterRenderEffect(() => {
      if (this.chat.draft().selection) this.focus();
    });
  }

  protected dropQuote(): void {
    this.chat.dropQuote();
    this.focus();
  }

  /** Backspace in an empty input takes the quote off, as it takes off a chip in other fields. */
  protected backspace(event: Event): void {
    if ((event as KeyboardEvent).key !== 'Backspace' || !this.chat.draft().selection || this.chat.draft().text) return;
    event.preventDefault();
    this.chat.dropQuote();
  }

  focus(): void {
    this.input()?.nativeElement.shadowRoot?.querySelector('textarea')?.focus();
  }
}
