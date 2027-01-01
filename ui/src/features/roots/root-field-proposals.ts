import { ChangeDetectionStrategy, Component, inject } from '@angular/core';
import { RootStore } from '../../state/roots/root.store';
import { RootProposals } from './root-proposals';

/** A page that draws no card (a relationship's, Relacion) still shows what the AI proposes for each of its fields. */
@Component({
  selector: 'vv-root-field-proposals',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [RootProposals],
  template: `
    @for (field of roots.type()?.fields ?? []; track field.key) {
      <vv-root-proposals [rootId]="roots.view()?.summary?.id ?? ''" [field]="field.key" />
    }
  `,
  styles: `:host { display: contents; }`,
})
export class RootFieldProposals {
  protected readonly roots = inject(RootStore);
}
