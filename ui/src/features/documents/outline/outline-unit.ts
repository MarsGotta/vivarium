import { ChangeDetectionStrategy, Component, ViewEncapsulation, computed, inject, input, viewChild } from '@angular/core';
import { KiButton, KiIcon, KiIconButton } from '@kimen/angular';
import { es } from '../../../copy/es';
import type { OutlineUnit, OutlineView } from '../../../engine/bindings';
import { readingFoot, shapeOf, unitFoot } from '../../../rules/documents/outline-views';
import { OutlineViewsStore } from '../../../state/documents/outline-views.store';
import { WorkStore } from '../../../state/writing/work.store';
import { OpenWorkStore } from '../../../state/tree/open-work.store';
import { OutlineFound } from './outline-found';
import { OutlineNarratorTag } from './outline-narrator';
import { OutlineSummary } from './outline-summary';

/**
 * One unit of the open station (DocEscaleta): its name, who tells it, what happens in it, changed where it is, and its
 * state. A pencil says it can be changed, and while it is being written «Listo» and «Cancelar» take the place of the state.
 * A double click or ⌘↵ opens the part; Enter edits its summary.
 */
@Component({
  selector: 'vv-outline-unit',
  changeDetection: ChangeDetectionStrategy.OnPush,
  encapsulation: ViewEncapsulation.None,
  imports: [KiButton, KiIcon, KiIconButton, OutlineNarratorTag, OutlineSummary, OutlineFound],
  template: `
    <article class="de-part" tabindex="0" role="group" [attr.aria-label]="name()" [attr.data-st]="shape()" [attr.data-cur]="unit().current ? '' : null" [attr.data-unit]="unit().id"
      [attr.data-ed]="said.editing() ? '' : null" [attr.data-changed]="changed() ? '' : null" (focusout)="said.left($event)" (dblclick)="open()" (keydown)="key($event)">
      <h3>{{ name() }}</h3>
      @if (told()) { <vv-outline-narrator [outline]="outline()" [unit]="unit()" /> }
      <vv-outline-summary #said [unit]="unit()" />
      <vv-outline-found [part]="unit().id" />
      @if (said.editing()) {
        <footer class="de-ways">
          <ki-button variant="quaternary" size="xs" (click)="said.commit()">{{ copy.done }}</ki-button>
          <ki-button variant="quaternary" size="xs" (click)="said.cancel()">{{ copy.cancel }}</ki-button>
        </footer>
      } @else {
        <span class="de-ed"><ki-icon-button variant="quaternary" size="xs" [label]="copy.pencil" (click)="said.start($event)"><ki-icon name="pencil" /></ki-icon-button></span>
        <footer><span class="vv-st" [attr.data-st]="shape()"></span>{{ foot() }}</footer>
      }
    </article>
  `,
})
export class OutlineUnitCard {
  readonly outline = input.required<OutlineView>();
  readonly unit = input.required<OutlineUnit>();
  protected readonly copy = es.outlineViews;
  private readonly views = inject(OutlineViewsStore);
  private readonly work = inject(WorkStore);
  private readonly openWork = inject(OpenWorkStore);
  private readonly summary = viewChild.required<OutlineSummary>('said');
  protected readonly shape = computed(() => shapeOf(this.unit().state));
  /** The eve by its level's name: who tells it stands in the tag below. */
  protected readonly name = computed(() => (this.unit().eve ? (this.outline().eveType?.label ?? this.unit().title) : this.unit().title));
  private readonly narrative = this.openWork.narrative;
  protected readonly told = this.openWork.told;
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
