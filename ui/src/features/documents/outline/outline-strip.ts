import { ChangeDetectionStrategy, Component, ViewEncapsulation, computed, inject, input, output, signal } from '@angular/core';
import { KiButton, KiIcon } from '@kimen/angular';
import { agree, es, fill } from '../../../copy/es';
import type { OutlineStation, OutlineUnit, OutlineView } from '../../../engine/bindings';
import { capitalized, columnMeta, groupToAddIn, stopDay } from '../../../rules/documents/outline-views';
import { OutlineEditStore } from '../../../state/documents/outline-edit.store';
import { OutlineViewsStore } from '../../../state/documents/outline-views.store';
import { OpenWorkStore } from '../../../state/tree/open-work.store';
import { DocRuns } from '../doc-prose';
import { InPlace } from '../in-place';
import { selectedStation } from './outline-shared';
import { OutlineStationCard } from './outline-station-card';
import { OutlineStripEnd } from './outline-strip-end';
import { OutlineUnitCard } from './outline-unit';

/**
 * The open station below the Recorrido (DocEscaleta): its heading with its day and how much it holds, the outline's reading
 * rules folded, «Editar» and «Mover en el Tablero», and its units one by one. «+» between two of them adds another one
 * when what follows is not published, so the published keep their numbers.
 */
@Component({
  selector: 'vv-outline-strip',
  changeDetection: ChangeDetectionStrategy.OnPush,
  encapsulation: ViewEncapsulation.None,
  imports: [KiButton, KiIcon, DocRuns, InPlace, OutlineStationCard, OutlineStripEnd, OutlineUnitCard],
  template: `
    @if (station(); as station) {
      <div class="de-sec">
        <h2 class="vv-doc-h2">{{ station.heading }} <span class="vv-meta">{{ meta() }}</span></h2>
        <span class="de-actions">
          @if (outline().rules) {
            <ki-button class="de-rules-button" variant="quaternary" size="xs" [attr.aria-expanded]="views.rulesOpen()" (click)="views.rulesOpen.set(!views.rulesOpen())"><ki-icon slot="start" name="book-open" />{{ rulesLabel() }}</ki-button>
          }
          <ki-button class="de-edit-station" variant="quaternary" size="xs" [attr.aria-expanded]="editing()" (click)="editing.set(!editing())"><ki-icon slot="start" name="pencil" />{{ editLabel() }}</ki-button>
          @if (narrative()) {
            <ki-button class="de-board-button" variant="quaternary" size="xs" (click)="board.emit()"><ki-icon slot="start" name="columns-3" />{{ moveLabel() }}</ki-button>
          }
        </span>
        @if (editing()) {
          <vv-outline-station-card [outline]="outline()" [station]="station" (closed)="editing.set(false)" />
        }
      </div>
      @if (views.rulesOpen()) {
        <div class="de-rules" [vvInPlace]="rulesBlock()">
          <ol [attr.aria-label]="copy.rulesLabel">
            @for (rule of outline().rules?.rules ?? []; track $index) {
              <li class="de-rule" data-line [vvInPlace]="rulesBlock() ? '' : rule.blockId">@if (rule.title) {<b>{{ rule.title }}.</b>&ngsp;}<span [vvRuns]="rule.body"></span></li>
            }
          </ol>
        </div>
      }
      @if (station.units.length) {
        <div class="de-strip">
          @for (unit of station.units; track unit.id; let at = $index) {
            @if (canAdd()[at]) {
              <button type="button" class="vv-plain de-mas" [attr.aria-label]="addHere()" [attr.title]="addHere()" (click)="add(station, unit)"><ki-icon name="plus" aria-hidden="true" /></button>
            } @else if (at > 0) {
              <span class="de-gap"></span>
            }
            <vv-outline-unit [outline]="outline()" [unit]="unit" />
          }
          <vv-outline-strip-end [index]="!narrative()" [label]="addHere()" [noun]="newUnit()" (add)="add(station, null)" />
        </div>
        <p class="vv-meta de-keys">{{ copy.summaryKeys }}</p>
      } @else {
        <div class="de-nothing">
          <p>{{ copy.firstUnitQuestion }}</p>
          <ki-button class="de-first-unit" variant="quaternary" size="sm" (click)="add(station, null)"><ki-icon slot="start" name="plus" />{{ firstUnit() }}</ki-button>
        </div>
      }
    }
  `,
})
export class OutlineStrip {
  readonly workId = input.required<string>();
  readonly outline = input.required<OutlineView>();
  /** «Mover en el Tablero». */
  readonly board = output<void>();
  protected readonly copy = es.outlineViews;
  protected readonly views = inject(OutlineViewsStore);
  private readonly edit = inject(OutlineEditStore);
  protected readonly narrative = inject(OpenWorkStore).narrative;
  protected readonly newUnit = computed(() => capitalized(this.outline().unitType.noun));
  protected readonly editing = signal(false);
  protected readonly station = computed(() => selectedStation(this.outline(), this.views.station(this.workId())));
  protected readonly meta = computed(() => {
    const station = this.station();
    if (!station) return '';
    const day = this.narrative() ? stopDay(station.from) : '';
    return [day, station.units.length ? columnMeta(station, this.outline()) : ''].filter(Boolean).join(' · ');
  });
  protected readonly rulesLabel = computed(() => {
    const rules = this.outline().rules;
    if (!rules) return '';
    const n = rules.rules.length;
    return fill(this.copy.rules, { title: rules.title, n: String(n), rules: n === 1 ? this.copy.ruleWords.one : this.copy.ruleWords.many });
  });
  /** The list the reading rules are, which is written whole; none when each is a paragraph of its own. */
  protected readonly rulesBlock = computed(() => {
    const [first, ...others] = this.outline().rules?.rules ?? [];
    return first && others.every((rule) => rule.blockId === first.blockId) ? first.blockId : '';
  });
  protected readonly editLabel = computed(() => fill(this.copy.editStation, { noun: this.outline().stationType.noun }));
  protected readonly moveLabel = computed(() => fill(this.copy.moveInBoard, { units: this.outline().unitType.plural }));
  protected readonly addHere = computed(() => {
    const type = this.outline().unitType;
    return fill(agree(this.copy.addHere, type.gender), { noun: type.noun });
  });
  protected readonly firstUnit = computed(() => {
    const type = this.outline().unitType;
    return fill(agree(this.copy.firstUnit, type.gender), { noun: type.noun });
  });
  /** Whether a unit can be added before each one: between two, when the one that follows is not published. */
  protected readonly canAdd = computed(() => (this.station()?.units ?? []).map((unit, at) => at > 0 && unit.state !== 'published' && !unit.eve));

  /** Before `before`, or at the end of the station. */
  protected add(station: OutlineStation, before: OutlineUnit | null): void {
    void this.edit.change({ kind: 'addUnit', parent: groupToAddIn(station, before), before: before?.id ?? null });
  }
}
