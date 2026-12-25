import { ChangeDetectionStrategy, Component, input, output } from '@angular/core';
import { KiButton, KiIcon } from '@kimen/angular';
import { es } from '../../copy/es';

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
        <button type="button" class="vv-chip on" data-view="map" aria-pressed="true" [title]="map" (click)="chosen.emit('map')"><ki-icon name="waypoints" /><span class="word">{{ map }}</span></button>
      } @else {
        <ki-button variant="quaternary" size="sm" data-view="map" [title]="map" (click)="chosen.emit('map')"><ki-icon slot="start" name="waypoints" /><span class="word">{{ map }}</span></ki-button>
      }
      @if (open() === 'metrics') {
        <button type="button" class="vv-chip on" data-view="metrics" aria-pressed="true" [title]="metrics" (click)="chosen.emit('metrics')"><ki-icon name="chart-column" /><span class="word">{{ metrics }}</span></button>
      } @else {
        <ki-button variant="quaternary" size="sm" data-view="metrics" [title]="metrics" (click)="chosen.emit('metrics')"><ki-icon slot="start" name="chart-column" /><span class="word">{{ metrics }}</span></ki-button>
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
  /** Which of the two stands in the centre, if either does. */
  readonly open = input<'map' | 'metrics' | null>(null);
  readonly chosen = output<'map' | 'metrics'>();
  protected readonly copy = es.titleBar;
  protected readonly map = es.maps.title;
  protected readonly metrics = es.metrics.title;
}
