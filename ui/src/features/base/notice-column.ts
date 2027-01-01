import { DestroyRef, Directive, ElementRef, inject, input } from '@angular/core';
import { Notices } from '../../state/base/notices.store';

/** 24 over the column's foot, which stands on the 28 of the status bar (Decisiones). */
const OVER_PX = 52;

/**
 * A column the passing notice speaks of (Decisiones, Notas, Entregas, the chat): while it is in sight, the window draws the
 * notice centred on it. Its value is how far over the foot of the window the notice ends.
 */
@Directive({ selector: '[vvNoticeColumn]' })
export class NoticeColumn {
  readonly over = input(OVER_PX, { alias: 'vvNoticeColumn', transform: (value: string | number) => Number(value) || OVER_PX });

  constructor() {
    const notices = inject(Notices);
    const column = inject<ElementRef<HTMLElement>>(ElementRef).nativeElement;
    const observer = new ResizeObserver(() => {
      const { left, right, width } = column.getBoundingClientRect();
      // A column with no width is hidden: it is not in sight until the observer is told it is back.
      notices.place(this, width ? { start: left, end: document.documentElement.clientWidth - right, over: this.over() } : null);
    });
    inject(DestroyRef).onDestroy(() => {
      observer.disconnect();
      notices.place(this, null);
    });
    // Watched from its making: observers are told in the order they began to watch, and a column inside another is made after
    // it, so it has the last word. After the render the inner one came first.
    // Its border box: a list that keeps the room of its closed detail loses it without its content changing size.
    observer.observe(column, { box: 'border-box' });
  }
}
