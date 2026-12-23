import { afterNextRender, afterRenderEffect, DestroyRef, ChangeDetectionStrategy, Component, computed, ElementRef, inject, signal, viewChild } from '@angular/core';
import {
  KiButton, KiConversation, KiIcon, KiIconButton, KiMarkdown, KiMenu, KiMenuItem, KiMessage, KiProgress, KiSuggestion, KiSuggestions,
} from '@kimen/angular';
import { agree, es, fill } from '../../copy/es';
import type { ChatTurn } from '../../engine/bindings';
import { clockOf, daysBefore } from '../../rules/time';
import { ChatPlacesStore } from '../../state/chat-places.store';
import { versionDay } from '../../rules/versions';
import { ChatStore } from '../../state/chat.store';
import { WorkStore } from '../../state/work.store';
import { ChatComposer } from './composer';
import { ChatHeader } from './header';
import { ChatNotice } from './notice';
import { ChatAnswerPlaces } from './places';
import { ChatProposalCard } from './proposal';

const NARROW = 480;

@Component({
  selector: 'vv-chat',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [
    KiButton, KiConversation, KiIcon, KiIconButton, KiMarkdown, KiMenu, KiMenuItem, KiMessage, KiProgress, KiSuggestion, KiSuggestions,
    ChatAnswerPlaces, ChatComposer, ChatHeader, ChatNotice, ChatProposalCard,
  ],
  templateUrl: './chat.html',
  styleUrl: './chat.css',
  host: { '[class.narrow]': 'narrow()' },
})
export class Chat {
  protected readonly chat = inject(ChatStore);
  protected readonly work = inject(WorkStore);
  private readonly places = inject(ChatPlacesStore);
  protected readonly copy = es.chat;
  protected readonly scrolled = signal(false);
  /** The panel is as narrow as Main draws it (340): the list of conversations becomes a menu. */
  protected readonly narrow = signal(false);
  private readonly root = inject<ElementRef<HTMLElement>>(ElementRef);
  protected readonly title = computed(() => this.chat.current()?.title ?? this.copy.newTitle);
  protected readonly empty = computed(() => !this.chat.current() && !this.chat.loading() && !this.chat.loadFailed() && !this.chat.disconnected());
  protected readonly branchPrompt = computed(() => {
    const level = this.chat.branch()?.level;
    return level ? fill(agree(this.copy.branchPrompt, level.gender), { noun: level.noun }) : '';
  });
  private readonly composer = viewChild(ChatComposer);
  private readonly thread = viewChild<ElementRef<HTMLElement>>('thread');

  private readonly history = viewChild.required<ElementRef<HTMLElement>>('history');

  constructor() {
    const destroy = inject(DestroyRef);
    let turnId: string | null = null;
    let previousBottom = 0;
    let previousIssue: ReturnType<ChatStore['issue']> = null;
    const follow = (newTurn = false): void => {
      const thread = this.thread()?.nativeElement;
      if (!thread) return;
      const bottom = thread.scrollHeight - thread.clientHeight;
      if (newTurn || thread.scrollTop >= Math.min(previousBottom, bottom) - 24) {
        thread.scrollTop = thread.scrollHeight;
      }
      previousBottom = bottom;
    };
    afterNextRender(() => {
      const observer = new ResizeObserver(() => follow());
      observer.observe(this.history().nativeElement);
      const width = new ResizeObserver(([entry]) => this.narrow.set((entry?.contentRect.width ?? 560) < NARROW));
      width.observe(this.root.nativeElement);
      destroy.onDestroy(() => { observer.disconnect(); width.disconnect(); });
    });
    afterRenderEffect(() => {
      const id = this.chat.turn()?.id ?? null;
      const issue = this.chat.issue();
      follow(id !== turnId || (issue !== null && issue !== previousIssue));
      turnId = id;
      previousIssue = issue;
    });
  }

  protected when(iso: string): string {
    const at = Date.parse(iso) / 1000;
    const now = Date.now() / 1000;
    return daysBefore(at, now) === 0 ? es.versions.now : versionDay(at, now);
  }

  protected context(turn: ChatTurn): string {
    return fill(turn.stage === 'thinking' ? this.copy.reading : this.copy.read, { context: turn.reading.join(' · ') });
  }

  protected limitText(at: number | null): string {
    return at ? fill(this.copy.limitReset, { time: clockOf(at).time }) : this.copy.limitBody;
  }

  protected onScroll(): void {
    this.scrolled.set((this.thread()?.nativeElement.scrollTop ?? 0) > 0);
  }

  protected choose(event: MouseEvent, id: string): void {
    event.preventDefault();
    this.chat.choose(id);
  }

  /**
   * A link inside an answer never moves the window: an id of the work opens in the app, and nothing else is followed.
   * The link lives in Kimen's shadow tree, so it is read from the event's path.
   */
  protected followLink(event: Event, turnId: string): void {
    const link = event.composedPath().find((target): target is HTMLAnchorElement => target instanceof HTMLAnchorElement);
    if (!link) return;
    event.preventDefault();
    if (event.type === 'click') this.places.openLink(turnId, link.getAttribute('href') ?? '');
  }

  /** «Acciones de “La campana”»: the name of a conversation's «⋯». */
  protected rowLabel(title: string): string {
    return fill(this.copy.rowActions, { title });
  }

  /** What a conversation's «⋯» chose: for now, deleting it. */
  protected rowAction(event: Event, id: string): void {
    const { value } = (event as CustomEvent<{ value: string }>).detail;
    if (value === 'delete') void this.chat.deleteConversation(id);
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
