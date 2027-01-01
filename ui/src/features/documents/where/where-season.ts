import { ChangeDetectionStrategy, Component, computed, inject, input } from '@angular/core';
import { KiProgress } from '@kimen/angular';
import { es, fill } from '../../../copy/es';
import type { SeasonStop, WhereWeAreView } from '../../../engine/bindings';
import { type Unit, forecastLine, monthLine, progressLabel, publishedLine, seasonMeta, weekLine } from '../../../rules/documents/where-we-are';
import { documentName } from '../../../rules/documents/outline-views';
import { WorkStore } from '../../../state/writing/work.store';
import { OpenWorkStore } from '../../../state/tree/open-work.store';

/** How a stop of the run is drawn: full when it is out, a ring when it is the one being written, empty when it is to come. */
const SHAPES = { published: 'pub', current: 'bor', ahead: 'no' } as const;

/**
 * «La temporada»: one dot per plan of the work (published, being written, to come), how many parts are out, «Abrir la
 * escaleta», and the week's two figures: «Esta semana» and «A este ritmo».
 */
@Component({
  selector: 'vv-where-season',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiProgress],
  templateUrl: './where-season.html',
  styleUrls: ['./where-shared.css', './where-season.css'],
  host: { '[hidden]': '!view().season' },
})
export class WhereSeason {
  readonly view = input.required<WhereWeAreView>();
  readonly heading = input('');
  readonly unit = input.required<Unit>();
  private readonly work = inject(WorkStore);
  private readonly openWork = inject(OpenWorkStore);
  protected readonly copy = es.whereView;
  /** «Abrir la escaleta», or the name the kit or the author gives the work's outline (P19). */
  protected readonly openOutlineLabel = computed(() => {
    const name = documentName(this.openWork.work()?.documents, 'outline');
    if (name === this.copy.indexName) return this.copy.openIndex;
    return name === es.documents.outline ? this.copy.openOutline : fill(this.copy.openNamed, { name });
  });

  protected readonly meta = computed(() => {
    const season = this.view().season;
    return season ? seasonMeta(season) : null;
  });
  protected readonly published = computed(() => {
    const season = this.view().season;
    return season ? publishedLine(season, this.unit(), this.view().together) : '';
  });
  protected readonly progressLabel = computed(() => progressLabel(this.unit(), this.view().together));
  protected readonly week = computed(() => {
    const { week, together } = this.view();
    if (!week) return null;
    return together ? monthLine(week, this.unit()) : weekLine(week, this.unit());
  });
  protected readonly pace = computed(() => {
    const forecast = this.view().forecast;
    return forecast ? forecastLine(forecast) : null;
  });

  protected shape(stop: SeasonStop): string {
    return SHAPES[stop.state];
  }

  /** The line before a stop is moss up to the one being written. */
  protected reached(stop: SeasonStop, first: boolean): '' | null {
    return !first && stop.state !== 'ahead' ? '' : null;
  }

  protected openOutline(event: Event, id: string): void {
    event.preventDefault();
    void this.work.openBranch(id);
  }
}
