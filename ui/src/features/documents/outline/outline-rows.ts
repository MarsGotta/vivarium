import { ChangeDetectionStrategy, Component, ViewEncapsulation, computed, input } from '@angular/core';
import { es } from '../../../copy/es';
import type { OutlineGroup, OutlineUnit, OutlineView } from '../../../engine/bindings';
import { capitalized, shapeOf, unitsDone } from '../../../rules/outline-views';
import { gridColumns } from './outline-shared';

/**
 * A row of the Recorrido (DocEscaleta), aligned with the stations: the groups of each one coloured by who tells them
 * («Capítulos · color = punto de vista»), who tells its eve («Víspera · sin decidir»), or its units by their state, full,
 * half or empty («Partes · 17 de 41 publicadas»).
 */
@Component({
  selector: 'vv-outline-rows',
  changeDetection: ChangeDetectionStrategy.OnPush,
  encapsulation: ViewEncapsulation.None,
  template: `
    @if (part() === 'eves') {
      @if (outline().eveType; as eve) {
        <div class="de-grid de-eves" [style.grid-template-columns]="columns()">
          <div class="de-lbl"><b>{{ eve.label }}</b>{{ outline().eveHint ?? '' }}</div>
          @for (station of outline().stations; track station.id) {
            <div class="de-vis">{{ station.eveNarrator ?? '' }}@if (!station.eveNarrator && station.hasEve) {<i>{{ copy.undecided }}</i>}</div>
          }
        </div>
      }
    } @else if (part() === 'groups') {
      @if (outline().groupType; as groups) {
        <div class="de-grid de-row de-groups" [style.grid-template-columns]="columns()">
          <div class="de-lbl"><b>{{ capital(groups.plural) }}</b>{{ outline().narrators.length ? copy.groupsHint : '' }}</div>
          @for (station of outline().stations; track station.id) {
            <div class="de-caps">
              @for (group of station.groups; track group.id) {
                <span class="de-cap" [attr.data-h]="group.tone ?? 0" [attr.title]="title(group)">{{ chip(group) }}</span>
              }
            </div>
          }
        </div>
      }
    } @else {
      <div class="de-grid de-row de-units" [style.grid-template-columns]="columns()">
        <div class="de-lbl"><b>{{ capital(outline().unitType.plural) }}</b>{{ done() }}</div>
        @for (station of outline().stations; track station.id) {
          <div class="de-parts">
            @for (unit of station.units; track unit.id) {
              <span class="de-sq" [attr.data-st]="shape(unit)" [attr.title]="unit.code"></span>
            }
          </div>
        }
      </div>
    }
  `,
})
export class OutlineRows {
  readonly outline = input.required<OutlineView>();
  readonly part = input.required<'groups' | 'eves' | 'units'>();
  protected readonly copy = es.outlineViews;
  protected readonly columns = computed(() => gridColumns(this.outline()));
  protected readonly done = computed(() => unitsDone(this.outline()));
  protected readonly capital = capitalized;

  /** «7 · E»: the group's number and the first letter of who tells it. */
  protected chip(group: OutlineGroup): string {
    const number = group.number ?? group.label;
    return group.narrator ? `${number} · ${[...group.narrator][0] ?? ''}` : number;
  }

  protected title(group: OutlineGroup): string {
    return group.narrator ? `${group.number ?? group.label} · ${group.narrator}` : group.label;
  }

  protected shape(unit: OutlineUnit): string {
    return shapeOf(unit.state);
  }
}
