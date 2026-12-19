import { ChangeDetectionStrategy, Component, ViewEncapsulation, computed, inject, input } from '@angular/core';
import { KiButton, KiIcon, KiMenu, KiMenuItem } from '@kimen/angular';
import { es, fill } from '../../../copy/es';
import type { OutlineStation, OutlineView } from '../../../engine/bindings';
import { type Shape, reached, shapeOf, stateWord, stopDay, visibleLines } from '../../../rules/outline-views';
import { OutlineViewsStore } from '../../../state/outline-views.store';
import { gridColumns, selectedStation } from './outline-shared';

/** The three shapes of the legend, in the order of the kit's state words. */
const SHAPES: readonly Shape[] = ['pub', 'bor', 'no'];

/**
 * The top of the Recorrido's card (DocEscaleta): «Recorrido» with the legend of the states (by shape) and of the points of
 * view, «Hilos que se ven» where the author picks the lines drawn, the stations left to right with «Estás aquí» (a click opens
 * a station's units below).
 */
@Component({
  selector: 'vv-outline-route',
  changeDetection: ChangeDetectionStrategy.OnPush,
  encapsulation: ViewEncapsulation.None,
  imports: [KiButton, KiIcon, KiMenu, KiMenuItem],
  template: `
    <div class="de-card-head">
      <h2 class="vv-doc-h2">{{ copy.recorrido }}</h2>
      <div class="de-legend">
        @for (shape of shapes; track shape) {
          <span><span class="vv-st" [attr.data-st]="shape"></span>{{ word(shape) }}</span>
        }
        @if (outline().narrators.length) {
          <span class="de-povs">
            @for (narrator of outline().narrators; track narrator.root) {
              <span class="vv-pov" [attr.data-h]="narrator.tone">{{ narrator.name }}</span>
            }
          </span>
        }
        @if (outline().lines.length) {
          <ki-button id="outline-lines" class="de-lines-button" variant="quaternary" size="xs" aria-haspopup="menu"><ki-icon slot="start" name="sliders-horizontal" />{{ linesShown() }}</ki-button>
          <ki-menu anchor="outline-lines" [label]="copy.linesMenu">
            @for (line of outline().lines; track line.root; let at = $index) {
              <ki-menu-item type="checkbox" [value]="line.root" [checked]="visible().includes(at)" (click)="toggle(line.root)">{{ line.name }}</ki-menu-item>
            }
          </ki-menu>
        }
      </div>
    </div>
    @if (outline().stations.length) {
      <div class="de-grid de-stops" [style.grid-template-columns]="columns()">
        <div class="de-lbl"><b>{{ capital(outline().stationType.plural) }}</b>{{ outline().axisHint }}</div>
        @for (station of outline().stations; track station.id; let at = $index; let last = $last) {
          <button type="button" class="de-stop" [class.de-first]="at === 0" [class.de-last]="last" [class.de-sel]="selected()?.id === station.id"
            [attr.data-l]="at > 0 && at <= reached() ? 'on' : 'off'" [attr.data-r]="at < reached() ? 'on' : 'off'"
            [attr.data-station]="station.id" [attr.aria-label]="label(station)" [attr.aria-pressed]="selected()?.id === station.id" (click)="open(station)">
            @if (outline().here === at) {
              <span class="de-here">{{ copy.here }}</span>
            }
            <span class="de-dot" [attr.data-st]="shape(station)">{{ station.number ?? at + 1 }}</span>
            <span class="de-ename">{{ station.name }}</span>
            <span class="de-edate">{{ day(station) }}</span>
          </button>
        }
      </div>
    } @else {
      <p class="vv-meta de-empty" role="status">{{ empty() }}</p>
    }
  `,
})
export class OutlineRoute {
  readonly workId = input.required<string>();
  readonly outline = input.required<OutlineView>();
  protected readonly copy = es.outlineViews;
  protected readonly shapes = SHAPES;
  private readonly views = inject(OutlineViewsStore);
  protected readonly columns = computed(() => gridColumns(this.outline()));
  protected readonly reached = computed(() => reached(this.outline()));
  protected readonly selected = computed(() => selectedStation(this.outline(), this.views.station(this.workId())));
  protected readonly visible = computed(() => visibleLines(this.outline().lines, this.views.chosenLines(this.workId())));
  protected readonly linesShown = computed(() => fill(this.copy.linesShown, { n: String(this.visible().length) }));
  protected readonly empty = computed(() => {
    const stations = this.outline().stationType;
    return fill(stations.gender === 'feminine' ? this.copy.emptyFeminine : this.copy.empty, { stations: stations.plural });
  });

  protected capital(word: string): string {
    return word ? `${word[0]?.toLocaleUpperCase('es') ?? ''}${word.slice(1)}` : word;
  }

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
