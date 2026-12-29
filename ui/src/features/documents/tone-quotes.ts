import { ChangeDetectionStrategy, Component, computed, input, signal } from '@angular/core';
import { KiButton } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { ToneView } from '../../engine/bindings';
import { InPlace } from './in-place';

/** How many of the sentences show before «Ver las N». */
const FIRST = 3;

/** «Así suena»: the author's own sentences that show how the work sounds, each with the text it comes from. */
@Component({
  selector: 'vv-tone-quotes',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, InPlace],
  template: `
    @if (tone().quotes.length) {
      <section class="dn-quotes" [attr.aria-label]="copy.title">
        <h2 class="vv-doc-h2">{{ copy.title }} <span class="vv-meta">{{ copy.hint }}</span>
          @if (tone().quotes.length > first) {
            <ki-button class="all" variant="quaternary" size="xs" (click)="all.set(!all())">{{ more() }}</ki-button>
          }
        </h2>
        <div class="dn-said">
          @for (quote of shown(); track quote.blockId) {
            <figure [vvInPlace]="quote.blockId">
              <blockquote>{{ quote.text }}</blockquote>
              @if (quote.from) { <figcaption class="vv-meta">{{ quote.from }}</figcaption> }
            </figure>
          }
        </div>
      </section>
    }
  `,
  styles: `
    :host { display: block; }
    .dn-quotes { margin-top: 24px; }
    h2 { display: flex; align-items: baseline; gap: 8px; }
    .all { margin-left: auto; }
    .dn-said { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 12px; }
    figure { margin: 0; padding: 14px 16px; border: 1px solid var(--vv-line); border-radius: 8px; }
    blockquote { margin: 0; font-family: var(--vv-font-prose); font-size: calc(16px * var(--vv-text-scale, 1)); line-height: 1.5; }
    figcaption { margin-top: 8px; }
  `,
})
export class ToneQuotes {
  readonly tone = input.required<ToneView>();
  protected readonly copy = es.toneQuotes;
  protected readonly first = FIRST;
  protected readonly all = signal(false);
  protected readonly shown = computed(() => (this.all() ? this.tone().quotes : this.tone().quotes.slice(0, FIRST)));
  protected readonly more = computed(() => (this.all() ? this.copy.fewer : fill(this.copy.all, { n: String(this.tone().quotes.length) })));
}
