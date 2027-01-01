import { ChangeDetectionStrategy, Component, ViewEncapsulation, computed, inject, input, output } from '@angular/core';
import { KiIcon } from '@kimen/angular';
import { es, fill } from '../../../copy/es';
import type { OutlineStation, OutlineView } from '../../../engine/bindings';
import { stationTip } from '../../../rules/documents/outline-edit';
import { type Shape, capitalized, reached, shapeOf, stateWord, stopDay, visibleLines } from '../../../rules/documents/outline-views';
import { Tip } from '../../../shared/tip';
import { OutlineViewsStore } from '../../../state/documents/outline-views.store';
import { OpenWorkStore } from '../../../state/tree/open-work.store';
import { gridColumns, selectedStation } from './outline-shared';

/** The three shapes of the legend, in the order of the kit's state words. */
const SHAPES: readonly Shape[] = ['pub', 'bor', 'no'];

/**
 * The top of the Recorrido's card (DocEscaleta): «Recorrido» with the legend of the states (by shape), the threads' chips,
 * which hide and show each line, and the stations left to right with «Estás aquí». Pointing at a stop says what happens
 * there; pressing it opens its units below.
 */
@Component({
  selector: 'vv-outline-route',
  changeDetection: ChangeDetectionStrategy.OnPush,
  encapsulation: ViewEncapsulation.None,
  imports: [KiIcon, Tip],
  template: `
    @if (narrative()) {
    <div class="de-card-head">
      <h2 class="vv-doc-h2">{{ copy.recorrido }}</h2>
      <div class="de-legend">
        @for (shape of shapes; track shape) {
          <span><span class="vv-st" [attr.data-st]="shape"></span>{{ word(shape) }}</span>
        }
        @if (outline().lines.length || outline().threadType) {
          <span class="de-chips" role="group" [attr.aria-label]="copy.threadsLabel">
            {{ copy.threads }}
            @for (line of outline().lines; track line.root; let at = $index) {
              <button type="button" class="vv-chip de-chip" [attr.aria-pressed]="visible().includes(at)" (click)="toggle(line.root)">{{ line.name }}</button>
            }
            @if (outline().threadType) {
              <button type="button" class="vv-chip de-chip de-new-thread" [attr.aria-label]="copy.addThread" [attr.title]="copy.addThread" (click)="thread.emit()"><ki-icon name="plus" aria-hidden="true" /></button>
            }
          </span>
        }
      </div>
    </div>
    }
    <div class="de-grid de-stops" [style.grid-template-columns]="columns()">
      <div class="de-lbl"><b>{{ plural() }}</b>{{ outline().axisHint }}</div>
      @for (station of outline().stations; track station.id; let at = $index; let last = $last) {
        <button type="button" class="de-stop" [class.de-first]="at === 0" [class.de-last]="last" [class.de-sel]="selected()?.id === station.id"
          [attr.data-l]="at > 0 && at <= reached() ? 'on' : 'off'" [attr.data-r]="at < reached() ? 'on' : 'off'"
          [attr.data-station]="station.id" [attr.aria-label]="label(station)" [attr.aria-pressed]="selected()?.id === station.id"
          [vvTip]="tips()[at] ?? null" (click)="open(station)">
          @if (narrative() && outline().here === at) {
            <span class="de-here">{{ copy.here }}</span>
          }
          <span class="de-dot" [attr.data-st]="shape(station)">{{ station.number ?? at + 1 }}</span>
          <span class="de-ename">{{ station.name }}</span>
          @if (narrative()) { <span class="de-edate">{{ day(station) }}</span> }
        </button>
      }
    </div>
  `,
})
export class OutlineRoute {
  readonly workId = input.required<string>();
  readonly outline = input.required<OutlineView>();
  /** «Añadir el hilo». */
  readonly thread = output<void>();
  protected readonly copy = es.outlineViews;
  protected readonly shapes = SHAPES;
  private readonly views = inject(OutlineViewsStore);
  protected readonly narrative = inject(OpenWorkStore).narrative;
  protected readonly columns = computed(() => gridColumns(this.outline()));
  protected readonly reached = computed(() => reached(this.outline()));
  protected readonly selected = computed(() => selectedStation(this.outline(), this.views.station(this.workId())));
  protected readonly visible = computed(() => visibleLines(this.outline().lines, this.views.chosenLines(this.workId())));
  protected readonly plural = computed(() => capitalized(this.outline().stationType.plural));
  protected readonly tips = computed(() => this.outline().stations.map((station, at) => stationTip(station, at, this.outline())));

  protected word(shape: Shape): string {
    return stateWord(shape === 'pub' ? 'published' : shape === 'bor' ? 'draft' : 'toWrite', this.outline().states);
  }

  protected shape(station: OutlineStation): Shape {
    return shapeOf(station.state);
  }

  protected day(station: OutlineStation): string {
    return stopDay(station.from);
  }

  protected label(station: OutlineStation): string {
    return fill(this.copy.station, { label: station.heading, state: stateWord(station.state, this.outline().states) });
  }

  protected open(station: OutlineStation): void {
    this.views.openStation(this.workId(), station.id);
  }

  protected toggle(root: string): void {
    const drawn = this.visible().map((at) => this.outline().lines[at]?.root ?? '');
    this.views.toggleLine(this.workId(), root, drawn);
  }
}
