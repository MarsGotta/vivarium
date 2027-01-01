import { DestroyRef, Directive, ElementRef, Injector, afterNextRender, computed, inject, input, signal } from '@angular/core';
import { es } from '../../../copy/es';
import type { DrawnHost } from '../../../editor/drawn-node';
import { focusFirst } from '../../../editor/insert-run';

/**
 * What every drawn block does: it takes the words of its fence, and is filled in where it stands. The fields show while the
 * author is in the block, or while it holds nothing; ↵ ends, Esc leaves the field as it was, and undo takes back one field.
 */
@Directive({
  host: {
    '(focusin)': 'entered()', '(focusout)': 'left($event)', '(click)': 'pressed($event)', '(vv-open)': 'begin()',
    '[attr.data-open]': 'open() || null',
  },
})
export abstract class Fenced {
  readonly text = input.required<string>();
  readonly host = input.required<DrawnHost>();
  readonly locked = input(false);
  protected readonly element = inject<ElementRef<HTMLElement>>(ElementRef).nativeElement;
  private readonly injector = inject(Injector);
  private readonly inside = signal(false);
  /** Whether the block holds nothing yet, so that it shows where to fill it in. */
  protected abstract empty(): boolean;
  protected readonly open = computed(() => !this.locked() && (this.inside() || this.empty()));
  protected readonly copy = es.insert.fill;
  private run = 0;
  private before = '';

  constructor() {
    inject(DestroyRef).onDestroy(() => this.inside.set(false));
  }

  /** Opens the block to be filled in, with the keys in its first field. */
  protected begin(): void {
    if (this.locked()) return;
    this.inside.set(true);
    afterNextRender(() => focusFirst(this.element), { injector: this.injector });
  }

  protected pressed(event: Event): void {
    const onSomething = event.composedPath().some((target) => target instanceof HTMLElement && /^(KI-INPUT|KI-TEXTAREA|KI-BUTTON|KI-MENU|BUTTON|INPUT)$/.test(target.tagName));
    if (!onSomething) this.begin();
  }

  protected entered(): void {
    if (!this.locked()) this.inside.set(true);
  }

  protected left(event: FocusEvent): void {
    if (event.relatedTarget instanceof Node && this.element.contains(event.relatedTarget)) return;
    if (!this.inside()) return;
    this.inside.set(false);
    this.tidy();
  }

  /** Takes away the lines the author emptied. */
  protected tidy(): void {
    return;
  }

  /** The author went into a field: what she writes in it is undone at once. */
  protected field(): void {
    this.run = Date.now();
    this.before = this.text();
  }

  protected put(next: string): void {
    this.host().write(next, this.run);
  }

  protected typed(event: Event): string {
    return (event.target as HTMLInputElement).value;
  }

  protected key(event: KeyboardEvent): void {
    const ends = event.key === 'Enter' && (event.metaKey || (event.target as HTMLElement).tagName !== 'KI-TEXTAREA');
    if (event.key !== 'Escape' && !ends) return;
    event.preventDefault();
    event.stopPropagation();
    if (event.key === 'Escape') this.put(this.before);
    this.inside.set(false);
    this.tidy();
    this.host().leave();
  }
}
