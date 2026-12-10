import {
  ChangeDetectionStrategy,
  Component,
  DestroyRef,
  ElementRef,
  Injector,
  afterNextRender,
  computed,
  effect,
  inject,
  signal,
  untracked,
  viewChild,
} from '@angular/core';
import { KiBadge, KiButton, KiIcon, KiIconButton, KiTooltip } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import { ProseEditor } from '../../editor/prose-editor';
import { badgeWord } from '../../rules/phrases';
import { CommentsStore } from '../../state/comments.store';
import { EditorBridge } from '../../state/editor-bridge';
import { ListenStore } from '../../state/listen.store';
import { NormStore } from '../../state/norm.store';
import { type Reading, WorkStore } from '../../state/work.store';
import { ListenPlayer } from './listen-player';
import { ResumeSection } from './resume-section';
import { VersionProse } from './version-prose';

/**
 * The editor: the branch's title and status above its prose, which is edited in place, and above
 * them what opening the work offers to pick up, while it does. While the author reads a version of
 * the branch, a bar and the version's prose cover the editor, which keeps everything it holds.
 */
@Component({
  selector: 'vv-editor-pane',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiBadge, KiButton, KiIcon, KiIconButton, KiTooltip, ListenPlayer, ResumeSection, VersionProse],
  templateUrl: './editor-pane.html',
  styleUrl: './editor-pane.css',
  host: { '(document:keydown)': 'listenShortcut($event)' },
})
export class EditorPane {
  private readonly store = inject(WorkStore);
  private readonly comments = inject(CommentsStore);
  private readonly norm = inject(NormStore);
  protected readonly listen = inject(ListenStore);
  private readonly bridge = inject(EditorBridge);
  private readonly injector = inject(Injector);
  private readonly host = viewChild.required<ElementRef<HTMLElement>>('host');
  private readonly pane = viewChild.required<ElementRef<HTMLElement>>('pane');
  private readonly scroller = viewChild.required<ElementRef<HTMLElement>>('scroller');
  private readonly player = viewChild.required('player', { read: ElementRef<HTMLElement> });
  protected readonly listenCopy = es.listen;
  protected readonly commentCopy = es.comments;
  private readonly selection = signal<{ top: number; left: number; comment: boolean; listen: boolean } | null>(null);
  private prose: ProseEditor | null = null;
  private readonly editorReady = signal(false);
  private focused = 0;

  protected readonly view = this.store.current;
  protected readonly resuming = computed(() => this.store.resume() !== null);
  protected readonly reading = this.store.reading;
  protected readonly editorBusy = this.store.editorBusy;
  protected readonly listening = computed(() => this.listen.session() !== null);
  protected readonly canListen = computed(() => Boolean(this.view()?.publishable && !this.reading() && this.listen.voice()));
  protected readonly visibleSelection = computed(() => {
    const point = this.selection();
    if (!point || this.reading()) return null;
    const listen = point.listen && this.canListen();
    return point.comment || listen ? { ...point, listen } : null;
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
    inject(DestroyRef).onDestroy(() => this.stop());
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
      onSelection: () => this.positionSelection(),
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
        if (this.listening()) return;
        this.norm.close();
        this.comments.select(id);
      },
    });
    this.bridge.editor = this.prose;
    const loaded = this.store.loaded();
    if (loaded) this.prose.load(loaded.view.blocks);
    this.prose.showComments(this.store.commentCards() ?? [], this.store.activeComment());
    this.editorReady.set(true);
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

  protected startListen(selectionOnly: boolean): void {
    if (!this.prose || !this.canListen() || this.store.editorBusy()) return;
    this.selection.set(null);
    void this.listen.begin(this.prose, selectionOnly);
  }

  protected listenShortcut(event: KeyboardEvent): void {
    if (!isListenShortcut(event)) return;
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
      left: Math.max(0, Math.min(selected.left - rect.left, rect.width - (this.canListen() ? 222 : 126))),
      comment: Boolean(prose.commentSelection()),
      listen: Boolean(prose.listenSentences(prose.listenSelection()).length),
    });
  }

  private stop(): void {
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
