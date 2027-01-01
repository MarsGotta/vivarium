import { ChangeDetectionStrategy, Component, computed, inject } from '@angular/core';
import { KiButton, KiIcon } from '@kimen/angular';
import { es } from '../../copy/es';
import { RootStore } from '../../state/roots/root.store';
import { AuthorPages } from '../../state/shell/author-pages';
import { CentreStore } from '../../state/shell/centre.store';
import { MetricsStore } from '../../state/story/metrics.store';

/**
 * «Mapa» and «Métricas», always in the bar of a work (PropBarra): the open one stands pressed, and pressing it again goes
 * back to what was under it. In a bar too short for their words each keeps its icon, with its name in a tooltip.
 */
@Component({
  selector: 'vv-title-views',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiIcon],
  template: `
    <nav class="views" [attr.aria-label]="copy.views">
      @if (open() === 'map') {
        <button type="button" class="vv-chip on" data-view="map" aria-pressed="true" [title]="map" (click)="choose('map')"><ki-icon name="waypoints" /><span class="word">{{ map }}</span></button>
      } @else {
        <ki-button variant="quaternary" size="sm" data-view="map" [title]="map" (click)="choose('map')"><ki-icon slot="start" name="waypoints" /><span class="word">{{ map }}</span></ki-button>
      }
      @if (open() === 'metrics') {
        <button type="button" class="vv-chip on" data-view="metrics" aria-pressed="true" [title]="metrics" (click)="choose('metrics')"><ki-icon name="chart-column" /><span class="word">{{ metrics }}</span></button>
      } @else {
        <ki-button variant="quaternary" size="sm" data-view="metrics" [title]="metrics" (click)="choose('metrics')"><ki-icon slot="start" name="chart-column" /><span class="word">{{ metrics }}</span></ki-button>
      }
    </nav>
  `,
  styles: `
    :host { display: contents; }
    .views { flex: none; display: flex; align-items: center; gap: 2px; white-space: nowrap; }
    .on { min-height: 28px; padding: 0 10px; border-radius: 6px; cursor: pointer; }
    .on:focus-visible { outline: 2px solid var(--vv-moss); outline-offset: 2px; }
    /* The bar of a part holds the most: below this width its actions keep their words and these two leave theirs. */
    @container bar (max-width: 1120px) {
      .word { position: absolute; width: 1px; height: 1px; overflow: hidden; clip-path: inset(50%); }
    }
  `,
})
export class TitleViews {
  private readonly centre = inject(CentreStore);
  private readonly metricsViews = inject(MetricsStore);
  private readonly roots = inject(RootStore);
  private readonly pages = inject(AuthorPages);
  /** Which of the two stands in the centre, if either does. */
  protected readonly open = computed(() => {
    if (this.centre.view() === 'map') return 'map';
    return this.metricsViews.view() ? 'metrics' : null;
  });
  protected readonly copy = es.titleBar;
  protected readonly map = es.maps.title;
  protected readonly metrics = es.metrics.title;

  /** Each opens over the place, the map around the root that is open, and goes back when it is pressed again. */
  protected choose(view: 'map' | 'metrics'): void {
    if (view === 'metrics') {
      void this.centre.toggle('metrics-roots');
      return;
    }
    const root = this.rootOpen();
    if (root) void this.centre.goTo({ kind: 'view', view: 'map', root });
    else void this.centre.toggle('map');
  }

  /** The root whose page is in the centre, if one is. */
  private rootOpen(): string | null {
    const covered = this.pages.open() || this.centre.covered();
    return covered || this.roots.draft() ? null : this.roots.view()?.summary.id ?? null;
  }
}
