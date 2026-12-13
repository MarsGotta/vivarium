import { ChangeDetectionStrategy, Component, input } from '@angular/core';
import { es } from '../../copy/es';

/** What each kind of line on the map looks like (Mapa general draws it at the bottom left). */
@Component({
  selector: 'vv-map-legend',
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: `
    <div class="legend">
      <span><i class="relationship" aria-hidden="true"></i>{{ copy.relationship }}</span>
      <span><i class="link" aria-hidden="true"></i>{{ copy.link }}</span>
      <span><i class="draft" aria-hidden="true"></i>{{ copy.draftFact }}</span>
      <span><i class="labelled" aria-hidden="true"></i>{{ copy.labelled }}</span>
      @if (suggestions()) { <span><i class="suggested" aria-hidden="true"></i>{{ copy.suggestedHelp }}</span> }
      <span class="vv-meta">{{ copy.automatic }}</span>
    </div>
  `,
  styles: `
    .legend {
      position: absolute;
      left: var(--vv-s5);
      bottom: var(--vv-s5);
      display: flex;
      flex-wrap: wrap;
      gap: var(--vv-s4);
      color: var(--vv-ink-2);
      font-size: var(--vv-text-sm);
      pointer-events: none;
    }

    .legend span {
      display: inline-flex;
      align-items: center;
      gap: var(--vv-r-sm);
    }

    .legend i { width: var(--vv-s5); height: 0; }
    .legend .relationship { border-top: 1.5px solid var(--vv-ink-2); }
    .legend .link { border-top: 1px dashed var(--vv-ink-4); }
    .legend .draft { border-top: 1.5px dotted var(--vv-moss); }
    .legend .labelled { border-top: 1px solid var(--vv-moss); }
    .legend .suggested { border-top: 1px dashed var(--vv-moss-line); }

    @media (max-width: 740px) {
      .legend { right: 142px; }
    }
  `,
})
export class MapLegend {
  readonly suggestions = input.required<boolean>();
  protected readonly copy = es.maps;
}
