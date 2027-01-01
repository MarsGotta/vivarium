import { ChangeDetectionStrategy, Component, DestroyRef, ElementRef, afterNextRender, computed, inject, input, output, signal, viewChild } from '@angular/core';
import { KiIcon, KiMenu, KiMenuGroup, KiMenuItem } from '@kimen/angular';
import { es, fill } from '../../../copy/es';
import type { MapGroup } from '../../../engine/bindings';
import { pickerRows, rangeEnd, type PickerRow } from '../../../rules/story/map-picker';

/**
 * The map's scope picker, as MenusRaices «Mapa · elegir capítulo» draws it: the scopes under the branch they sit in,
 * a word for a draft or an empty one, and the older ones folded into a range that opens in place.
 */
/** The menu value of the whole work. */
const WHOLE = 'whole:';

@Component({
  selector: 'vv-map-picker',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiIcon, KiMenu, KiMenuGroup, KiMenuItem],
  templateUrl: './chapter-picker.html',
  styleUrl: './chapter-picker.css',
})
export class MapPicker {
  readonly groups = input.required<readonly MapGroup[]>();
  readonly current = input<MapGroup>();
  readonly label = input.required<string>();
  /** The name of the whole work, when the picker also offers it (Cronología): «Toda la obra». */
  readonly whole = input<string | null>(null);
  /** The whole work is what is shown now. */
  readonly general = input(false);
  /** A scope chosen, or the empty string for the whole work. */
  readonly chosen = output<string>();
  protected readonly copy = es.maps.picker;
  protected readonly wholeValue = WHOLE;
  protected readonly open = signal(false);
  private readonly expanded = signal<ReadonlySet<string>>(new Set());
  private readonly menu = viewChild<string, ElementRef<HTMLKiMenuElement>>('menu', { read: ElementRef });
  protected readonly rows = computed(() => pickerRows(this.groups(), this.current()?.id, this.expanded()));
  /** Rows with their headings gathered, since a menu group holds its rows. */
  protected readonly sections = computed(() => {
    const sections: { heading: string; rows: PickerRow[] }[] = [];
    for (const row of this.rows()) {
      if (row.kind === 'heading') sections.push({ heading: row.label, rows: [] });
      else {
        if (!sections.length) sections.push({ heading: '', rows: [] });
        sections[sections.length - 1].rows.push(row);
      }
    }
    return sections;
  });
  /** The chosen scope by its own name («18 · Aida»), the whole work's name while it is shown; the trail stays in its title. */
  protected readonly trigger = computed(() => (this.whole() && this.general() ? this.whole() : this.current()?.label) ?? '');

  constructor() {
    const destroy = inject(DestroyRef);
    afterNextRender(() => {
      const element = this.menu()?.nativeElement;
      if (!element) return;
      const watch = new MutationObserver(() => this.open.set(element.open));
      watch.observe(element, { attributes: true, attributeFilter: ['open'] });
      destroy.onDestroy(() => watch.disconnect());
    });
  }

  protected range(row: Extract<PickerRow, { kind: 'range' }>): string {
    return fill(this.copy.range, { first: row.first.label, last: rangeEnd(row.first.label, row.last.label) });
  }

  protected word(row: Extract<PickerRow, { kind: 'option' }>): string {
    return row.word === 'draft' ? this.copy.draft : row.word === 'empty' ? this.copy.empty : '';
  }

  protected show(): void {
    const element = this.menu()?.nativeElement;
    if (element) element.open = true;
  }

  protected choose(event: Event): void {
    const value = (event as CustomEvent<{ value: string }>).detail.value;
    if (value === WHOLE) {
      this.chosen.emit('');
    } else if (value.startsWith('range:')) {
      this.expanded.update((open) => new Set([...open, value.slice('range:'.length)]));
      queueMicrotask(() => this.show());
    } else if (value) {
      this.chosen.emit(value);
    }
  }
}
