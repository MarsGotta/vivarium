import { ChangeDetectionStrategy, Component, computed, inject } from '@angular/core';
import { es } from '../../../copy/es';
import { joinedBy, kindOf, latest, resolvePath, words } from '../../../rules/roots/properties';
import { RootPageStore, type RootRow } from '../../../state/roots/root-page.store';

/**
 * A relationship (Relacion): «Cómo la vive cada una», its texts per root in one column for each
 * of the two it joins.
 */
@Component({
  selector: 'vv-relation-grid',
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: `
    @if (rows().length && pair().length) {
      <h2>{{ copy.heading }}</h2>
      <div class="grid" [style.--columns]="pair().length">
        <div class="head"></div>
        @for (one of pair(); track one.of) {<div class="head">{{ one.name }}</div>}
        @for (row of rows(); track row.property.name) {
          <button type="button" class="vv-plain name" (click)="page.select(row.property.name)">{{ row.property.name }}</button>
          @for (one of pair(); track one.of) {
            <div [attr.data-row]="row.property.name">{{ said(row, one.of) }}@if (!said(row, one.of)) {<span class="hint">{{ row.template?.help }}</span>}</div>
          }
        }
      </div>
    }
  `,
  host: { '(click)': 'clicked($event)' },
  styles: `
    :host { display: block; }
    h2 { margin: 0 0 10px; font-size: var(--vv-text-ui); font-weight: 600; }
    .grid { display: grid; grid-template-columns: minmax(0, min(calc(150px * var(--vv-text-scale, 1)), 30%)) repeat(var(--columns), minmax(0, 1fr)); font-size: var(--vv-text-ui); line-height: 20px; }
    .grid { border: 1px solid var(--vv-line); border-radius: 12px; overflow: hidden; background: var(--vv-raised); }
    .grid > * { padding: 10px 14px; border-top: 1px solid var(--vv-line); overflow-wrap: anywhere; white-space: pre-wrap; }
    .grid > .head { font-weight: 600; border-top: 0; background: var(--vv-panel); }
    .name { text-align: left; color: var(--vv-ink-3); }
    .hint { color: var(--vv-ink-3); }
  `,
})
export class RelationGrid {
  protected readonly page = inject(RootPageStore);
  protected readonly copy = es.rootPage.twoWays;
  protected readonly rows = computed(() => this.page.rows().filter((row) => kindOf(row.property.holds) === 'text-per-root'));
  /** The two it joins: those a property of its holds, or else those its texts speak of. */
  protected readonly pair = computed(() => {
    const joined = joinedBy(this.page.data()?.properties ?? [])?.values[0]?.words ?? [];
    const spoken = this.rows().flatMap((row) => row.property.values.map((value) => value.of ?? ''));
    return [...new Set(joined.length ? joined : spoken)].filter((of) => of !== '').map((of) => ({ of, name: this.nameOf(of) }));
  });
  protected clicked(event: Event): void {
    const name = (event.target as HTMLElement).closest('[data-row]')?.getAttribute('data-row');
    if (name) this.page.select(name);
  }

  private nameOf(of: string): string {
    const id = resolvePath(this.page.rootId(), of);
    return this.page.catalogue().find((root) => root.id === id)?.name ?? of;
  }

  protected said(row: RootRow, of: string): string {
    const found = latest(this.page.rootId(), row.property, this.page.nodes()).find((one) => one.now.value.of === of);
    return found ? words(found.now.value) : '';
  }
}
