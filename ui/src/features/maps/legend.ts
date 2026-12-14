import { ChangeDetectionStrategy, Component, input } from '@angular/core';
import { es } from '../../copy/es';

/** The kinds of line the map draws, in one row in the band under it (PropMapa): only those the drawing holds. */
@Component({
  selector: 'vv-map-legend',
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: `
    <div class="legend">
      @if (hint()) { <p class="vv-meta hint">{{ hint() }}</p> }
      <p class="vv-meta kinds">
        @if (looks().relation) { <span><i class="relation" aria-hidden="true"></i>{{ copy.relationship }}</span> }
        @if (looks().suggested) { <span><i class="suggested" aria-hidden="true"></i>{{ copy.suggestedHelp }}</span> }
        @if (looks().link) { <span><i class="link" aria-hidden="true"></i>{{ copy.linkHelp }}</span> }
      </p>
    </div>
  `,
  styles: `
    :host {
      display: block;
      flex: 1 1 auto;
      min-width: 0;
    }

    .legend {
      display: flex;
      flex-direction: column;
      gap: 2px;
    }

    p { margin: 0; }

    .kinds {
      display: flex;
      flex-wrap: wrap;
      gap: 14px;
    }

    .kinds span {
      display: inline-flex;
      align-items: center;
      gap: 6px;
    }

    .kinds i { width: var(--vv-s4); height: 0; }
    .kinds .relation { border-top: 1.5px solid var(--vv-ink-4); }
    .kinds .suggested { border-top: 1px dashed var(--vv-ink-4); }
    .kinds .link { border-top: 1.5px dotted var(--vv-ink-4); }
  `,
})
export class MapLegend {
  /** What «Un capítulo» draws, said over the legend; nothing in the other views. */
  readonly hint = input('');
  /** Which kinds of line the drawing holds. */
  readonly looks = input<{ readonly relation: boolean; readonly suggested: boolean; readonly link: boolean }>({ relation: true, suggested: false, link: false });
  protected readonly copy = es.maps;
}
