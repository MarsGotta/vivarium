import { ChangeDetectionStrategy, Component, ViewEncapsulation, computed, inject, input } from '@angular/core';
import { es } from '../../../copy/es';
import type { OutlineStation, OutlineView } from '../../../engine/bindings';
import { groupTip, unitTip } from '../../../rules/documents/outline-edit';
import { capitalized, shapeOf } from '../../../rules/documents/outline-views';
import { Tip } from '../../../shared/tip';
import { OutlineViewsStore } from '../../../state/documents/outline-views.store';
import { gridColumns } from './outline-shared';

/**
 * A row of the Recorrido (DocEscaleta), aligned with the stations: the groups of each one coloured by who tells them
 * («Capítulos · quién narra»), who tells its eve («Víspera · sin decidir»), or its units by their state, full, half or
 * empty («Partes»). Groups and eves have their row only where some station has one. Pointing at a group or a unit says what
 * happens there; pressing it opens its station.
 */
@Component({
  selector: 'vv-outline-rows',
  changeDetection: ChangeDetectionStrategy.OnPush,
  encapsulation: ViewEncapsulation.None,
  imports: [Tip],
  template: `
    @if (part() === 'knows') {
      <div class="de-grid de-row de-knows" [style.grid-template-columns]="columns()">
        <div class="de-lbl"><b>{{ copy.knows }}</b>{{ copy.knowsHint }}</div>
        @for (station of outline().stations; track station.id) {
          <button type="button" class="vv-plain de-known" (click)="open(station)">{{ station.summary }}</button>
        }
      </div>
    } @else if (part() === 'eves') {
      @if (eveType(); as eve) {
        <div class="de-grid de-eves" [style.grid-template-columns]="columns()">
          <div class="de-lbl"><b>{{ eve.label }}</b>{{ outline().eveHint ?? '' }}</div>
          @for (station of outline().stations; track station.id) {
            <div class="de-vis">{{ station.eveNarrator ?? '' }}@if (!station.eveNarrator && station.hasEve) {<i>{{ copy.undecided }}</i>}</div>
          }
        </div>
      }
    } @else if (part() === 'groups') {
      @if (groupType(); as groups) {
        <div class="de-grid de-row de-groups" [style.grid-template-columns]="columns()">
          <div class="de-lbl"><b>{{ capital(groups.plural) }}</b>{{ outline().narrators.length ? copy.groupsHint : '' }}</div>
          @for (column of groupColumns(); track column.station.id) {
            <div class="de-caps">
              @for (group of column.groups; track group.id) {
                <button type="button" class="vv-plain de-cap" [attr.data-h]="group.tone" [attr.aria-label]="group.tip.title" [vvTip]="group.tip" (click)="open(column.station)">{{ group.chip }}</button>
              }
            </div>
          }
        </div>
      }
    } @else {
      <div class="de-grid de-row de-units" [style.grid-template-columns]="columns()">
        <div class="de-lbl"><b>{{ capital(outline().unitType.plural) }}</b></div>
        @for (column of unitColumns(); track column.station.id) {
          <div class="de-parts">
            @for (unit of column.units; track unit.id) {
              <button type="button" class="vv-plain de-unit" [attr.aria-label]="unit.tip.title" [vvTip]="unit.tip" (click)="open(column.station)"><span class="de-sq" [attr.data-st]="unit.shape"></span></button>
            }
          </div>
        }
      </div>
    }
  `,
})
export class OutlineRows {
  readonly workId = input.required<string>();
  readonly outline = input.required<OutlineView>();
  readonly part = input.required<'groups' | 'eves' | 'units' | 'knows'>();
  protected readonly copy = es.outlineViews;
  private readonly views = inject(OutlineViewsStore);
  protected readonly columns = computed(() => gridColumns(this.outline()));
  protected readonly eveType = computed(() => (this.outline().stations.some((station) => station.hasEve || station.eveNarrator) ? this.outline().eveType : null));
  protected readonly groupType = computed(() => (this.outline().stations.some((station) => station.groups.length) ? this.outline().groupType : null));
  protected readonly capital = capitalized;
  protected readonly groupColumns = computed(() =>
    this.outline().stations.map((station) => ({
      station,
      groups: station.groups.map((group, at) => {
        const number = group.number ?? group.label;
        return {
          id: group.id,
          tone: group.tone ?? 0,
          chip: group.narrator ? `${number} · ${[...group.narrator][0] ?? ''}` : number,
          tip: groupTip(group, at, station, this.outline()),
        };
      }),
    })),
  );
  protected readonly unitColumns = computed(() =>
    this.outline().stations.map((station) => ({
      station,
      units: station.units.map((unit) => ({ id: unit.id, shape: shapeOf(unit.state), tip: unitTip(unit, this.outline()) })),
    })),
  );

  protected open(station: OutlineStation): void {
    this.views.openStation(this.workId(), station.id);
  }
}
