import { ChangeDetectionStrategy, Component, ElementRef, Injector, afterNextRender, computed, inject, input, signal } from '@angular/core';
import { KiIcon } from '@kimen/angular';
import { es } from '../../../copy/es';
import type { TemplatePlace, TemplatePropertyView, TemplateView } from '../../../engine/bindings';
import { dropped, places, stepped } from '../../../rules/roots/templates';
import { TemplatesStore } from '../../../state/roots/templates.store';
import { kindMark } from './kind-mark';

interface Row {
  readonly property: TemplatePropertyView;
  readonly mark: { label: string; icon: string };
}

/** A press moves this far before it is a drag and no longer a click. */
const SLACK = 4;

/**
 * The two groups of a template. A property is dragged with the pointer, or lifted with ↵ on its grip, moved with the
 * arrows and dropped with ↵; going to the other group changes whether it shows when a root is made.
 */
@Component({
  selector: 'vv-property-rows',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiIcon],
  templateUrl: './property-rows.html',
  styleUrl: './property-rows.css',
  host: {
    '(document:pointermove)': 'moved($event)',
    '(document:pointerup)': 'released()',
    '(keydown)': 'keys($event)',
  },
})
export class PropertyRows {
  private readonly element = inject<ElementRef<HTMLElement>>(ElementRef);
  private readonly injector = inject(Injector);
  protected readonly store = inject(TemplatesStore);
  readonly template = input.required<TemplateView>();
  protected readonly copy = es.templates;
  /** The order as it stands while a property is being moved; none otherwise. */
  private readonly trying = signal<TemplatePlace[] | null>(null);
  protected readonly lifted = signal<string | null>(null);
  private press: { name: string; y: number; dragging: boolean } | null = null;
  private dragged = false;

  protected readonly groups = computed(() => {
    const all = this.template().properties;
    const order = this.trying() ?? places(all);
    const rows = (shown: boolean): Row[] => order.filter((one) => one.shownAtCreation === shown).flatMap((one) => {
      const property = all.find((known) => known.name === one.name);
      return property ? [{ property, mark: kindMark(property.holds) }] : [];
    });
    return [
      { shown: true, title: this.copy.shown, empty: this.copy.noneShown, rows: rows(true) },
      { shown: false, title: this.copy.offered, empty: this.copy.noneOffered, rows: rows(false) },
    ];
  });

  protected open(name: string): void {
    // The click that ends a drag opens nothing.
    if (this.dragged) return;
    this.store.openProperty(name);
  }

  protected pressed(event: PointerEvent, name: string): void {
    if (event.button !== 0) return;
    this.dragged = false;
    this.press = { name, y: event.clientY, dragging: false };
  }

  protected moved(event: PointerEvent): void {
    const press = this.press;
    if (!press || (!press.dragging && Math.abs(event.clientY - press.y) < SLACK)) return;
    press.dragging = true;
    this.lifted.set(press.name);
    const over = document.elementFromPoint(event.clientX, event.clientY)?.closest<HTMLElement>('[data-group]');
    if (!over || !this.element.nativeElement.contains(over)) return;
    const before = this.rowUnder(over, event.clientY);
    if (before === press.name) return;
    this.trying.set(dropped(this.trying() ?? places(this.template().properties), press.name, over.dataset['group'] === 'shown', before));
  }

  /** The property the pointer stands above the middle of, in that group. */
  private rowUnder(group: HTMLElement, y: number): string | null {
    const rows = [...group.querySelectorAll<HTMLElement>('[data-name]')];
    const next = rows.find((row) => y < row.getBoundingClientRect().top + row.offsetHeight / 2);
    return next?.dataset['name'] ?? null;
  }

  protected released(): void {
    const press = this.press;
    this.press = null;
    if (!press?.dragging) return;
    this.dragged = true;
    this.lifted.set(null);
    void this.commit();
  }

  private async commit(): Promise<void> {
    const order = this.trying();
    if (!order || JSON.stringify(order) === JSON.stringify(places(this.template().properties))) {
      this.trying.set(null);
      return;
    }
    await this.store.arrange(this.template(), order);
    this.trying.set(null);
  }

  protected keys(event: KeyboardEvent): void {
    const name = (event.target as HTMLElement).closest<HTMLElement>('[data-name]')?.dataset['name'];
    if (!name) return;
    const grip = (event.target as HTMLElement).classList.contains('grip');
    if (event.key === 'ArrowUp' || event.key === 'ArrowDown') this.arrow(event, name, event.key === 'ArrowDown');
    else if (grip && event.key === 'Enter' && !event.metaKey) this.liftOrDrop(event, name);
    else if (event.key === 'Escape' && this.lifted()) {
      event.preventDefault();
      this.lifted.set(null);
      this.trying.set(null);
    }
  }

  private arrow(event: Event, name: string, down: boolean): void {
    event.preventDefault();
    if (this.lifted() === name) {
      this.trying.set(stepped(this.trying() ?? places(this.template().properties), name, down));
      this.focus(name, '.grip');
      return;
    }
    const rows = [...this.element.nativeElement.querySelectorAll<HTMLElement>('[data-name]')];
    const at = rows.findIndex((row) => row.dataset['name'] === name);
    rows[at + (down ? 1 : -1)]?.querySelector<HTMLElement>('.name')?.focus();
  }

  private liftOrDrop(event: Event, name: string): void {
    event.preventDefault();
    if (this.lifted() === name) {
      this.lifted.set(null);
      void this.commit().then(() => this.focus(name, '.grip'));
      return;
    }
    this.lifted.set(name);
  }

  private focus(name: string, part: string): void {
    afterNextRender(() => {
      const row = [...this.element.nativeElement.querySelectorAll<HTMLElement>('[data-name]')].find((one) => one.dataset['name'] === name);
      row?.querySelector<HTMLElement>(part)?.focus();
    }, { injector: this.injector });
  }
}
