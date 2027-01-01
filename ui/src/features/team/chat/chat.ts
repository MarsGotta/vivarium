import { afterNextRender, DestroyRef, ChangeDetectionStrategy, Component, computed, ElementRef, inject, Injector, signal, viewChild } from '@angular/core';
import { KiButton, KiIcon, KiIconButton, KiSuggestion, KiSuggestions } from '@kimen/angular';
import { agree, es, fill } from '../../../copy/es';
import { focusSoon } from '../../../rules/focus-soon';
import { ChatStore } from '../../../state/team/chat.store';
import { LayoutStore } from '../../../state/shell/layout.store';
import { OpenWorkStore } from '../../../state/tree/open-work.store';
import { ChatComposer } from './composer';
import { ConversationRemoval } from './conversation-removal';
import { ConversationRow } from './conversation-row';
import { followThread } from './follow';
import { ChatHeader } from './header';
import { ChatTurns } from './turns';

const NARROW = 480;

@Component({
  selector: 'vv-chat',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [ChatComposer, ChatHeader, ChatTurns, ConversationRemoval, ConversationRow, KiButton, KiIcon, KiIconButton, KiSuggestion, KiSuggestions],
  templateUrl: './chat.html',
  styleUrl: './chat.css',
  host: { '[class.narrow]': 'narrow()' },
})
export class Chat {
  protected readonly chat = inject(ChatStore);
  protected readonly openWork = inject(OpenWorkStore);
  private readonly layout = inject(LayoutStore);
  protected readonly copy = es.chat;
  protected readonly scrolled = signal(false);
  /** The panel is as narrow as Main draws it (340): the list of conversations becomes a menu. */
  private readonly tight = signal(false);
  /** She folded the list, here or in the whole window, and there is room for it. */
  protected readonly folded = computed(() => !this.tight() && !this.layout.conversations() && this.chat.listed().length > 0);
  protected readonly narrow = computed(() => this.tight() || !this.layout.conversations() || !this.chat.listed().length);
  private readonly root = inject<ElementRef<HTMLElement>>(ElementRef);
  protected readonly title = computed(() => this.chat.current()?.title ?? this.copy.newTitle);
  protected readonly empty = computed(() => !this.chat.current() && !this.chat.loading() && !this.chat.loadFailed() && !this.chat.disconnected());
  protected readonly branchPrompt = computed(() => {
    const level = this.chat.branch()?.level;
    return level ? fill(agree(this.copy.branchPrompt, level.gender), { noun: level.noun }) : '';
  });
  private readonly injector = inject(Injector);
  private readonly composer = viewChild(ChatComposer);
  private readonly thread = viewChild<ElementRef<HTMLElement>>('thread');

  private readonly history = viewChild.required<ElementRef<HTMLElement>>('history');

  constructor() {
    const destroy = inject(DestroyRef);
    followThread(() => this.thread()?.nativeElement, () => this.history().nativeElement);
    afterNextRender(() => {
      const width = new ResizeObserver(([entry]) => this.tight.set((entry?.contentRect.width ?? 560) < NARROW));
      width.observe(this.root.nativeElement);
      destroy.onDestroy(() => width.disconnect());
    });
  }

  /** Folds the list away or brings it back, and the button that takes the other's place has the keys. */
  protected showList(shown: boolean): void {
    this.layout.showConversations(shown);
    const other = shown ? 'nav .fold' : 'vv-chat-header .unfold';
    afterNextRender(() => focusSoon(() => this.root.nativeElement.querySelector<HTMLElement>(other)), { injector: this.injector });
  }

  protected onScroll(): void {
    this.scrolled.set((this.thread()?.nativeElement.scrollTop ?? 0) > 0);
  }

  /** A suggestion fills the composer, and the author sends it: nothing goes by itself. */
  protected suggested(event: Event): void {
    event.preventDefault();
    this.prompt((event as CustomEvent<{ text: string }>).detail.text);
  }

  protected prompt(text: string): void {
    this.chat.suggest(text);
    this.composer()?.focus();
  }
}
