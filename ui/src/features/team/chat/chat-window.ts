import {
  afterNextRender, ChangeDetectionStrategy, Component, computed, DestroyRef, ElementRef, inject, Injector, output, viewChild,
} from '@angular/core';
import { KiButton, KiIcon, KiIconButton, KiTooltip } from '@kimen/angular';
import { agree, es, fill } from '../../../copy/es';
import { namedInQuestion, nextToPlan } from '../../../rules/team/conversations';
import { focusSoon } from '../../../rules/focus-soon';
import { overlayOpen } from '../../../shared/overlay';
import { NoticeColumn } from '../../base';
import { Wait } from '../../../shared/wait';
import { ChatList } from '../../../state/team/chat-list';
import { ChatStore } from '../../../state/team/chat.store';
import { ConnectionsStore } from '../../../state/team/connections.store';
import { EditorSessionStore } from '../../../state/writing/editor-session.store';
import { OpenWorkStore } from '../../../state/tree/open-work.store';
import { ChatComposer } from './composer';
import { ConversationList } from './conversation-list';
import { ConversationPick } from './conversation-pick';
import { ConversationRemoval } from './conversation-removal';
import { followThread } from './follow';
import { ChatTurns } from './turns';

/**
 * The chat at the whole window (ChatVentana, ChatVentanaPlegado, ChatVentanaEstados): the same conversation as the panel, at the
 * words she was at and with what she was writing, in a column of its own with the list of conversations at its left.
 */
@Component({
  selector: 'vv-chat-window',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [ChatComposer, ChatTurns, ConversationList, ConversationPick, ConversationRemoval, KiButton, KiIcon, KiIconButton, KiTooltip, NoticeColumn, Wait],
  templateUrl: './chat-window.html',
  styleUrl: './chat-window.css',
  host: { '[class.over]': 'list.narrow() && list.shown()' },
})
export class ChatWindow {
  /** «Volver al panel», or Escape with nothing else left to close. */
  readonly leave = output();
  protected readonly chat = inject(ChatStore);
  protected readonly list = inject(ChatList);
  protected readonly connections = inject(ConnectionsStore);
  private readonly session = inject(EditorSessionStore);
  private readonly openWork = inject(OpenWorkStore);
  private readonly injector = inject(Injector);
  protected readonly copy = es.chat.whole;
  protected readonly title = computed(() => this.chat.current()?.title ?? es.chat.newTitle);
  protected readonly empty = computed(() => !this.chat.current() && !this.chat.opening() && !this.chat.loadFailed());
  /** Three questions to start from, in the words of the work's kit: each needs what it asks about to exist. */
  protected readonly starters = computed(() => {
    const work = this.openWork.work();
    if (!work || this.chat.noAi()) return [];
    const part = work.nodes.find((node) => node.id === this.session.current()?.id);
    const planned = nextToPlan(work.nodes, part?.id ?? null);
    return [
      ...(part ? [fill(this.copy.goOn, { part: part.code })] : []),
      ...(planned ? [fill(agree(this.copy.plan, planned.level.gender), { place: namedInQuestion(planned) })] : []),
      ...(work.storyTime ? [this.copy.threads] : []),
    ];
  });
  private readonly composer = viewChild(ChatComposer);
  private readonly thread = viewChild.required<ElementRef<HTMLElement>>('thread');
  private readonly history = viewChild.required<ElementRef<HTMLElement>>('history');
  private readonly conversations = viewChild(ConversationList);
  private readonly unfolds = viewChild<string, ElementRef<HTMLElement>>('unfolds', { read: ElementRef });
  protected readonly follower = followThread(() => this.thread().nativeElement, () => this.history().nativeElement);

  constructor() {
    this.listen();
    afterNextRender(() => void this.composer()?.resume());
  }

  protected choose(id: string | null): void {
    this.chat.choose(id);
    this.list.leave();
    if (id === null) this.composer()?.focus();
  }

  /** The button she pressed goes with the list, or comes with it: the keys stay on the one that undoes it. */
  protected fold(): void {
    this.list.toggle();
    afterNextRender(() => (this.list.shown() ? this.conversations()?.focus() : focusSoon(() => this.unfolds()?.nativeElement)), { injector: this.injector });
  }

  /** A suggestion fills the composer, and she sends it: nothing goes by itself. */
  protected suggest(text: string): void {
    this.chat.suggest(text);
    this.composer()?.focus();
  }

  protected toEnd(): void {
    this.follower.toEnd();
    this.composer()?.focus();
  }

  private listen(): void {
    const stop = new AbortController();
    // A menu that is open takes the key for itself, and by the time the key reaches the document it may be closed already.
    let free = false;
    document.addEventListener('keydown', () => (free = !overlayOpen()), { signal: stop.signal, capture: true });
    document.addEventListener('keydown', (event) => {
      if (!free || event.key !== 'Escape' || event.isComposing || event.defaultPrevented) return;
      event.preventDefault();
      if (!this.list.leave()) this.leave.emit();
    }, { signal: stop.signal });
    inject(DestroyRef).onDestroy(() => stop.abort());
  }
}
