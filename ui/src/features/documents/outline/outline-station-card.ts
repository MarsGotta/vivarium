import { ChangeDetectionStrategy, Component, ElementRef, ViewEncapsulation, afterNextRender, computed, inject, input, output, signal } from '@angular/core';
import { KiButton, KiDialog, KiIcon, KiIconButton, KiMenu, KiMenuItem } from '@kimen/angular';
import { agree, es, fill } from '../../../copy/es';
import type { OutlineStation, OutlineView } from '../../../engine/bindings';
import { OutlineEditStore } from '../../../state/outline-edit.store';

/**
 * The card of a station, beside it (EscaletaEstados, «Editar un episodio»): its name, what it tells and the day it starts,
 * each saved as it is left, and under «…» Duplicar, Mover and Eliminar. Deleting asks first, as the navigator does.
 */
@Component({
  selector: 'vv-outline-station-card',
  changeDetection: ChangeDetectionStrategy.OnPush,
  encapsulation: ViewEncapsulation.None,
  imports: [KiButton, KiDialog, KiIcon, KiIconButton, KiMenu, KiMenuItem],
  host: { '(keydown.escape)': 'close()', '(document:pointerdown)': 'outside($event)' },
  template: `
    <section class="de-station" [attr.aria-label]="station().heading">
      <label>{{ copy.stationName }}<input #name class="de-input" data-field="name" type="text" [value]="station().name" (change)="save({ name: name.value })" (keydown.enter)="name.blur()" /></label>
      <label>{{ copy.stationSummary }}<input #summary class="de-input de-prose" data-field="summary" type="text" [value]="station().summary" (change)="save({ summary: summary.value })" (keydown.enter)="summary.blur()" /></label>
      <label>{{ copy.stationStarts }}<input #day class="de-input" data-field="day" type="date" [value]="station().from ?? ''" (change)="save({ day: day.value })" /></label>
      <div class="de-station-foot">
        <ki-icon-button id="outline-station-more" variant="quaternary" size="xs" [label]="copy.stationMore" aria-haspopup="menu"><ki-icon name="ellipsis" /></ki-icon-button>
        <ki-menu anchor="outline-station-more" [label]="copy.stationMore">
          <ki-menu-item value="duplicate" (click)="duplicate()">{{ copy.duplicate }}</ki-menu-item>
          <ki-menu-item value="up" (click)="move('up')">{{ copy.moveBefore }}</ki-menu-item>
          <ki-menu-item value="down" (click)="move('down')">{{ copy.moveAfter }}</ki-menu-item>
          <ki-menu-item value="remove" (click)="asking.set(true)">{{ copy.remove }}</ki-menu-item>
        </ki-menu>
      </div>
    </section>
    @if (asking()) {
      <ki-dialog class="de-remove" open [heading]="removeTitle()" (ki-close)="asking.set(false)">
        <p>{{ removeBody() }}</p>
        <ki-button slot="footer" variant="quaternary" size="sm" (click)="asking.set(false)">{{ copy.cancel }}</ki-button>
        <ki-button slot="footer" class="de-remove-confirm" variant="primary" size="sm" (click)="remove()">{{ copy.remove }}</ki-button>
      </ki-dialog>
    }
  `,
})
export class OutlineStationCard {
  readonly outline = input.required<OutlineView>();
  readonly station = input.required<OutlineStation>();
  readonly closed = output<void>();
  protected readonly copy = es.outlineViews;
  private readonly edit = inject(OutlineEditStore);
  private readonly element = inject<ElementRef<HTMLElement>>(ElementRef).nativeElement;
  protected readonly asking = signal(false);
  protected readonly removeTitle = computed(() => fill(es.branchDelete.titleElsewhere, { place: this.station().heading }));
  protected readonly removeBody = computed(() => agree(es.branchDelete.body, this.outline().stationType.gender));

  constructor() {
    afterNextRender(() => this.element.querySelector<HTMLInputElement>('input')?.focus());
  }

  protected save(changed: { name?: string; summary?: string; day?: string }): void {
    void this.edit.change({
      kind: 'station',
      station: this.station().id,
      name: changed.name ?? null,
      summary: changed.summary ?? null,
      day: changed.day || null,
    });
  }

  protected duplicate(): void {
    void this.edit.change({ kind: 'duplicate', station: this.station().id });
    this.closed.emit();
  }

  protected move(kind: 'up' | 'down'): void {
    void this.edit.move(this.station().id, { kind });
    this.closed.emit();
  }

  protected remove(): void {
    this.asking.set(false);
    void this.edit.change({ kind: 'remove', station: this.station().id });
    this.closed.emit();
  }

  /** Leaving the field saves it; the card closes. */
  protected close(): void {
    if (document.activeElement instanceof HTMLElement) document.activeElement.blur();
    this.closed.emit();
  }

  protected outside(event: Event): void {
    const path = event.composedPath();
    const own = path.includes(this.element) || path.some((node) => node instanceof Element && node.matches('ki-dialog, ki-menu, .de-edit-station'));
    if (!own) this.close();
  }
}
