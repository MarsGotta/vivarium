import { ChangeDetectionStrategy, Component, computed, inject } from '@angular/core';
import { KiBadge } from '@kimen/angular';
import { es } from '../../copy/es';
import { RootStore } from '../../state/root.store';

/** The label of a root the team gets in every turn or never; the usual way shows nothing. */
@Component({
  selector: 'vv-root-context-chip',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiBadge],
  template: `@if (chip(); as text) { <ki-badge size="xs">{{ text }}</ki-badge> }`,
})
export class RootContextChip {
  private readonly roots = inject(RootStore);
  protected readonly chip = computed(() => {
    const context = this.roots.view()?.context;
    return context === 'always' || context === 'never' ? es.rootContext.chip[context] : null;
  });
}
