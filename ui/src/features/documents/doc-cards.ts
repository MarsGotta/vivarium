import { ChangeDetectionStrategy, Component, computed, input } from '@angular/core';
import { KiIcon } from '@kimen/angular';
import { es } from '../../copy/es';
import type { ViewCard } from '../../engine/bindings';
import { viewDay } from '../../rules/documents/document-views';
import { DaysPipe, DocRuns } from './doc-prose';
import { InPlace } from './in-place';

/**
 * The recognised paragraphs of a document drawn the generic way, while its own view is still to come: the bold lead as the
 * card's name, the rest of the paragraph under it, and its marker, the days and the parts it names in the foot. A press
 * writes in the paragraph where it is.
 */
@Component({
  selector: 'vv-doc-cards',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiIcon, DaysPipe, DocRuns, InPlace],
  template: `
    @if (cards().length) {
      <div class="cards">
        @for (card of cards(); track card.blockId) {
          <article class="card" [vvInPlace]="card.blockId">
            @if (card.title) {
              <h3>{{ card.title | vvDays }}</h3>
            }
            @if (card.body.length) {
              <p [vvRuns]="card.body"></p>
            }
            @if (foot(card); as line) {
              <footer>
                @if (card.mark?.kind === 'decided') {
                  <span class="ok"><ki-icon name="check" aria-hidden="true" />{{ copy.decided }}</span>
                } @else if (card.mark?.kind === 'proposed') {
                  <span>{{ copy.proposed }}</span>
                }
                {{ line }}
              </footer>
            }
          </article>
        }
      </div>
    } @else if (empty()) {
      <p class="vv-meta">{{ copy.empty }}</p>
    }
  `,
  styles: `
    :host { display: block; }
    .cards { display: grid; grid-template-columns: repeat(auto-fill, minmax(260px, 1fr)); gap: 10px; }
    .card { display: flex; flex-direction: column; gap: 6px; padding: 14px 16px; background: var(--vv-raised); border: 1px solid var(--vv-line); border-radius: 12px; }
    .card h3 { margin: 0; font-size: calc(14px * var(--vv-text-scale, 1)); line-height: calc(19px * var(--vv-text-scale, 1)); font-weight: 600; }
    .card p { margin: 0; font-family: var(--vv-font-prose); font-size: calc(14px * var(--vv-text-scale, 1)); line-height: calc(21px * var(--vv-text-scale, 1)); color: var(--vv-ink-2); }
    .card footer { margin-top: auto; display: flex; align-items: center; gap: 6px; padding-top: 6px; font-size: calc(11px * var(--vv-text-scale, 1)); color: var(--vv-ink-3); }
    .ok { display: inline-flex; align-items: center; gap: 4px; color: var(--vv-moss); font-weight: 500; }
    .ok ki-icon { width: 12px; height: 12px; }
  `,
})
export class DocCards {
  readonly cards = input.required<readonly ViewCard[]>();
  /** Whether the view has nothing else to show: it then says that nothing is recognised yet. */
  readonly empty = input(false);
  protected readonly copy = es.docViews;
  private readonly year = computed(() => new Date().getFullYear());

  /** What the foot says after the marker: the days and the parts the paragraph names. */
  protected foot(card: ViewCard): string | null {
    const named = [...card.dates.map((day) => viewDay(day, this.year())), ...card.parts];
    if (!card.mark && named.length === 0) return null;
    return named.length ? `· ${named.join(' · ')}` : '';
  }
}
