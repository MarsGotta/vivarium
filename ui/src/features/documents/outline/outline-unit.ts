import { ChangeDetectionStrategy, Component, ViewEncapsulation, computed, inject, input, viewChild } from '@angular/core';
import type { OutlineUnit, OutlineView } from '../../../engine/bindings';
import { readingFoot, shapeOf, unitFoot } from '../../../rules/outline-views';
import { OutlineViewsStore } from '../../../state/outline-views.store';
import { WorkStore } from '../../../state/work.store';
import { OutlineFound } from './outline-found';
import { OutlineNarratorTag } from './outline-narrator';
import { OutlineSummary } from './outline-summary';

/**
 * One unit of the open station (DocEscaleta): its name, who tells it, what happens in it, changed where it is, and its
 * state. A double click or ⌘↵ opens the part; Enter edits its summary.
 */
@Component({
  selector: 'vv-outline-unit',
  changeDetection: ChangeDetectionStrategy.OnPush,
  encapsulation: ViewEncapsulation.None,
  imports: [OutlineNarratorTag, OutlineSummary, OutlineFound],
  template: `
    <article class="de-part" tabindex="0" [attr.data-st]="shape()" [attr.data-cur]="unit().current ? '' : null" [attr.data-unit]="unit().id"
      [attr.data-ed]="said.editing() ? '' : null" [attr.data-changed]="changed() ? '' : null" (dblclick)="open()" (keydown)="key($event)">
      <h3>{{ name() }}</h3>
      @if (narrative()) { <vv-outline-narrator [outline]="outline()" [unit]="unit()" /> }
      <vv-outline-summary #said [unit]="unit()" />
      <vv-outline-found [part]="unit().id" />
      <footer><span class="vv-st" [attr.data-st]="shape()"></span>{{ foot() }}</footer>
    </article>
  `,
})
export class OutlineUnitCard {
  readonly outline = input.required<OutlineView>();
  readonly unit = input.required<OutlineUnit>();
  private readonly views = inject(OutlineViewsStore);
  private readonly work = inject(WorkStore);
  private readonly summary = viewChild.required<OutlineSummary>('said');
  protected readonly shape = computed(() => shapeOf(this.unit().state));
  /** The eve by its level's name: who tells it stands in the tag below. */
  protected readonly name = computed(() => (this.unit().eve ? (this.outline().eveType?.label ?? this.unit().title) : this.unit().title));
  protected readonly narrative = this.work.narrative;
  protected readonly foot = computed(() => (this.narrative() ? unitFoot(this.unit(), this.outline()) : readingFoot(this.unit(), this.outline())));
  protected readonly changed = computed(() => this.views.marked().has(this.unit().id));

  protected open(): void {
    // The first press of a double click opened the field: with nothing typed in it, the part opens.
    if (this.summary().typed()) return;
    this.summary().editing.set(false);
    void this.work.openBranch(this.unit().id);
  }

  /** Keys typed in what is edited inside the card stay there. */
  protected key(event: KeyboardEvent): void {
    if (event.key !== 'Enter' || event.target !== event.currentTarget) return;
    event.preventDefault();
    if (event.metaKey) this.open();
    else this.summary().start();
  }
}
