import { ChangeDetectionStrategy, Component, computed, input } from '@angular/core';
import { KiBadge } from '@kimen/angular';
import { es } from '../../copy/es';
import type { RootContext } from '../../engine/bindings';

/** The label of a root the team gets in every turn or never; the usual way shows nothing. */
@Component({
  selector: 'vv-root-context-chip',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiBadge],
  template: `@if (chip(); as text) { <ki-badge size="xs">{{ text }}</ki-badge> }`,
})
export class RootContextChip {
  readonly context = input.required<RootContext | undefined>();
  protected readonly chip = computed(() => {
    const context = this.context();
    return context === 'always' || context === 'never' ? es.rootContext.chip[context] : null;
  });
}
