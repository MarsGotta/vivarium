import { NgTemplateOutlet } from '@angular/common';
import { ChangeDetectionStrategy, Component, ViewEncapsulation, computed, inject, input } from '@angular/core';
import { es } from '../../../copy/es';
import type { OutlineUnit, OutlineView } from '../../../engine/bindings';
import { initials } from '../../../rules/connections';
import { capitalized, cardTone, dropSide, moveKey, shapeOf, visibleLines } from '../../../rules/outline-views';
import { OutlineViewsStore } from '../../../state/outline-views.store';
import { WorkStore } from '../../../state/work.store';
import { DocRuns } from '../doc-prose';
import { InPlace } from '../in-place';
import { BoardDrag } from './board-drag';

/**
 * A unit on the Tablero (DocEscaletaTablero): its name and its state by shape, its line, the roots it names as initials, its
 * edge in the tone of who tells it or of the line it names. It is dragged to another place, or moved with ⌥↑ and ⌥↓; a double
 * click edits its paragraph of the outline in place, or opens its part when the outline says nothing about it; Enter opens it.
 */
@Component({
  selector: 'vv-outline-card',
  changeDetection: ChangeDetectionStrategy.OnPush,
  encapsulation: ViewEncapsulation.None,
  imports: [NgTemplateOutlet, DocRuns, InPlace],
  template: `
    @if (before()) {
      <div class="dt-drop" aria-hidden="true"></div>
    }
    <ng-template #content>
      <h3>{{ unit().card }}<span class="vv-st" [attr.data-st]="shape()"></span></h3>
      @if (unit().line.length) {
        <p [vvRuns]="unit().line"></p>
      } @else if (unit().state === 'toWrite') {
        <p>{{ toWrite() }}</p>
      }
      @if (unit().roots.length) {
        <div class="dt-who">
          @for (root of unit().roots; track root.id) {
            <span class="vv-ini" [attr.title]="root.name">{{ initials(root.name) }}</span>
          }
        </div>
      }
    </ng-template>
    @if (unit().lineBlock; as block) {
      <article class="dt-card" tabindex="0" [attr.data-h]="tone()" [attr.data-st]="shape()" [attr.data-cur]="unit().current ? '' : null" [attr.data-drag]="dragged() ? '' : null"
        [attr.data-unit]="unit().id" [attr.draggable]="unit().movable" [attr.aria-description]="unit().movable ? moveHint : null" [vvInPlace]="block"
        (dragstart)="start($event)" (dragover)="over($event)" (drop)="dropped($event)" (keydown)="key($event)">
        <ng-container [ngTemplateOutlet]="content" />
      </article>
    } @else {
      <article class="dt-card" tabindex="0" [attr.data-h]="tone()" [attr.data-st]="shape()" [attr.data-cur]="unit().current ? '' : null" [attr.data-drag]="dragged() ? '' : null"
        [attr.data-unit]="unit().id" [attr.draggable]="unit().movable" [attr.aria-description]="unit().movable ? moveHint : null"
        (dragstart)="start($event)" (dragover)="over($event)" (drop)="dropped($event)" (keydown)="key($event)" (dblclick)="open()">
        <ng-container [ngTemplateOutlet]="content" />
      </article>
    }
    @if (after()) {
      <div class="dt-drop" aria-hidden="true"></div>
    }
  `,
})
export class OutlineCard {
  readonly workId = input.required<string>();
  readonly outline = input.required<OutlineView>();
  readonly unit = input.required<OutlineUnit>();
  protected readonly moveHint = es.outlineViews.moveHint;
  private readonly views = inject(OutlineViewsStore);
  private readonly work = inject(WorkStore);
  private readonly drag = inject(BoardDrag);
  protected readonly shape = computed(() => shapeOf(this.unit().state));
  protected readonly toWrite = computed(() => `${capitalized(this.outline().states[2] ?? '')}.`);
  protected readonly tone = computed(() => {
    const visible = visibleLines(this.outline().lines, this.views.chosenLines(this.workId()));
    return cardTone(this.unit(), this.views.colour(), visible, this.outline().lines) ?? 0;
  });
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
    this.drag.dropped();
  }

  /** ⌥↑ and ⌥↓ move the part, as in the navigator; Enter opens it. */
  protected key(event: KeyboardEvent): void {
    // Keys typed in the paragraph edited in place stay there.
    if (event.target !== event.currentTarget) return;
    if (event.key === 'Enter') {
      this.open();
      return;
    }
    const kind = moveKey(event);
    if (!kind || !this.unit().movable) return;
    event.preventDefault();
    void this.drag.move(this.unit().id, { kind });
  }

  protected open(): void {
    void this.work.openBranch(this.unit().id);
  }
}
