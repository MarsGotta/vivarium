import { ChangeDetectionStrategy, Component, DestroyRef, ElementRef, afterNextRender, computed, inject, input, output, signal, viewChild } from '@angular/core';
import { KiIcon, KiMenu, KiMenuGroup, KiMenuItem } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { MapGroup } from '../../engine/bindings';
import { pickerRows, rangeEnd, type PickerRow } from '../../rules/map-picker';

/**
 * The map's scope picker, as MenusRaices «Mapa · elegir capítulo» draws it: the scopes under the branch they sit in,
 * a word for a draft or an empty one, and the older ones folded into a range that opens in place.
 */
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
  readonly chosen = output<string>();
  protected readonly copy = es.maps.picker;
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
  protected readonly trigger = computed(() => this.current()?.trail ?? '');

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
    if (value.startsWith('range:')) {
      this.expanded.update((open) => new Set([...open, value.slice('range:'.length)]));
      queueMicrotask(() => this.show());
    } else if (value) {
      this.chosen.emit(value);
    }
  }
}
