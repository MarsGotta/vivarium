import { ChangeDetectionStrategy, Component, ElementRef, computed, inject, input, signal } from '@angular/core';
import { es } from '../../copy/es';
import { type Column, RANGE, dragged, keyed, widest } from '../../rules/columns';
import { LayoutStore } from '../../state/layout.store';

/**
 * The handle on the inner edge of the navigator or the panel: drag it, press the arrow keys, or double click it to
 * bring the column back to the width the design draws. Kimen's split panel works in percentages and says it is not
 * for the columns of an application, so this is a small handle of Vivarium's own.
 */
@Component({
  selector: 'vv-column-handle',
  changeDetection: ChangeDetectionStrategy.OnPush,
  templateUrl: './column-handle.html',
  styleUrl: './column-handle.css',
  host: { '(document:pointermove)': 'move($event)', '(document:pointerup)': 'release()', '(document:pointercancel)': 'release()' },
})
export class ColumnHandle {
  readonly column = input.required<Column>();
  private readonly host = inject<ElementRef<HTMLElement>>(ElementRef);
  private readonly layout = inject(LayoutStore);
  protected readonly dragging = signal(false);
  /** The author is using the keys on this handle, so its focus shows even where the web view would not show it. */
  protected readonly keyed = signal(false);
  protected readonly label = computed(() => es.columns[this.column()]);
  protected readonly min = computed(() => RANGE[this.column()].min);
  protected readonly max = computed(() => widest(this.column(), this.rowWidth(), this.layout.widths()));
  protected readonly now = computed(() => this.layout.widths()[this.column()]);

  private row(): HTMLElement | null {
    return this.host.nativeElement.parentElement;
  }

  private rowWidth(): number {
    return this.row()?.clientWidth ?? 0;
  }

  /** The width the column shows now, whether the author set it or the design draws it. */
  private shown(): number {
    const column = this.host.nativeElement[this.column() === 'navigator' ? 'previousElementSibling' : 'nextElementSibling'];
    return column instanceof HTMLElement && column.offsetWidth > 0 ? column.offsetWidth : this.now();
  }

  protected press(event: PointerEvent): void {
    if (event.button !== 0) return;
    event.preventDefault();
    (event.currentTarget as HTMLElement).focus();
    this.keyed.set(false);
    this.dragging.set(true);
  }

  protected move(event: PointerEvent): void {
    const row = this.row();
    if (!this.dragging() || !row) return;
    const edge = row.getBoundingClientRect();
    this.layout.preview(this.column(), dragged(this.column(), event.clientX - edge.left, edge.width, this.layout.widths()));
  }

  protected release(): void {
    if (!this.dragging()) return;
    this.dragging.set(false);
    this.layout.keep();
  }

  protected key(event: KeyboardEvent): void {
    if (event.altKey || event.ctrlKey || event.metaKey) return;
    const widths = { ...this.layout.widths(), [this.column()]: this.shown() };
    const next = keyed(this.column(), event.key, event.shiftKey, { row: this.rowWidth(), widths });
    if (next === null) return;
    event.preventDefault();
    this.keyed.set(true);
    this.layout.set(this.column(), next);
  }

  protected restore(): void {
    this.layout.restore(this.column());
  }
}
