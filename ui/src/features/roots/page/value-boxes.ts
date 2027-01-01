import { ChangeDetectionStrategy, Component, computed, inject, input } from '@angular/core';
import { latest, resolvePath, words } from '../../../rules/roots/properties';
import { RootPageStore, type RootRow } from '../../../state/roots/root-page.store';

/** A text for each of several roots, side by side. */
@Component({
  selector: 'vv-value-boxes',
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: `
    @for (box of boxes(); track box.of) {
      <div><small class="vv-meta">{{ box.name }}</small><div>{{ box.words }}</div></div>
    }
  `,
  styles: `:host { display: grid; grid-template-columns: 1fr 1fr; gap: 8px 12px; }`,
})
export class ValueBoxes {
  readonly row = input.required<RootRow>();
  private readonly page = inject(RootPageStore);
  protected readonly boxes = computed(() => latest(this.page.rootId(), this.row().property, this.page.nodes()).map((one) => {
    const of = one.now.value.of ?? '';
    const id = resolvePath(this.page.rootId(), of);
    return { of, name: this.page.catalogue().find((root) => root.id === id)?.name ?? of, words: words(one.now.value) };
  }));
}
