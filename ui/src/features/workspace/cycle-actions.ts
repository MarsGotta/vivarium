import { ChangeDetectionStrategy, Component, DestroyRef, ElementRef, Injector, afterNextRender, computed, inject, input, output, signal, viewChild } from '@angular/core';
import { KiButton, KiIcon, KiIconButton } from '@kimen/angular';
import { agree, es, fill } from '../../copy/es';
import type { BranchView } from '../../engine/bindings';
import { copyNotice } from '../../rules/phrases';
import { ChatStore } from '../../state/chat.store';
import { DraftStore } from '../../state/draft.store';
import { ListenStore } from '../../state/listen.store';
import { NormStore } from '../../state/norm.store';
import { ConsistencyStore } from '../../state/consistency.store';
import { ReviewStore } from '../../state/review.store';
import { WorkStore } from '../../state/work.store';

interface Notice {
  readonly text: string;
  readonly copied: boolean;
}

const NOTICE_MS = 5000;

/** The title-bar cycle actions and the notice shown after copying a branch for publication. */
@Component({
  selector: 'vv-cycle-actions',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiIcon, KiIconButton],
  templateUrl: './cycle-actions.html',
  styleUrl: './cycle-actions.css',
  host: {
    '(document:pointerdown)': 'closeOutside($event)',
    '(document:keydown.escape)': 'closeMenu(true)',
    '(document:keydown.meta.shift.c)': 'shortcut($event)',
    '(focusout)': 'onFocusOut($event)',
  },
})
export class CycleActions {
  private readonly root = inject<ElementRef<HTMLElement>>(ElementRef);
  private readonly injector = inject(Injector);
  private readonly store = inject(WorkStore);
  private readonly listen = inject(ListenStore);
  private readonly norm = inject(NormStore);
  protected readonly drafts = inject(DraftStore);
  protected readonly draftsCopy = es.drafts;
  protected readonly consistency = inject(ConsistencyStore);
  protected readonly chat = inject(ChatStore);
  protected readonly review = inject(ReviewStore);
  protected readonly reviewCopy = es.review;
  private readonly trigger = viewChild('trigger', { read: ElementRef<HTMLElement> });
  private readonly copyItem = viewChild<ElementRef<HTMLButtonElement>>('copyItem');
  private noticeTimer: ReturnType<typeof setTimeout> | undefined;
  private copying = false;

  readonly cycleClose = output<void>();
  readonly closingCycle = input(false);
  readonly busy = input(false);
  readonly returnToEditor = output<void>();
  protected readonly closeCopy = es.cycleClose;

  readonly publish = output<void>();

  protected readonly copy = es.cycle;
  protected readonly normCopy = es.norm;
  /** The open branch when it is one that can be published: only then does the "…" menu have something to offer. */
  protected readonly branch = computed(() => {
    const view = this.store.current();
    return view?.publishable ? view : null;
  });
  /** Whether "Marcar como publicada" is shown: the branch is publishable and is not already published. */
  protected readonly showMarkPublished = computed(() => {
    const view = this.branch();
    return view !== null && view.status !== 'published';
  });
  /** The group's name, as BarraTitulo.dc.html draws it, with the open branch's own level. */
  protected readonly groupLabel = computed(() => {
    const view = this.store.current();
    return view ? this.groupName(view) : null;
  });
  protected readonly open = signal(false);
  protected readonly notice = signal<Notice | null>(null);

  constructor() {
    inject(DestroyRef).onDestroy(() => clearTimeout(this.noticeTimer));
  }

  private groupName(branch: BranchView): string {
    return fill(this.copy.toolbar, { of: `${agree(this.copy.of, branch.level.gender)} ${branch.level.noun}` });
  }

  /** "Comprobar": the group's menu closes, then the open branch is checked. */
  protected check(): void {
    this.closeMenu(false);
    this.returnToEditor.emit();
    this.listen.stop();
    void this.norm.check();
  }

  protected openReview(): void {
    this.closeMenu(false);
    this.returnToEditor.emit();
    this.review.open();
  }

  /** "Marcar como publicada": opens the publish dialog. */
  protected markPublished(): void {
    this.closeMenu(false);
    this.publish.emit();
  }

  protected openClose(): void {
    this.closeMenu(false);
    this.cycleClose.emit();
  }

  protected toggleMenu(): void {
    if (this.open()) {
      this.closeMenu(true);
      return;
    }
    this.open.set(true);
    afterNextRender(() => this.copyItem()?.nativeElement.focus(), { injector: this.injector });
  }

  protected closeMenu(restoreFocus: boolean): void {
    if (!this.open()) return;
    this.open.set(false);
    if (restoreFocus) this.trigger()?.nativeElement.focus();
  }

  protected closeOutside(event: Event): void {
    if (!event.composedPath().includes(this.root.nativeElement)) this.closeMenu(false);
  }

  protected onFocusOut(event: FocusEvent): void {
    if (event.relatedTarget instanceof Node && !this.root.nativeElement.contains(event.relatedTarget)) this.closeMenu(false);
  }

  protected shortcut(event: Event): void {
    if (!(event instanceof KeyboardEvent) || !this.branch() || event.repeat || event.isComposing) return;
    if (this.root.nativeElement.closest('[inert]')) return;
    event.preventDefault();
    void this.choose(false);
  }

  protected async choose(restoreFocus = true): Promise<void> {
    this.closeMenu(restoreFocus);
    const workId = this.store.work()?.id;
    const branch = this.branch();
    if (!workId || !branch || this.copying) return;
    this.copying = true;
    clearTimeout(this.noticeTimer);
    this.notice.set(null);
    const result = await this.store.copyForPublishing(workId, branch.id);
    this.copying = false;
    this.notice.set({ text: copyNotice(branch, result), copied: typeof result !== 'string' });
    this.noticeTimer = setTimeout(() => this.notice.set(null), NOTICE_MS);
  }

}
