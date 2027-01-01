import { ChangeDetectionStrategy, Component, input } from '@angular/core';
import { KiMarkdown } from '@kimen/angular';
import { es } from '../../../copy/es';

/** What to practise, under the rows of the card, as the practice guide words it. */
@Component({
  selector: 'vv-prepare-practice',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiMarkdown],
  template: `
    @if (line(); as said) {
      <section class="practice-section">
        <h2 class="cast-title">{{ copy.practice }}</h2>
        <ki-markdown class="practice" [srcText]="now() ?? said" [streaming]="false" />
      </section>
    }
  `,
  styleUrl: './prepare-panel.css',
  host: { style: 'display: contents' },
})
export class PreparePractice {
  readonly line = input('');
  readonly now = input<string | null>(null);
  protected readonly copy = es.prepare;
}
