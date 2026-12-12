import { ChangeDetectionStrategy, Component, input, output } from '@angular/core';
import { KiBadge } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { RetiredPlace } from '../../engine/bindings';

/** The places of the work that still tell what a decision replaced: where, the sentence and its paragraph. */
@Component({
  selector: 'vv-decision-places',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiBadge],
  template: `
    <ul class="places" [attr.aria-label]="copy.listLabel">
      @for (place of places(); track place.id) {
        <li class="place">
          <div class="place-head">
            <button type="button" class="place-name" (click)="opened.emit(place)">{{ label(place) }}</button>
            @if (place.published) {
              <ki-badge size="xs" tone="neutral">{{ copy.published }}</ki-badge>
            }
          </div>
          @for (hit of place.hits; track hit.block + hit.quote) {
            <p class="quote">«{{ hit.quote }}»<span class="vv-meta"> · {{ paragraph(hit.block) }}</span></p>
          }
        </li>
      }
    </ul>
  `,
  styleUrl: './decision-places.css',
})
export class DecisionPlaces {
  readonly places = input.required<readonly RetiredPlace[]>();
  readonly opened = output<RetiredPlace>();
  protected readonly copy = es.decisions.view;

  protected label(place: RetiredPlace): string {
    return place.kind === 'document' ? (this.copy.document as Record<string, string>)[place.id] ?? place.name : place.name;
  }

  protected paragraph(block: number): string {
    return fill(this.copy.paragraph, { n: String(block + 1) });
  }
}
