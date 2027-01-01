import { DestroyRef, Directive, ElementRef, afterNextRender, effect, inject, input, signal } from '@angular/core';
import { LayoutStore } from '../../state/shell/layout.store';

/** Tells the widths of the side columns how wide their row is and which of them stand in it, so that the text beside them can
 *  always be read, also when the window is made narrower. */
@Directive({ selector: '[vvColumnsRoom]' })
export class ColumnsRoom {
  readonly navigator = input.required<boolean>();
  readonly panel = input.required<boolean>();
  private readonly layout = inject(LayoutStore);
  private readonly row = signal(Number.POSITIVE_INFINITY);

  constructor() {
    const host = inject<ElementRef<HTMLElement>>(ElementRef).nativeElement;
    const observer = new ResizeObserver(() => this.row.set(host.clientWidth || Number.POSITIVE_INFINITY));
    inject(DestroyRef).onDestroy(() => observer.disconnect());
    afterNextRender(() => observer.observe(host));
    effect(() => this.layout.room.set({ row: this.row(), navigator: this.navigator(), panel: this.panel() }));
  }
}
