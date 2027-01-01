import { Directive, ElementRef, afterRenderEffect, inject, input, output } from '@angular/core';
import { entryAt } from '../rules/shell/arrows';

/**
 * A menu drawn by hand: it takes the keyboard when it opens, the arrows go round its entries, and Escape, Tab or a press
 * outside put it away. A veil under it answers its own press, so that the press reaches nothing else.
 */
@Directive({
  selector: '[vvMenu]',
  host: { '(keydown)': 'keys($event)', '(document:keydown.escape)': 'leave()', '(document:pointerdown)': 'outside($event)' },
})
export class MenuKeys {
  /** What the menu shows: with something else it is walked from its first entry again. */
  readonly shows = input<unknown>(null, { alias: 'vvMenu' });
  /** The button that opens and closes it: a press on it is its own to answer, and the keyboard goes back to it. */
  readonly toggle = input<HTMLElement | null>(null, { alias: 'vvMenuToggle' });
  /** What the menu was asked of, when no button toggles it: the keyboard goes back there. */
  readonly back = input<HTMLElement | null>(null, { alias: 'vvMenuBack' });
  readonly vvDismissed = output<void>();
  private readonly host = inject<ElementRef<HTMLElement>>(ElementRef);

  constructor() {
    afterRenderEffect(() => {
      this.shows();
      this.entries()[0]?.focus();
    });
  }

  private entries(): HTMLElement[] {
    return [...this.host.nativeElement.querySelectorAll<HTMLElement>('[role^="menuitem"]')];
  }

  protected keys(event: KeyboardEvent): void {
    if (event.key === 'Escape' || event.key === 'Tab') {
      // Tab goes on from what opened the menu.
      if (event.key === 'Escape') event.preventDefault();
      event.stopPropagation();
      this.leave();
      return;
    }
    const all = this.entries();
    const to = entryAt(event.key, all.indexOf(event.target as HTMLElement), all.length);
    if (to === null) return;
    event.preventDefault();
    all[to]?.focus();
  }

  protected leave(): void {
    (this.toggle() ?? this.back())?.focus();
    this.vvDismissed.emit();
  }

  protected outside(event: Event): void {
    const path = event.composedPath();
    const toggle = this.toggle();
    if (path.includes(this.host.nativeElement) || (toggle !== null && path.includes(toggle))) return;
    if (!path.some((one) => one instanceof Element && one.classList.contains('veil'))) this.vvDismissed.emit();
  }
}
