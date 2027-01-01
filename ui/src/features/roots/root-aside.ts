import { ChangeDetectionStrategy, Component, computed, inject, input } from '@angular/core';
import { RootStore } from '../../state/roots/root.store';
import { RootKept } from './root-kept';

/**
 * The sections of the text that keep facts and are no field of the root («Citas guardadas»), on a page without the column of
 * connections (a relationship's), which otherwise says them itself.
 */
@Component({
  selector: 'vv-root-aside',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [RootKept],
  template: `
    @for (heading of sections(); track heading) {
      <section>
        <h2>{{ heading }}</h2>
        <vv-root-kept [field]="heading" plain />
      </section>
    }
  `,
  styles: `
    :host { display: contents; }
    section { display: flex; flex-direction: column; gap: 10px; }
    h2 { margin: 0; font-size: var(--vv-text-ui); font-weight: 600; }
  `,
})
export class RootAside {
  /** Whether the column of connections stands, which then says them. */
  readonly quiet = input(false);
  private readonly roots = inject(RootStore);
  protected readonly sections = computed(() => {
    if (this.quiet()) return [];
    const fields = new Set((this.roots.view()?.fields ?? []).map((row) => row.field.label));
    const kept = this.roots.kept.hasValue() ? this.roots.kept.value() : [];
    return [...new Set(kept.map((fact) => fact.heading).filter((heading) => heading && !fields.has(heading)))];
  });
}
