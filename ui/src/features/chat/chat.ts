import { afterNextRender, afterRenderEffect, DestroyRef, ChangeDetectionStrategy, Component, computed, ElementRef, inject, viewChild } from '@angular/core';
import { KiButton, KiIcon, KiMarkdown, KiProgress } from '@kimen/angular';
import { agree, es, fill } from '../../copy/es';
import type { ChatTurn } from '../../engine/bindings';
import { clockOf, daysBefore } from '../../rules/time';
import { versionDay } from '../../rules/versions';
import { ChatStore } from '../../state/chat.store';
import { ChatComposer } from './composer';
import { ChatNotice } from './notice';
import { ChatProposalCard } from './proposal';

@Component({
  selector: 'vv-chat',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiIcon, KiMarkdown, KiProgress, ChatComposer, ChatNotice, ChatProposalCard],
  templateUrl: './chat.html',
  styleUrl: './chat.css',
})
export class Chat {
  protected readonly chat = inject(ChatStore);
  protected readonly copy = es.chat;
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
      destroy.onDestroy(() => observer.disconnect());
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

  protected choose(event: MouseEvent, id: string): void {
    event.preventDefault();
    this.chat.choose(id);
  }

  protected prompt(text: string): void {
    this.chat.setText(text);
    this.composer()?.focus();
  }
}
