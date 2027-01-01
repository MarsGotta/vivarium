import { ChangeDetectionStrategy, Component, computed, inject, input } from '@angular/core';
import { es } from '../../../copy/es';
import { RootStore } from '../../../state/roots/root.store';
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
    <!-- One block, so that no room of the page stands between the former names and the list. -->
    <div>
      @if (formerNames().length) {
        <div class="former">
          <span class="label">{{ formerCopy }}</span>
          <span class="names">
            @for (name of formerNames(); track name) {
              <span class="vv-add">{{ name }}</span>
            }
          </span>
        </div>
      }
      @if (draft()) {
        <vv-draft-rows />
      } @else {
        <vv-property-list [relation]="relation()" />
      }
    </div>
  `,
  styles: `
    :host { display: contents; }
    /* One more row of the list under it, with its two columns and its line (RaizRenombrar). */
    .former { display: grid; grid-template-columns: minmax(0, min(calc(150px * var(--vv-text-scale, 1)), 40%)) minmax(0, 1fr); gap: 0 12px; }
    .former { padding: 9px 0; border-top: 1px solid var(--vv-line); font-size: var(--vv-text-ui); line-height: 20px; }
    .label { color: var(--vv-ink-3); }
    .names { display: flex; flex-wrap: wrap; gap: 8px; }
    .vv-add { padding: 0 4px; }
  `,
})
export class RootProperties {
  readonly relation = input(false);
  private readonly roots = inject(RootStore);
  protected readonly formerCopy = es.roots.formerNames;
  protected readonly draft = computed(() => this.roots.draft() !== null);
  protected readonly formerNames = computed(() => this.roots.view()?.summary?.formerNames ?? []);
}
