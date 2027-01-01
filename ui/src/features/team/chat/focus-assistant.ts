import {
  afterNextRender, ChangeDetectionStrategy, Component, computed, DestroyRef, effect, ElementRef, inject, Injector, model, output, signal, untracked, viewChild,
} from '@angular/core';
import { KiButton, KiIcon, KiIconButton } from '@kimen/angular';
import { agree, es, fill } from '../../../copy/es';
import { besideFits } from '../../../rules/team/focus';
import { castOf, shortName } from '../../../rules/documents/preparation';
import { Copa } from '../../../shared/copa';
import { overlayOpen } from '../../../shared/overlay';
import { ChatStore } from '../../../state/team/chat.store';
import { CommentsStore } from '../../../state/review/comments.store';
import { ConnectionsStore } from '../../../state/team/connections.store';
import { EditorBridge } from '../../../state/writing/editor-bridge';
import { PreparationStore } from '../../../state/writing/preparation.store';
import { RootCatalogueStore } from '../../../state/roots/root-catalogue.store';
import { ChatComposer } from './composer';
import { followThread } from './follow';
import { ChatModelMenu } from './model-menu';
import { ChatTurns } from './turns';

/**
 * The AI in focus mode (Foco, FocoAsistente and FocoEstados): the mark at the right of the text, which nearly goes out while she
 * types, and the card that opens beside it with the same conversation as the panel. The text never moves for it, unless the card
 * does not fit beside: then it goes to the foot and the text ends above it.
 */
@Component({
  selector: 'vv-focus-assistant',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [ChatComposer, ChatModelMenu, ChatTurns, Copa, KiButton, KiIcon, KiIconButton],
  templateUrl: './focus-assistant.html',
  styleUrl: './focus-assistant.css',
  host: { '[class.foot]': 'open() && !beside()', '[class.quiet]': 'quiet()' },
})
export class FocusAssistant {
  protected readonly chat = inject(ChatStore);
  protected readonly connections = inject(ConnectionsStore);
  private readonly rootList = inject(RootCatalogueStore);
  private readonly comments = inject(CommentsStore);
  private readonly bridge = inject(EditorBridge);
  private readonly preparation = inject(PreparationStore);
  private readonly injector = inject(Injector);
  private readonly root = inject<ElementRef<HTMLElement>>(ElementRef);
  protected readonly copy = es.focus;
  /** Whether the card is open; without an AI, whether the way to connect one is. */
  readonly open = model(false);
  /** She is typing: this and the other controls of focus mode nearly go out, until the mouse moves. */
  readonly quiet = model(false);
  /** Escape, with nothing else left to close, or something to see where focus mode draws nothing. */
  readonly leave = output<void>();
  /** She wants the conversation in the panel, out of focus mode. */
  readonly toPanel = output<void>();
  /** An answer came while the card was closed. */
  protected readonly answered = signal(false);
  protected readonly beside = signal(true);
  private readonly composer = viewChild(ChatComposer);
  private readonly thread = viewChild<ElementRef<HTMLElement>>('thread');
  private readonly history = viewChild<ElementRef<HTMLElement>>('history');
  private readonly name = computed(() => es.settings.modelNames[this.chat.model()]);
  protected readonly card = computed(() => this.open() && !this.chat.noAi());
  protected readonly offer = computed(() => this.open() && this.chat.noAi());
  protected readonly state = computed(() => {
    if (this.chat.noAi()) return 'off';
    return this.chat.running() ? 'working' : 'rest';
  });
  protected readonly label = computed(() => {
    if (this.chat.noAi()) return this.copy.noAi;
    if (this.chat.running()) return fill(this.copy.thinking, { model: this.name() });
    if (!this.answered()) return fill(this.copy.talk, { model: this.name() });
    return this.chat.turn()?.stage === 'done' ? fill(this.copy.answered, { model: this.name() }) : es.chat.failed;
  });
  protected readonly quote = computed(() => this.chat.draft().selection?.quote ?? null);
  protected readonly empty = computed(() => !this.chat.current() && !this.quote() && !this.chat.loading() && !this.chat.loadFailed());
  private readonly level = computed(() => this.chat.branch()?.level);
  protected readonly intro = computed(() => this.aboutPlace(this.copy.intro));
  /** Three short questions to start from. One about what somebody knows needs somebody to ask about. */
  protected readonly starters = computed(() => {
    const roots = this.rootList.catalogue.hasValue() ? this.rootList.catalogue.value() : undefined;
    const person = castOf(this.preparation.context()?.roots ?? [], roots)[0];
    return [this.copy.starters.goOn, ...(person ? [fill(this.copy.starters.knows, { name: shortName(person.name, roots) })] : []), this.copy.starters.word];
  });
  protected readonly hint = computed(() => {
    if (this.quote()) return this.copy.quoteHint;
    const turn = this.chat.turn();
    const waiting = turn && [...turn.proposals.map(({ status }) => status), ...this.chat.proseCards(turn).map(({ card }) => card.comment.status)].includes('open');
    return waiting ? this.copy.answerHint : this.aboutPlace(this.copy.hint);
  });

  constructor() {
    followThread(() => this.thread()?.nativeElement, () => this.history()?.nativeElement);
    this.followAnswer();
    this.followAsked();
    this.listen();
    this.followRoom();
    effect(() => {
      if (this.card()) untracked(() => this.arrive());
    });
  }

  private aboutPlace(words: { masculine: string; feminine: string }): string {
    const level = this.level();
    return level ? fill(agree(words, level.gender), { noun: level.noun }) : es.chat.placeholder;
  }

  /** The mark, or ⌥⌘J: opens the card with the phrase she has selected, or closes it. */
  toggle(): void {
    if (this.open()) this.close();
    else this.open.set(true);
  }

  /** She goes back to her text, and the AI goes on with its answer. */
  close(): void {
    this.open.set(false);
    this.bridge.editor?.focusCaret();
  }

  protected suggest(text: string): void {
    this.chat.suggest(text);
    this.composer()?.focus();
  }

  private arrive(): void {
    this.answered.set(false);
    this.comments.showTab('chat');
    this.takeSelection();
    this.measure();
    afterNextRender(() => this.composer()?.focus(), { injector: this.injector });
  }

  /** The question goes about the phrase selected in the text; with none, about the whole of it. */
  private takeSelection(): void {
    const editor = this.bridge.editor;
    const selection = editor?.comments.selection();
    if (editor && selection) this.chat.about(selection.quote, editor.selection.tidyQuoted(selection.ranges));
  }

  /** The dot: an answer that ended while the card was closed, unless she stopped it herself. */
  private followAnswer(): void {
    let before = untracked(this.chat.running);
    effect(() => {
      const running = this.chat.running();
      const ended = before && !running;
      before = running;
      untracked(() => {
        if (running) this.answered.set(false);
        else if (ended && !this.card() && this.chat.turn()?.stage !== 'stopped') this.answered.set(true);
      });
    });
  }

  /** «Preguntar a la IA» of the selection's bar opens the card here, where there is no panel. */
  private followAsked(): void {
    let before = untracked(this.chat.composing);
    effect(() => {
      const asked = this.chat.composing();
      if (asked !== before) untracked(() => this.open.set(true));
      before = asked;
    });
  }

  /** What the mouse and the keys say, without waking the screen for each movement. */
  private listen(): void {
    const stop = new AbortController();
    const on = (event: string, heard: (event: Event) => void): void => document.addEventListener(event, heard, { signal: stop.signal });
    on('mousemove', () => {
      if (this.quiet()) this.quiet.set(false);
    });
    on('input', (event) => {
      if (this.ofText(event) && !this.quiet()) this.quiet.set(true);
    });
    // A menu that is open takes the key for itself, and by the time the key reaches the document it may be closed already.
    let free = false;
    document.addEventListener('keydown', () => (free = !overlayOpen()), { signal: stop.signal, capture: true });
    on('keydown', (event) => {
      if (free && (event as KeyboardEvent).key === 'Escape' && !(event as KeyboardEvent).isComposing) this.escape(event);
    });
    on('pointerup', (event) => this.reselect(event));
    on('keyup', (event) => this.reselect(event));
    window.addEventListener('resize', () => this.measure(), { signal: stop.signal });
    inject(DestroyRef).onDestroy(() => stop.abort());
  }

  /** Escape closes what is open here first, and then focus mode. */
  private escape(event: Event): void {
    event.preventDefault();
    if (this.open()) this.close();
    else this.leave.emit();
  }

  private ofText(event: Event): boolean {
    return event.target instanceof Node && Boolean(this.bridge.editor?.dom().contains(event.target));
  }

  /** With the card open, the phrase asked about is the one selected in the text, and none once she lets it go. */
  private reselect(event: Event): void {
    if (!this.card() || !this.ofText(event)) return;
    if (this.bridge.selected()) this.takeSelection();
    else if (this.quote()) this.chat.dropQuote();
  }

  /** At the foot, the card takes room from the text as it grows: the line she was writing stays above it. */
  private followRoom(): void {
    let taken = 0;
    const observer = new ResizeObserver(() => {
      const height = this.card() && !this.beside() ? this.root.nativeElement.offsetHeight : 0;
      if (height > taken) this.bridge.editor?.keepCaret(height - taken);
      taken = height;
    });
    observer.observe(this.root.nativeElement);
    inject(DestroyRef).onDestroy(() => observer.disconnect());
  }

  private measure(): void {
    const text = this.bridge.editor?.dom().getBoundingClientRect();
    if (text) this.beside.set(besideFits(text.right, window.innerWidth));
  }
}
