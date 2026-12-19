import { NgTemplateOutlet } from '@angular/common';
import { ChangeDetectionStrategy, Component, ViewEncapsulation, computed, inject, input, output } from '@angular/core';
import { KiButton, KiIcon } from '@kimen/angular';
import { es, fill } from '../../../copy/es';
import type { OutlineUnit, OutlineView } from '../../../engine/bindings';
import { composition, shapeOf, spanOf, unitFoot } from '../../../rules/outline-views';
import { OutlineViewsStore } from '../../../state/outline-views.store';
import { WorkStore } from '../../../state/work.store';
import { DocRuns } from '../doc-prose';
import { InPlace } from '../in-place';
import { selectedStation } from './outline-shared';

/**
 * The open station below the Recorrido (DocEscaleta): its heading with its days and what it holds, the outline's reading
 * rules folded («Cómo leerla · 6 reglas»), «Abrir en el tablero», and its units one by one with who tells each, its line and
 * its state. A double click on a card edits its paragraph of the outline in place; a card the outline says nothing about
 * opens its part, as Enter does on any card.
 */
@Component({
  selector: 'vv-outline-strip',
  changeDetection: ChangeDetectionStrategy.OnPush,
  encapsulation: ViewEncapsulation.None,
  imports: [NgTemplateOutlet, KiButton, KiIcon, DocRuns, InPlace],
  template: `
    @if (station(); as station) {
      <div class="de-sec">
        <h2 class="vv-doc-h2">{{ station.heading }} <span class="vv-meta">{{ meta() }}</span></h2>
        <span class="de-actions">
          @if (outline().rules) {
            <ki-button class="de-rules-button" variant="quaternary" size="xs" [attr.aria-expanded]="views.rulesOpen()" (click)="views.rulesOpen.set(!views.rulesOpen())"><ki-icon slot="start" name="book-open" />{{ rulesLabel() }}</ki-button>
          }
          <ki-button class="de-board-button" variant="quaternary" size="xs" (click)="board.emit()"><ki-icon slot="start" name="columns-3" />{{ copy.openBoard }}</ki-button>
        </span>
      </div>
      @if (views.rulesOpen()) {
        <ol class="de-rules" [attr.aria-label]="copy.rulesLabel">
          @for (rule of outline().rules?.rules ?? []; track $index) {
            <li class="de-rule" [vvInPlace]="rule.blockId">@if (rule.title) {<b>{{ rule.title }}.</b> }<span [vvRuns]="rule.body"></span></li>
          }
        </ol>
      }
      <div class="de-strip" [style.grid-template-columns]="columns()">
        @for (unit of station.units; track unit.id) {
          <ng-template #card>
            <h3>{{ unit.title }}</h3>
            @if (unit.narrator) {
              <span><span class="vv-pov" [attr.data-h]="unit.tone ?? 0">{{ unit.narrator }}</span></span>
            }
            <p [vvRuns]="unit.line"></p>
            <footer><span class="vv-st" [attr.data-st]="shape(unit)"></span>{{ foot(unit) }}</footer>
          </ng-template>
          @if (unit.lineBlock; as block) {
            <article class="de-part" tabindex="0" [attr.data-st]="shape(unit)" [attr.data-cur]="unit.current ? '' : null" [attr.data-unit]="unit.id" [vvInPlace]="block" (keydown.enter)="enter($event, unit)"><ng-container [ngTemplateOutlet]="card" /></article>
          } @else {
            <article class="de-part" tabindex="0" [attr.data-st]="shape(unit)" [attr.data-cur]="unit.current ? '' : null" [attr.data-unit]="unit.id" (dblclick)="openPart(unit)" (keydown.enter)="enter($event, unit)"><ng-container [ngTemplateOutlet]="card" /></article>
          }
        }
      </div>
    }
  `,
})
export class OutlineStrip {
  readonly workId = input.required<string>();
  readonly outline = input.required<OutlineView>();
  /** «Abrir en el tablero». */
  readonly board = output<void>();
  protected readonly copy = es.outlineViews;
  protected readonly views = inject(OutlineViewsStore);
  private readonly work = inject(WorkStore);
  protected readonly station = computed(() => selectedStation(this.outline(), this.views.station(this.workId())));
  protected readonly columns = computed(() => `repeat(${Math.max(this.station()?.units.length ?? 0, 7)}, minmax(0, 1fr))`);
  protected readonly meta = computed(() => {
    const station = this.station();
    if (!station) return '';
    const span = spanOf(station.from, station.to);
    const holds = composition(station, this.outline());
    return span ? `${span} · ${holds}` : holds;
  });
  protected readonly rulesLabel = computed(() => {
    const rules = this.outline().rules;
    if (!rules) return '';
    const n = rules.rules.length;
    return fill(this.copy.rules, { title: rules.title, n: String(n), rules: n === 1 ? this.copy.ruleWords.one : this.copy.ruleWords.many });
  });

  protected shape(unit: OutlineUnit): string {
    return shapeOf(unit.state);
  }

  protected foot(unit: OutlineUnit): string {
    return unitFoot(unit, this.outline());
  }

  protected openPart(unit: OutlineUnit): void {
    void this.work.openBranch(unit.id);
  }

  /** Enter on the card itself opens its part; Enter inside its paragraph edited in place stays there. */
  protected enter(event: Event, unit: OutlineUnit): void {
    if (event.target === event.currentTarget) this.openPart(unit);
  }
}
