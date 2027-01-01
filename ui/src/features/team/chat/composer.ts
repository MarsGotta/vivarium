import { afterRenderEffect, booleanAttribute, ChangeDetectionStrategy, Component, computed, ElementRef, inject, input, viewChild } from '@angular/core';
import { KiButton, KiIcon, KiIconButton, KiPromptInput } from '@kimen/angular';
import { es, fill } from '../../../copy/es';
import { clockOf } from '../../../rules/time';
import { DictateButton } from '../../language';
import { ChatSpot } from '../../../state/team/chat-spot';
import { ChatStore } from '../../../state/team/chat.store';
import { OpenWorkStore } from '../../../state/tree/open-work.store';
import { ChatModelMenu } from './model-menu';

@Component({
  selector: 'vv-chat-composer',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [ChatModelMenu, DictateButton, KiButton, KiIcon, KiIconButton, KiPromptInput],
  templateUrl: './composer.html',
  styleUrl: './composer.css',
  host: {
    '[class.brief]': 'brief()', '[class.wide]': 'wide()',
    '(keyup)': 'noteCaret()', '(pointerup)': 'noteCaret()', '(focusout)': 'noteCaret()', '(input)': 'noteCaret()',
  },
})
export class ChatComposer {
  protected readonly chat = inject(ChatStore);
  private readonly openWork = inject(OpenWorkStore);
  private readonly spot = inject(ChatSpot);
  protected readonly copy = es.chat;
  protected readonly privateNote = es.dictation.privateNote;
  /** The one line of the card of focus mode, which says elsewhere what the question is about. */
  readonly brief = input(false, { transform: booleanAttribute });
  /** The whole window: two lines, with the model that answers in the row of the buttons. */
  readonly wide = input(false, { transform: booleanAttribute });
  readonly hint = input<string>();
  protected readonly thinking = computed(() => this.chat.turn()?.stage === 'thinking');
  /** The part the question is about; the window, with no tree beside it, names it with its chapter's number: «8 (III)». */
  protected readonly branchLabel = computed(() => {
    const branch = this.chat.branch();
    const code = this.wide() ? this.openWork.work()?.nodes.find((node) => node.id === branch?.id)?.code : undefined;
    return branch ? fill(this.copy.at, { branch: code ?? branch.label }) : '';
  });
  protected readonly waiting = computed(() => this.thinking() && !this.chat.turn()?.answer);
  protected readonly usageLimit = computed(() => this.chat.turn()?.stage === 'usageLimit');
  protected readonly returns = computed(() => {
    const reset = this.chat.turn()?.resetAt;
    const model = es.settings.modelNames[this.chat.model()];
    return reset ? fill(this.copy.returns, { model, time: clockOf(reset).time }) : fill(this.copy.limit, { model });
  });
  private readonly input = viewChild<string, ElementRef<HTMLElement>>('input', { read: ElementRef });
  /** The «Detener» that is drawn, which goes with the reply it stops. */
  private readonly halt = viewChild<string, ElementRef<HTMLElement>>('halt', { read: ElementRef });
  /** Whether the keys are on it: WebKit says nothing when it goes with them. */
  protected onStop = false;

  constructor() {
    afterRenderEffect(() => {
      if (!this.brief() && (this.chat.draft().selection || this.chat.composing() > 0)) this.focus();
    });
    let before = this.chat.resumed();
    afterRenderEffect(() => {
      const now = this.chat.resumed();
      if (now !== before) void this.resume();
      before = now;
    });
    afterRenderEffect(() => {
      this.halt();
      if (!this.onStop) return;
      this.onStop = false;
      void this.resume();
    });
  }

  /** As after Kimen's own stop, which this one stands for, the field takes the keys. */
  protected stop(): void {
    void this.chat.stop();
    this.focus();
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

  protected dropPart(): void {
    this.chat.dropPart();
    this.focus();
  }

  focus(): void {
    this.field()?.focus();
  }

  /** The field takes the keys with the caret where she had it, in the place that showed the conversation before this one. */
  async resume(): Promise<void> {
    const input = this.input()?.nativeElement as (HTMLElement & { componentOnReady?: () => Promise<unknown> }) | undefined;
    await input?.componentOnReady?.();
    const field = this.field();
    field?.focus();
    const at = this.spot.caret;
    if (field && at?.text === field.value) field.setSelectionRange(at.start, at.end);
  }

  protected noteCaret(): void {
    const field = this.field();
    if (field) this.spot.caret = { text: field.value, start: field.selectionStart, end: field.selectionEnd };
  }

  private field(): HTMLTextAreaElement | null {
    return this.input()?.nativeElement.shadowRoot?.querySelector('textarea') ?? null;
  }
}
