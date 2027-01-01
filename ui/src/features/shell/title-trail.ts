import { ChangeDetectionStrategy, Component, DestroyRef, ElementRef, afterRenderEffect, computed, effect, inject, input, signal, untracked, viewChild } from '@angular/core';
import { es, fill } from '../../copy/es';
import { CentreStore } from '../../state/shell/centre.store';

/**
 * Where the author is, as the bar draws it: the work, then each level down to the place that is open. When the bar is short
 * the levels in the middle fold whole into «…», the outermost first, and say what they hold in its tooltip, as every level does; the work and the
 * open place keep their words, so the bar still says where the author is (S8: «Mareas / … / 8 · Aida / Parte (IV)»).
 */
@Component({
  selector: 'vv-title-trail',
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: `
    <div #box class="trail" [class.squeezed]="squeezed()" role="navigation" [attr.aria-label]="copy.trail">
      <button type="button" class="level work" [title]="work()" (click)="centre.backToText()">{{ work() }}</button>
      @if (folded().length) {
        <span class="separator" aria-hidden="true">{{ copy.separator }}</span>
        <span class="fold" tabindex="0" [title]="foldedWords()" [attr.aria-label]="foldedWords()">{{ copy.folded }}</span>
      }
      @for (level of shown(); track $index; let last = $last) {
        <span class="separator" aria-hidden="true">{{ copy.separator }}</span>
        @if (last) {
          <span class="level crumb" aria-current="page" [title]="level">{{ level }}</span>
        } @else {
          <span class="level" [title]="level">{{ level }}</span>
        }
      }
    </div>
  `,
  styleUrl: './title-trail.css',
})
export class TitleTrail {
  readonly work = input.required<string>();
  /** The way to the place, from the first level under the work to the place itself. */
  readonly trail = input<readonly string[]>([]);
  /** The work level goes back to the work's editor. */
  protected readonly centre = inject(CentreStore);
  protected readonly copy = es.titleBar;
  private readonly box = viewChild<ElementRef<HTMLElement>>('box');
  /** How many levels in the middle are folded into «…», from the outermost. */
  private readonly fold = signal(0);
  /** The width the trail was last fitted to: a new one unfolds everything and fits again. */
  private readonly width = signal(0);
  private readonly middle = computed(() => this.trail().slice(0, -1));
  protected readonly folded = computed(() => this.middle().slice(0, this.fold()));
  protected readonly shown = computed(() => this.trail().slice(this.fold()));
  protected readonly foldedWords = computed(() => fill(this.copy.foldedLabel, { levels: this.folded().join(` ${this.copy.separator} `) }));
  /** Every level in the middle is folded and the trail still does not fit: only then may the work's own name give way. */
  protected readonly squeezed = signal(false);

  constructor() {
    effect(() => {
      this.trail();
      untracked(() => this.unfold());
    });
    afterRenderEffect(() => {
      this.width();
      const fold = this.fold();
      const box = this.box()?.nativeElement;
      if (!box) return;
      const over = box.scrollWidth > box.clientWidth + 1;
      if (over && fold < untracked(this.middle).length) this.fold.set(fold + 1);
      else if (over) this.squeezed.set(true);
    });
    const host = inject<ElementRef<HTMLElement>>(ElementRef).nativeElement;
    const observer = new ResizeObserver((entries) => {
      const width = Math.round(entries[0]?.contentRect.width ?? 0);
      if (width === untracked(this.width)) return;
      this.unfold();
      this.width.set(width);
    });
    observer.observe(host.parentElement ?? host);
    inject(DestroyRef).onDestroy(() => observer.disconnect());
  }

  private unfold(): void {
    this.fold.set(0);
    this.squeezed.set(false);
  }
}
