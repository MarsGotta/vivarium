import { ChangeDetectionStrategy, Component, DestroyRef, ElementRef, Injector, afterNextRender, computed, inject, signal, viewChild } from '@angular/core';
import { KiButton, KiIcon, KiIconButton } from '@kimen/angular';
import { agree, es, fill } from '../../copy/es';
import type { BranchView, CopyReceipt } from '../../engine/bindings';
import { NormStore } from '../../state/norm.store';
import { WorkStore } from '../../state/work.store';

interface Notice {
  readonly text: string;
  readonly copied: boolean;
}

const NOTICE_MS = 5000;

/**
 * The title bar's "Ciclo de la parte" group, as BarraTitulo.dc.html draws it, and the notice of a copy.
 * Only what works is shown: "Comprobar", and the "…" menu with "Copiar el texto para publicar" when
 * the open branch is one that can be published.
 */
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
  private readonly norm = inject(NormStore);
  private readonly trigger = viewChild('trigger', { read: ElementRef<HTMLElement> });
  private readonly copyItem = viewChild<ElementRef<HTMLButtonElement>>('copyItem');
  private noticeTimer: ReturnType<typeof setTimeout> | undefined;
  private copying = false;

  protected readonly copy = es.cycle;
  protected readonly normCopy = es.norm;
  /** The open branch when it is one that can be published: only then does the "…" menu have something to offer. */
  protected readonly branch = computed(() => {
    const view = this.store.current();
    return view?.publishable ? view : null;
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
    void this.norm.check();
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
    event.preventDefault();
    void this.choose(false);
  }

  protected async choose(restoreFocus = true): Promise<void> {
    this.closeMenu(restoreFocus);
    const branch = this.branch();
    if (!branch || this.copying) return;
    this.copying = true;
    clearTimeout(this.noticeTimer);
    this.notice.set(null);
    const result = await this.store.copyForPublishing();
    this.copying = false;
    this.notice.set({ text: this.message(branch, result), copied: typeof result !== 'string' });
    this.noticeTimer = setTimeout(() => this.notice.set(null), NOTICE_MS);
  }

  private message(branch: BranchView, result: CopyReceipt | 'outside' | 'failed'): string {
    const { level, label } = branch;
    if (result === 'failed') return this.copy.failed;
    if (result === 'outside') {
      return fill(this.copy.outside, { article: agree(es.outside.article, level.gender).toLowerCase(), noun: level.noun });
    }
    return fill(result.recorded ? this.copy.success : this.copy.unrecorded, {
      label,
      copied: agree(this.copy.copied, level.gender),
      minutes: String(result.minutes),
    });
  }
}
