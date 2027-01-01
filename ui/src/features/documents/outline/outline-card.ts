import { ChangeDetectionStrategy, Component, ViewEncapsulation, afterRenderEffect, computed, inject, input, viewChild } from '@angular/core';
import { KiButton } from '@kimen/angular';
import { es } from '../../../copy/es';
import type { OutlineUnit, OutlineView } from '../../../engine/bindings';
import { cardTitle } from '../../../rules/documents/outline-edit';
import { dropSide, moveKey, shapeOf } from '../../../rules/documents/outline-views';
import { OutlineEditStore } from '../../../state/documents/outline-edit.store';
import { OutlineViewsStore } from '../../../state/documents/outline-views.store';
import { WorkStore } from '../../../state/writing/work.store';
import { OpenWorkStore } from '../../../state/tree/open-work.store';
import { BoardDrag } from './board-drag';
import { OutlineFound } from './outline-found';
import { OutlineSummary } from './outline-summary';
import { OutlineTellers } from './outline-tellers';

const pressed = (event: Event, piece: string): boolean => event.target instanceof Element && event.target.closest(piece) !== null;

/** The room round the copy the pointer carries, for its tilt and its shadow. */
const ROOM = 24;

/** What the pointer carries (EscaletaEstados, «Arrastrar en el Tablero»): a copy of the card, tilted and raised, while the card stays in its place. */
function carry(event: DragEvent, card: HTMLElement): void {
  const carried = document.createElement('div');
  carried.className = 'dt-carried';
  // Over the card itself: a picture taken out of the window is refused.
  Object.assign(carried.style, { left: `${card.offsetLeft - ROOM}px`, top: `${card.offsetTop - ROOM}px`, width: `${card.offsetWidth}px`, padding: `${ROOM}px` });
  carried.append(card.cloneNode(true));
  card.after(carried);
  const at = card.getBoundingClientRect();
  event.dataTransfer?.setDragImage(carried, event.clientX - at.left + ROOM, event.clientY - at.top + ROOM);
  setTimeout(() => carried.remove());
}

/**
 * A unit on the Tablero (DocEscaletaTablero): its name with who tells it, its state by shape and what happens in it. A press
 * opens it where it is, with its field, who narrates it, «Abrir» and «Listo»; so does adding it. What is not published is
 * dragged to another place, or moved with ⌥↑ and ⌥↓; a double click or ⌘↵ opens the part.
 */
@Component({
  selector: 'vv-outline-card',
  changeDetection: ChangeDetectionStrategy.OnPush,
  encapsulation: ViewEncapsulation.None,
  imports: [KiButton, OutlineSummary, OutlineFound, OutlineTellers],
  template: `
    @if (before()) {
      <div class="dt-drop" aria-hidden="true"></div>
    }
    <article class="dt-card" tabindex="0" role="group" [attr.aria-label]="title()" [attr.data-h]="tone()" [attr.data-st]="shape()" [attr.data-cur]="unit().current ? '' : null" [attr.data-drag]="dragged() ? '' : null"
      [attr.data-unit]="unit().id" [attr.data-ed]="said.editing() ? '' : null" [attr.data-changed]="changed() ? '' : null"
      [attr.draggable]="unit().movable && !said.editing()" [attr.aria-description]="unit().movable ? copy.moveHint : null"
      (dragstart)="start($event)" (dragover)="over($event)" (drop)="dropped($event)" (keydown)="key($event)" (focusout)="said.left($event)" (click)="press($event)" (dblclick)="open($event)">
      <h3>{{ title() }}<span class="vv-st" [attr.data-st]="shape()"></span></h3>
      <vv-outline-summary #said [unit]="unit()" [empty]="copy.noSummary" />
      <vv-outline-found [part]="unit().id" />
      @if (said.editing()) {
        <div class="dt-x">
          @if (told()) {
            <vv-outline-tellers [outline]="outline()" [unit]="unit()" />
          }
          <div class="dt-ways">
            <ki-button variant="quaternary" size="xs" (click)="leave()">{{ copy.openUnit }}</ki-button>
            <ki-button variant="quaternary" size="xs" (click)="said.commit()">{{ copy.done }}</ki-button>
          </div>
        </div>
      }
    </article>
    @if (after()) {
      <div class="dt-drop" aria-hidden="true"></div>
    }
  `,
})
export class OutlineCard {
  readonly outline = input.required<OutlineView>();
  readonly unit = input.required<OutlineUnit>();
  /** The station the card stands in, as a move into another one names it. */
  readonly station = input.required<string>();
  protected readonly copy = es.outlineViews;
  private readonly views = inject(OutlineViewsStore);
  private readonly work = inject(WorkStore);
  private readonly openWork = inject(OpenWorkStore);
  private readonly drag = inject(BoardDrag);
  private readonly edit = inject(OutlineEditStore);
  private readonly summary = viewChild.required<OutlineSummary>('said');
  protected readonly shape = computed(() => shapeOf(this.unit().state));
  protected readonly title = computed(() => cardTitle(this.unit()));
  protected readonly tone = computed(() => this.unit().tone ?? 0);
  protected readonly changed = computed(() => this.views.marked().has(this.unit().id));
  protected readonly dragged = computed(() => this.drag.dragging() === this.unit().id);
  protected readonly before = computed(() => this.dropsAt('before'));
  protected readonly after = computed(() => this.dropsAt('after'));
  protected readonly told = this.openWork.told;

  constructor() {
    afterRenderEffect(() => {
      if (this.drag.added() !== this.unit().id) return;
      this.drag.added.set(null);
      this.summary().start();
    });
  }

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
    if (event.currentTarget instanceof HTMLElement) carry(event, event.currentTarget);
    this.drag.take(unit);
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
    void this.edit.move(this.unit().id, { kind }, this.title());
  }

  /** A press opens the card; on the name of an open one it ends, as «Listo» does. What is under its field has its own buttons. */
  protected press(event: Event): void {
    if (pressed(event, '.dt-x')) return;
    const said = this.summary();
    if (!said.editing()) said.start();
    else if (pressed(event, 'h3')) void said.commit();
  }

  /** «Abrir»: goes to the part, once what was typed here is written. */
  protected async leave(): Promise<void> {
    if (await this.summary().commit()) await this.work.openBranch(this.unit().id);
  }

  protected open(event?: Event): void {
    // The first press of a double click opened the field: with nothing typed in it, the part opens.
    if (this.summary().typed() || (event && pressed(event, '.dt-x'))) return;
    this.summary().editing.set(false);
    void this.work.openBranch(this.unit().id);
  }
}
