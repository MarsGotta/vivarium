import { ChangeDetectionStrategy, Component, inject, input, output } from '@angular/core';
import { KiBadge } from '@kimen/angular';
import { agree, es, fill } from '../../copy/es';
import type { RetiredPlace } from '../../engine/bindings';
import { markdownLine } from '../../rules/markdown';
import { approvedWord } from '../../rules/phrases';
import { OpenWorkStore } from '../../state/tree/open-work.store';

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
            <button type="button" class="place-name" (click)="opened.emit({ place, block: null })">{{ label(place) }}</button>
            @if (place.published) {
              <ki-badge size="xs" tone="neutral">{{ word(place) }}</ki-badge>
            }
          </div>
          @for (hit of place.hits; track hit.block + hit.quote) {
            <p class="quote"><button type="button" class="quote-link" (click)="opened.emit({ place, block: hit.block })">«{{ words(hit.quote) }}»</button><span class="vv-meta"> · {{ paragraph(hit.block) }} · </span><button type="button" class="quote-link go" (click)="opened.emit({ place, block: hit.block })">{{ copy.goTo }}</button></p>
          }
        </li>
      }
    </ul>
  `,
  styleUrl: './decision-places.css',
})
export class DecisionPlaces {
  readonly places = input.required<readonly RetiredPlace[]>();
  /** How the page that shows the list names a place, when it has a better name than the engine's. */
  readonly named = input<((place: RetiredPlace) => string) | null>(null);
  /** A place to open, and the paragraph to go to in it when a sentence was chosen (the first hit otherwise). */
  readonly opened = output<{ place: RetiredPlace; block: number | null }>();
  protected readonly copy = es.decisions.view;

  private readonly openWork = inject(OpenWorkStore);

  protected word(place: RetiredPlace): string {
    const node = this.openWork.work()?.nodes.find((one) => one.id === place.id);
    return approvedWord(node) ?? agree(es.badge.published, node?.level.gender ?? 'masculine');
  }

  protected label(place: RetiredPlace): string {
    const own = this.named()?.(place);
    const name = own || (place.kind === 'document' ? (this.copy.document as Record<string, string>)[place.id] ?? place.name : place.name);
    // The title of a card begins with a capital («Las notas de Tercera Marea (6)»); in a sentence the same name stays as it is.
    return name.charAt(0).toLocaleUpperCase('es') + name.slice(1);
  }

  /** A sentence as plain words: no blockquote marker, emphasis or link target, as the file wrote it. */
  protected words(quote: string): string {
    // A sentence is cut where it ends, even inside a link's address: what is left of a link keeps its words only.
    return markdownLine(quote.replace(/\[([^\]]*)\](?:\([^)]*\)?)?/g, '$1'));
  }

  protected paragraph(block: number): string {
    return fill(this.copy.paragraph, { n: String(block + 1) });
  }
}
