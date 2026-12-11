import {
  ChangeDetectionStrategy,
  Component,
  type ComponentRef,
  ViewContainerRef,
  DestroyRef,
  ElementRef,
  Injector,
  Renderer2,
  afterNextRender,
  computed,
  effect,
  inject,
  input,
  output,
  signal,
  untracked,
  viewChild,
} from '@angular/core';
import { KiBadge, KiButton, KiIcon } from '@kimen/angular';
import type { Preparation } from '../../engine/bindings';
import { Engine } from '../../engine/engine.service';
import { es, fill } from '../../copy/es';
import { ProseEditor } from '../../editor/prose-editor';
import { badgeWord } from '../../rules/phrases';
import { ChatStore } from '../../state/chat.store';
import { CommentsStore } from '../../state/comments.store';
import { DraftStore } from '../../state/draft.store';
import { EditorBridge } from '../../state/editor-bridge';
import { ListenStore } from '../../state/listen.store';
import { NormStore } from '../../state/norm.store';
import { SpellingStore } from '../../state/spelling.store';
import { type Reading, WorkStore } from '../../state/work.store';
import { DraftCard } from './draft-card';
import { DraftNotice } from './draft-notice';
import { ListenPlayer } from './listen-player';
import { MentionController } from './mention-controller';
import { MentionOverlay } from './mention-overlay';
import { EditorActions } from './editor-actions';
import { PrepareCard } from './prepare-card';
import { PlannedDate } from './planned-date';
import { ResumeSection } from './resume-section';
import { SpellingMenu } from './spelling-menu';
import { VersionProse } from './version-prose';

/**
 * The editor: the branch's title and status above its prose, which is edited in place, and above
 * them what opening the work offers to pick up, while it does. While the author reads a version of
 * the branch, a bar and the version's prose cover the editor, which keeps everything it holds.
 */
@Component({
  selector: 'vv-editor-pane',
  changeDetection: ChangeDetectionStrategy.OnPush,
  providers: [MentionController],
  imports: [KiBadge, KiButton, KiIcon, DraftNotice, EditorActions, ListenPlayer, MentionOverlay, PlannedDate, PrepareCard, ResumeSection, SpellingMenu, VersionProse],
  templateUrl: './editor-pane.html',
  styleUrl: './editor-pane.css',
  host: {
    '(document:keydown)': 'listenShortcut($event)',
    '(document:keydown.escape)': 'mentions.escape()',
    '(document:pointerdown)': 'closeMentionOutside($event)',
  },
})
export class EditorPane {
  readonly focusedMode = input(false);
  readonly focusRequested = output();
  private readonly engine = inject(Engine);
  private readonly preparation = signal<{ branchId: string; context: Preparation } | null>(null);
  protected readonly prepareContext = computed(() => {
    const current = this.preparation();
    return current?.branchId === this.view()?.id && !this.listening() && !this.resuming() &&
      this.view()?.status !== 'published' ? current?.context ?? null : null;
  });

  private readonly store = inject(WorkStore);
  private readonly comments = inject(CommentsStore);
  private readonly norm = inject(NormStore);
  private readonly spelling = inject(SpellingStore);
  private readonly spellingMenu = viewChild(SpellingMenu);
  protected readonly drafts = inject(DraftStore);
  private readonly draftOutlet = viewChild.required('draftOutlet', { read: ViewContainerRef });
  private draftCard: ComponentRef<DraftCard> | null = null;
  private readonly proseRevision = signal(0);
  protected readonly mentions = inject(MentionController);
  protected readonly listen = inject(ListenStore);
  private readonly bridge = inject(EditorBridge);
  private readonly injector = inject(Injector);
  private readonly renderer = inject(Renderer2);
  private readonly destroy = inject(DestroyRef);
  private readonly host = viewChild.required<ElementRef<HTMLElement>>('host');
  private readonly pane = viewChild.required<ElementRef<HTMLElement>>('pane');
  private readonly scroller = viewChild.required<ElementRef<HTMLElement>>('scroller');
  private readonly player = viewChild.required('player', { read: ElementRef<HTMLElement> });
  protected readonly listenCopy = es.listen;
  protected readonly commentCopy = es.comments;
  protected readonly chatCopy = es.chat;
  protected readonly voiceCopy = es.voice;
  protected readonly voiceNotice = signal<string | null>(null);
  private noticeTimer: ReturnType<typeof setTimeout> | undefined;
  private readonly chat = inject(ChatStore);
  private readonly selection = signal<{ top: number; left: number; comment: boolean; listen: boolean } | null>(null);
  private prose: ProseEditor | null = null;
  private readonly editorReady = signal(false);
  private readonly mentionSerial = signal(0);
  private focused = 0;

  protected readonly view = this.store.current;
  protected readonly resuming = computed(() => this.store.resume() !== null);
  protected readonly reading = this.store.reading;
  protected readonly editorBusy = this.store.editorBusy;
  protected readonly listening = computed(() => this.listen.session() !== null);
  protected readonly showMentionOverlay = computed(() => !this.focusedMode() && !this.reading() && !this.listening());
  protected readonly canListen = computed(() => Boolean(this.view()?.publishable && !this.reading() && this.listen.voice()));
  protected readonly showActions = computed(() => Boolean(this.view() && !this.listening() && !this.reading() && !this.focusedMode()));
  protected readonly showHeading = computed(() => this.focusedMode() ? null : this.view());
  protected readonly listenError = computed(() => this.focusedMode() ? null : this.listen.error());
  protected readonly visibleSelection = computed(() => {
    const point = this.selection();
    if (!point || this.reading() || this.focusedMode()) return null;
    const listen = point.listen && this.canListen();
    const ask = point.comment && this.chat.connection.connected();
    return point.comment || listen ? { ...point, listen, ask } : null;
  });
  protected readonly canStart = computed(() => {
    this.store.editSerial();
    return this.editorReady() && this.canListen() && Boolean(this.prose?.hasListenText());
  });
  protected readonly listenTrail = computed(() => {
    const trail = this.view()?.trail.slice(0, -1).join(es.titleBar.crumbSeparator);
    return trail ? fill(this.listenCopy.trail, { trail }) : this.listenCopy.branch;
  });
  protected readonly readingTime = computed(() =>
    fill(this.listenCopy.readingTime, { minutes: String(this.store.readingMinutes() ?? 1) }),
  );
  protected readonly copy = es.versions;
  protected readonly badge = computed(() => {
    const view = this.view();
    return view ? badgeWord(view.status, view.level) : null;
  });

  constructor() {
    afterNextRender(() => this.start());
    effect(() => {
      const serial = this.store.focusSerial();
      untracked(() => this.focusOn(serial));
    });
    effect(() => {
      if (this.reading() || this.store.conflict()) untracked(() => this.listen.stop());
    });
    effect(() => {
      const ranges = this.chat.quotedRanges();
      if (this.editorReady()) this.prose?.showChatSelection(ranges);
    });
    this.followDraft();
    this.trackSpelling();
    this.followMentions();
    this.followPreparation();
    this.followMentionDestination();
    this.destroy.onDestroy(() => this.stop());
  }

  private followDraft(): void {
    effect(() => {
      const active = this.drafts.active();
      const snapshot = this.drafts.through();
      const cursor = snapshot?.cursor ?? null;
      this.store.loaded();
      if (!this.editorReady() || !this.prose) return;
      untracked(() => {
        if (active) {
          this.draftCard ??= this.draftOutlet().createComponent(DraftCard);
          this.prose?.showDraft(this.draftCard.location.nativeElement as HTMLElement, cursor, snapshot?.stale);
        } else {
          this.prose?.showDraft(null, null);
          this.draftCard?.destroy();
          this.draftCard = null;
        }
      });
    });
  }

  private followPreparation(): void {
    effect((onCleanup) => {
      const current = this.view();
      const work = this.store.work();
      this.store.savedRevision();
      this.mentions.rulesRevision();
      if (!current || !work || current.status === 'published') return;
      let active = true;
      onCleanup(() => { active = false; });
      void this.engine.branchPreparation(work.id, current.id).then((context) => {
        if (active) this.preparation.set(context ? { branchId: current.id, context } : null);
      }).catch(() => undefined);
    });
  }

  private followMentionDestination(): void {
    effect(() => {
      const to = this.store.mentionDestination();
      if (this.editorReady() && to && to.loaded === this.store.loaded()) {
        untracked(() => this.prose?.goToMention(to.row));
        this.store.mentionDestination.set(null);
      }
    });
  }

  private followMentions(): void {
    effect(() => {
      const loaded = this.store.loaded();
      const work = this.store.work();
      this.mentionSerial();
      if (!this.editorReady() || !this.prose || !work || !loaded) return;
      const editor = this.prose;
      untracked(() => this.mentions.update(editor, work.id, loaded));
    });
  }

  protected closeMentionOutside(event: PointerEvent): void {
    if (!(event.target instanceof Element)) return;
    if (event.target.closest('vv-mention-overlay, [data-mention]')) return;
    this.mentions.close();
  }

  protected back(): void {
    this.store.backToNow();
  }

  protected recover(): void {
    void this.store.recover();
  }

  /** What says why the version being read cannot be read or recovered. */
  protected words(issue: NonNullable<Reading['issue']>): string {
    return issue === 'unreadable' ? this.copy.unreadable : this.copy.notRestored;
  }

  private start(): void {
    this.prose = new ProseEditor({
      element: this.host().nativeElement,
      label: es.editor.label,
      placeholder: es.editor.placeholder,
      onEdit: () => this.store.edited(),
      mentionsChanged: () => this.mentionSerial.update((serial) => serial + 1),
      onSelection: () => this.positionSelection(),
      spelling: {
        open: (target) => {
          if (this.focusedMode()) return;
          this.mentions.close();
          this.spellingMenu()?.open(target);
        },
        edited: (loaded) => {
          if (loaded) this.spelling.reset();
          else this.spelling.invalidate();
          this.spellingMenu()?.dismiss();
          this.proseRevision.update((revision) => revision + 1);
        },
      },
      listen: {
        reset: () => this.listen.stop(),
        edited: () => this.listen.edited(),
        jump: (position, offset) => this.listen.jump(position, offset),
        viewport: () => ({
          scroller: this.scroller().nativeElement,
          player: this.player().nativeElement.firstElementChild,
        }),
      },
      onComment: (id) => {
        if (this.focusedMode() || this.listening()) return;
        this.norm.close();
        this.comments.select(id);
      },
    });
    this.listenForMentions();
    this.bridge.editor = this.prose;
    const loaded = this.store.loaded();
    if (loaded) this.prose.load(loaded.view.blocks);
    this.prose.showComments(this.store.commentCards() ?? [], this.store.activeComment());
    this.editorReady.set(true);
  }

  private listenForMentions(): void {
    const host = this.host().nativeElement;
    const listen = (event: string, handler: (event: Event) => void): void => {
      this.destroy.onDestroy(this.renderer.listen(host, event, (detail: Event) => {
        if (!this.focusedMode()) handler(detail);
      }));
    };
    listen('mouseover', (event) => this.mentions.show(event));
    listen('mouseout', () => this.mentions.leave());
    listen('focusin', (event) => this.mentions.show(event));
    listen('focusout', () => this.mentions.leave());
    listen('click', (event) => {
      if (!this.listening()) this.mentions.open(event);
    });
    listen('contextmenu', (event) => this.mentions.show(event, true));
    listen('keydown', (event) => {
      if (event instanceof KeyboardEvent) this.mentions.onKey(event);
    });
  }

  protected preserveSelection(event: PointerEvent): void {
    event.preventDefault();
  }

  protected comment(): void {
    const selection = this.prose?.commentSelection();
    if (!selection) return;
    this.listen.stop();
    this.norm.close();
    this.comments.begin(selection.quote, selection.ranges);
    this.selection.set(null);
  }

  protected ask(): void {
    const selection = this.prose?.commentSelection();
    if (!selection || !this.chat.connection.connected()) return;
    this.listen.stop();
    this.norm.close();
    this.chat.ask(selection.quote, selection.ranges);
    this.selection.set(null);
  }

  protected async markVoice(): Promise<void> {
    const selection = this.prose?.commentSelection();
    const work = this.store.work();
    const view = this.view();
    if (!selection || !work || !view) return;
    this.selection.set(null);
    let message: string = this.voiceCopy.added;
    try {
      await this.engine.markVoice(work.id, view.id, selection.quote);
    } catch {
      message = this.voiceCopy.markFailed;
    }
    this.voiceNotice.set(message);
    clearTimeout(this.noticeTimer);
    this.noticeTimer = setTimeout(() => this.voiceNotice.set(null), 5000);
  }

  protected startListen(selectionOnly: boolean): void {
    if (!this.prose || !this.canListen() || this.store.editorBusy()) return;
    this.selection.set(null);
    void this.listen.begin(this.prose, selectionOnly);
  }

  protected listenShortcut(event: KeyboardEvent): void {
    if (this.focusedMode() || !isListenShortcut(event)) return;
    if (!this.canStart() || this.pane().nativeElement.closest('[inert]') || this.store.conflict()) return;
    event.preventDefault();
    this.startListen(false);
  }

  protected positionSelection(): void {
    const prose = this.prose;
    const selected = prose?.selectionPoint();
    if (!prose || !selected) {
      this.selection.set(null);
      return;
    }
    const pane = (this.listening() ? this.scroller() : this.pane()).nativeElement;
    const rect = pane.getBoundingClientRect();
    this.selection.set({
      top: Math.max(0, selected.top - rect.top + pane.scrollTop - 38),
      left: Math.max(0, Math.min(selected.left - rect.left, rect.width - (this.canListen() ? 222 : 126) - 96 - (this.chat.connection.connected() ? 140 : 0))),
      comment: Boolean(prose.commentSelection()),
      listen: Boolean(prose.listenSentences(prose.listenSelection()).length),
    });
  }

  private trackSpelling(): void {
    effect((onCleanup) => {
      this.proseRevision();
      const rules = this.mentions.rulesRevision();
      const work = this.store.work();
      if (!this.editorReady() || !this.prose || !work || !this.view() || this.reading()) return;
      onCleanup(this.spelling.refresh(this.prose, work.id, rules));
    });
  }

  protected focusProse(): void {
    this.prose?.focusCaret();
  }

  private stop(): void {
    clearTimeout(this.noticeTimer);
    this.spelling.reset();
    this.listen.stop();
    this.bridge.editor = null;
    this.prose?.destroy();
    this.prose = null;
  }

  private focusOn(serial: number): void {
    if (serial <= this.focused) return;
    this.focused = serial;
    afterNextRender(() => this.prose?.focus(), { injector: this.injector });
  }
}


function isListenShortcut(event: KeyboardEvent): boolean {
  return event.metaKey && event.altKey && !event.shiftKey && !event.ctrlKey && !event.repeat && !event.isComposing
    && (event.code === 'KeyL' || event.key.toLowerCase() === 'l');
}
