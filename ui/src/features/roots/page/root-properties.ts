import { ChangeDetectionStrategy, Component, computed, inject, input } from '@angular/core';
import { es } from '../../../copy/es';
import { RootPageStore } from '../../../state/root-page.store';
import { RootStore } from '../../../state/root.store';
import { RootFieldProposals } from '../root-field-proposals';
import { DraftRows } from './draft-rows';
import { PropertyList } from './property-list';
import { RelationGrid } from './relation-grid';

/** What the root holds as properties: how each of two lives a relationship, the names it had, and its rows. */
@Component({
  selector: 'vv-root-properties',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [DraftRows, PropertyList, RelationGrid, RootFieldProposals],
  template: `
    @if (relation()) {
      <vv-root-field-proposals />
      <vv-relation-grid />
    }
    @if (formerNames().length) {
      <div class="former">
        <span class="label">{{ formerCopy }}</span>
        @for (name of formerNames(); track name) {
          <span class="vv-add">{{ name }}</span>
        }
      </div>
    }
    @if (draft()) {
      <vv-draft-rows />
    } @else {
      <vv-property-list [relation]="relation()" />
    }
  `,
  styles: `
    :host { display: contents; }
    .former { display: flex; gap: 8px; align-items: baseline; }
    .label { font-size: var(--vv-text-ui); color: var(--vv-ink-3); }
  `,
})
export class RootProperties {
  readonly relation = input(false);
  private readonly roots = inject(RootStore);
  protected readonly page = inject(RootPageStore);
  protected readonly formerCopy = es.roots.formerNames;
  protected readonly draft = computed(() => this.roots.draft() !== null);
  protected readonly formerNames = computed(() => this.roots.view()?.summary?.formerNames ?? []);
}
