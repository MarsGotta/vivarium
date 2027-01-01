import { DestroyRef, Directive, ElementRef, effect, inject, input } from '@angular/core';
import { type TipText, tipPlace } from '../rules/tip';
import { WAIT } from '../rules/waits';

/** A thing larger than this (a line across a map) is explained where the pointer is, not at its middle. */
const LARGE = 220;
let serial = 0;

/**
 * Pointing at a thing explains it (ComoSeUsa): after 200 ms a card says its name, what it is about and its figure in words,
 * beside it and never over it. With the keyboard it comes with the focus. It never holds anything to press.
 */
@Directive({
  selector: '[vvTip]',
  host: {
    '(pointerenter)': 'point($event)', '(pointerleave)': 'hide()', '(pointerdown)': 'hide()',
    '(focus)': 'focused()', '(blur)': 'hide()', '(keydown.escape)': 'hide()',
  },
})
export class Tip {
  readonly vvTip = input.required<TipText | null>();
  private readonly host = inject<ElementRef<Element>>(ElementRef).nativeElement;
  private card: HTMLElement | null = null;
  private timer: ReturnType<typeof setTimeout> | undefined;

  constructor() {
    inject(DestroyRef).onDestroy(() => this.hide());
    effect(() => this.say(this.vvTip()));
  }

  /** What the thing says changes while its card is open, as a dial's figure does under the arrows: the same card says it. */
  private say(text: TipText | null): void {
    if (!this.card) return;
    if (text) write(this.card, text);
    else this.hide();
  }

  protected point(event: PointerEvent): void {
    // A finger has no pointing: a tap opens the detail.
    if (event.pointerType === 'touch') return;
    this.soon({ x: event.clientX, y: event.clientY });
  }

  protected focused(): void {
    if (this.host.matches(':focus-visible')) this.soon(null);
  }

  protected hide(): void {
    clearTimeout(this.timer);
    if (!this.card) return;
    this.card.remove();
    this.card = null;
    this.host.removeAttribute('aria-describedby');
  }

  private soon(pointer: { x: number; y: number } | null): void {
    clearTimeout(this.timer);
    this.timer = setTimeout(() => this.show(pointer), WAIT.quiet);
  }

  private show(pointer: { x: number; y: number } | null): void {
    const text = this.vvTip();
    if (!text || this.card || !this.host.isConnected) return;
    const card = drawn(text);
    (this.host.closest('.vv-window') ?? document.body).append(card);
    card.showPopover();
    this.card = card;
    const box = this.host.getBoundingClientRect();
    const target = pointer && Math.max(box.width, box.height) > LARGE ? { left: pointer.x, right: pointer.x, top: pointer.y, bottom: pointer.y } : box;
    const { left, top } = tipPlace(target, { width: card.offsetWidth, height: card.offsetHeight }, { width: window.innerWidth, height: window.innerHeight });
    card.style.left = `${left}px`;
    card.style.top = `${top}px`;
    this.host.setAttribute('aria-describedby', card.id);
  }
}

function drawn(text: TipText): HTMLElement {
  const card = document.createElement('div');
  serial += 1;
  card.id = `vv-tip-${serial}`;
  card.className = 'vv-tip vv-tip-card';
  card.setAttribute('role', 'tooltip');
  card.popover = 'manual';
  write(card, text);
  return card;
}

function write(card: HTMLElement, { title, body, foot }: TipText): void {
  const lines = ([['b', title], ['p', body], ['footer', foot]] as const).flatMap(([tag, words]) => {
    if (!words) return [];
    const line = document.createElement(tag);
    line.textContent = words;
    return [line];
  });
  card.replaceChildren(...lines);
}
