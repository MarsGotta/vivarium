import { ChangeDetectionStrategy, Component, ViewEncapsulation, computed, inject, input, viewChild } from '@angular/core';
import { es } from '../../../copy/es';
import type { OutlineUnit, OutlineView } from '../../../engine/bindings';
import { initials } from '../../../rules/connections';
import { cardTitle } from '../../../rules/outline-edit';
import { dropSide, moveKey, shapeOf } from '../../../rules/outline-views';
import { OutlineEditStore } from '../../../state/outline-edit.store';
import { OutlineViewsStore } from '../../../state/outline-views.store';
import { WorkStore } from '../../../state/work.store';
import { BoardDrag } from './board-drag';
import { OutlineFound } from './outline-found';
import { OutlineNarratorTag } from './outline-narrator';
import { OutlineSummary } from './outline-summary';

/**
 * A unit on the Tablero (DocEscaletaTablero): its name with who tells it, its state by shape and what happens in it. A press
 * edits it (its summary and who narrates it); what is not published is dragged to another place, or moved with ⌥↑ and ⌥↓;
 * a double click or ⌘↵ opens the part.
 */
@Component({
  selector: 'vv-outline-card',
  changeDetection: ChangeDetectionStrategy.OnPush,
  encapsulation: ViewEncapsulation.None,
  imports: [OutlineNarratorTag, OutlineSummary, OutlineFound],
  template: `
    @if (before()) {
      <div class="dt-drop" aria-hidden="true"></div>
    }
    <article class="dt-card" tabindex="0" [attr.data-h]="tone()" [attr.data-st]="shape()" [attr.data-cur]="unit().current ? '' : null" [attr.data-drag]="dragged() ? '' : null"
      [attr.data-unit]="unit().id" [attr.data-ed]="said.editing() ? '' : null" [attr.data-changed]="changed() ? '' : null"
      [attr.draggable]="unit().movable && !said.editing()" [attr.aria-description]="unit().movable ? copy.moveHint : null"
      (dragstart)="start($event)" (dragover)="over($event)" (drop)="dropped($event)" (keydown)="key($event)" (click)="said.start()" (dblclick)="open()">
      <h3>{{ said.editing() ? name() : title() }}<span class="vv-st" [attr.data-st]="shape()"></span></h3>
      @if (said.editing()) {
        <vv-outline-narrator [outline]="outline()" [unit]="unit()" />
      }
      <vv-outline-summary #said [unit]="unit()" />
      <vv-outline-found [part]="unit().id" />
      @if (unit().roots.length) {
        <div class="dt-who">
          @for (root of unit().roots; track root.id) {
            <span class="vv-ini" [attr.title]="root.name">{{ initials(root.name) }}</span>
          }
        </div>
      }
    </article>
    @if (after()) {
      <div class="dt-drop" aria-hidden="true"></div>
    }
  `,
})
export class OutlineCard {
  readonly workId = input.required<string>();
  readonly outline = input.required<OutlineView>();
  readonly unit = input.required<OutlineUnit>();
  /** The station the card stands in, as a move into another one names it. */
  readonly station = input.required<string>();
  protected readonly copy = es.outlineViews;
  private readonly views = inject(OutlineViewsStore);
  private readonly work = inject(WorkStore);
  private readonly drag = inject(BoardDrag);
  private readonly edit = inject(OutlineEditStore);
  private readonly summary = viewChild.required<OutlineSummary>('said');
  protected readonly shape = computed(() => shapeOf(this.unit().state));
  protected readonly title = computed(() => cardTitle(this.unit()));
  protected readonly name = computed(() => (this.unit().eve ? (this.outline().eveType?.label ?? this.unit().title) : this.unit().title));
  protected readonly tone = computed(() => this.unit().tone ?? 0);
  protected readonly changed = computed(() => this.views.marked().has(this.unit().id));
  protected readonly dragged = computed(() => this.drag.dragging() === this.unit().id);
  protected readonly before = computed(() => this.dropsAt('before'));
  protected readonly after = computed(() => this.dropsAt('after'));
  protected readonly initials = initials;

  private dropsAt(side: 'before' | 'after'): boolean {
    const drop = this.drag.drop();
    return drop !== null && 'unit' in drop && drop.unit === this.unit().id && drop.side === side;
  }

  protected start(event: DragEvent): void {
    const unit = this.unit();
    if (!unit.movable) {
      event.preventDefault();
      return;
    }
    event.dataTransfer?.setData('text/plain', unit.id);
    if (event.dataTransfer) event.dataTransfer.effectAllowed = 'move';
    this.drag.dragging.set(unit.id);
  }

  /** Over the card: the part lands before it or after it, by the half the pointer is over. */
  protected over(event: DragEvent): void {
    const dragged = this.drag.dragging();
    if (!dragged || dragged === this.unit().id || !(event.currentTarget instanceof HTMLElement)) return;
    event.preventDefault();
    event.stopPropagation();
    const rect = event.currentTarget.getBoundingClientRect();
    this.drag.drop.set({ unit: this.unit().id, side: dropSide(rect.top, rect.height, event.clientY) });
  }

  protected dropped(event: DragEvent): void {
    event.preventDefault();
    event.stopPropagation();
    const dragged = this.drag.dragging();
    const own = this.outline().stations.find((station) => station.units.some((unit) => unit.id === dragged));
    this.drag.dropped(own?.heading === this.station() ? null : this.station());
  }

  /** ⌥↑ and ⌥↓ move the part, as in the navigator; Enter edits it and ⌘↵ opens it. */
  protected key(event: KeyboardEvent): void {
    // Keys typed in what is edited inside the card stay there.
    if (event.target !== event.currentTarget) return;
    if (event.key === 'Enter') {
      event.preventDefault();
      if (event.metaKey) this.open();
      else this.summary().start();
      return;
    }
    const kind = moveKey(event);
    if (!kind || !this.unit().movable) return;
    event.preventDefault();
    void this.edit.move(this.unit().id, { kind });
  }

  protected open(): void {
    // The first press of a double click opened the field: with nothing typed in it, the part opens.
    if (this.summary().typed()) return;
    this.summary().editing.set(false);
    void this.work.openBranch(this.unit().id);
  }
}
