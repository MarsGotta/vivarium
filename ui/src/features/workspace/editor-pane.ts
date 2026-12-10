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
import { KiBadge, KiButton, KiIcon } from '@kimen/angular';
import { es } from '../../copy/es';
import { ProseEditor } from '../../editor/prose-editor';
import { badgeWord } from '../../rules/phrases';
import { CommentsStore } from '../../state/comments.store';
import { EditorBridge } from '../../state/editor-bridge';
import { NormStore } from '../../state/norm.store';
import { type Reading, WorkStore } from '../../state/work.store';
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
  imports: [KiBadge, KiButton, KiIcon, ResumeSection, VersionProse],
  templateUrl: './editor-pane.html',
  styleUrl: './editor-pane.css',
})
export class EditorPane {
  private readonly store = inject(WorkStore);
  private readonly comments = inject(CommentsStore);
  private readonly norm = inject(NormStore);
  private readonly bridge = inject(EditorBridge);
  private readonly injector = inject(Injector);
  private readonly host = viewChild.required<ElementRef<HTMLElement>>('host');
  private readonly pane = viewChild.required<ElementRef<HTMLElement>>('pane');
  protected readonly commentCopy = es.comments;
  protected readonly selection = signal<{ top: number; left: number } | null>(null);
  private prose: ProseEditor | null = null;
  private focused = 0;

  protected readonly view = this.store.current;
  protected readonly resuming = computed(() => this.store.resume() !== null);
  protected readonly reading = this.store.reading;
  protected readonly editorBusy = this.store.editorBusy;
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
      onComment: (id) => {
        this.norm.close();
        this.comments.select(id);
      },
    });
    this.bridge.editor = this.prose;
    const loaded = this.store.loaded();
    if (loaded) this.prose.load(loaded.view.blocks);
    this.prose.showComments(this.store.commentCards() ?? [], this.store.activeComment());
  }

  protected preserveSelection(event: PointerEvent): void {
    event.preventDefault();
  }

  protected comment(): void {
    const selection = this.prose?.commentSelection();
    if (!selection) return;
    this.norm.close();
    this.comments.begin(selection.quote, selection.ranges);
    this.selection.set(null);
  }

  protected positionSelection(): void {
    const selected = this.prose?.commentSelection();
    if (!selected) {
      this.selection.set(null);
      return;
    }
    const pane = this.pane().nativeElement;
    const rect = pane.getBoundingClientRect();
    this.selection.set({
      top: Math.max(0, selected.top - rect.top + pane.scrollTop - 38),
      left: Math.max(0, Math.min(selected.left - rect.left, rect.width - 126)),
    });
  }

  private stop(): void {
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
