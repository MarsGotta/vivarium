import { ChangeDetectionStrategy, Component, ElementRef, afterNextRender, computed, inject, input, signal } from '@angular/core';
import { fitLabel } from '../rules/labels';

/**
 * A row's label on one line, cut once, at its end, with «…» when the row is short (PropLateral), and never leaving a
 * quotation open: what follows the quotation goes first, then the quoted words give way and the guillemet closes after
 * the ellipsis (T9: «Anya tachó «Te echo de…»», never «Anya tach…«Te echo de …»»). What comes before it stays whole. The cut
 * never leaves a space before the ellipsis. The shown words are drawn from `data-shown`; the whole label stays in the page as
 * text (invisible), for the screen reader and the tooltip.
 */
@Component({
  selector: 'vv-fit-label',
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: `<span class="full">{{ text() }}</span>`,
  styles: `
    :host { position: relative; display: block; contain: inline-size; min-width: 0; max-width: 100%; overflow: hidden; white-space: pre; }
    /* The cut words are drawn only: their alternative text is empty, so the name a screen reader says is the whole label, once. */
    :host::before { content: attr(data-shown); content: attr(data-shown) / ''; }
    .full { position: absolute; width: 1px; height: 1px; overflow: hidden; clip-path: inset(50%); white-space: pre; text-decoration: none; }
  `,
  host: { '[attr.data-shown]': 'display()' },
})
export class FitLabel {
  readonly text = input.required<string>();
  private readonly element = inject<ElementRef<HTMLElement>>(ElementRef);
  private readonly room = signal(Number.POSITIVE_INFINITY);
  /** Bumped when the row's own state may change how its words are drawn (a selected row is bold). */
  private readonly restyled = signal(0);
  private context: CanvasRenderingContext2D | null = null;
  protected readonly shown = computed(() => {
    this.restyled();
    return fitLabel(this.text(), this.room(), (text) => this.measure(text));
  });

  protected readonly display = computed(() => {
    const { before, quoted, after, marks } = this.shown();
    return marks ? `${before}«${quoted}»${after}` : before;
  });

  constructor() {
    afterNextRender(() => {
      const host = this.element.nativeElement;
      const observer = new ResizeObserver(() => this.room.set(host.clientWidth || Number.POSITIVE_INFINITY));
      observer.observe(host);
      const parent = host.parentElement;
      if (parent) new MutationObserver(() => this.restyled.update((n) => n + 1)).observe(parent, { attributes: true, attributeFilter: ['aria-current', 'class'] });
      this.room.set(host.clientWidth || Number.POSITIVE_INFINITY);
    });
  }

  private measure(text: string): number {
    this.context ??= document.createElement('canvas').getContext('2d');
    const style = getComputedStyle(this.element.nativeElement);
    if (!this.context) return text.length * 7;
    this.context.font = `${style.fontStyle} ${style.fontWeight} ${style.fontSize} ${style.fontFamily}`;
    return this.context.measureText(text).width;
  }
}
