import { ChangeDetectionStrategy, Component, effect, inject, untracked } from '@angular/core';
import { NormStore } from '../../../state/language/norm.store';
import { UnknownNamesStore } from '../../../state/review/unknown-names.store';
import { UnknownNameCardView } from './unknown-name-card';

/** The cards of the names the check found: one each, none when there is nothing to say. */
@Component({
  selector: 'vv-unknown-name-cards',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [UnknownNameCardView],
  template: `
    @for (card of names.cards(); track card.word) {
      <vv-unknown-name-card [card]="card" />
    }
  `,
  styles: ':host { display: contents; }',
})
export class UnknownNameCards {
  protected readonly names = inject(UnknownNamesStore);
  private readonly norm = inject(NormStore);

  constructor() {
    // Every new check of the part reads its names again.
    effect(() => {
      const craft = this.norm.craft();
      untracked(() => (craft ? void this.names.load() : this.names.clear()));
    });
  }
}
