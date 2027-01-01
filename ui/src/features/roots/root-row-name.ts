import { ChangeDetectionStrategy, Component, input } from '@angular/core';
import type { RootSummary } from '../../engine/bindings';
import { FitLabel } from '../../shared/fit-label';
import { RootContextChip } from './root-context-chip';

/** The words of a root's row: its name and, when the team gets it in every turn or never, the label that says so (EstadosContextoRaiz). */
@Component({
  selector: 'vv-root-row-name',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [FitLabel, RootContextChip],
  template: `
    @if (root().context === 'detected') {
      <vv-fit-label class="root-row-name" [class.obsolete]="root().deprecated" [text]="root().name" />
    } @else {
      <span class="root-row-name labelled" [class.obsolete]="root().deprecated" [title]="root().name">{{ root().name }}</span>
      <vv-root-context-chip [context]="root().context" />
    }
  `,
  styles: `
    :host { display: contents; }
    .root-row-name { flex: 1 1 auto; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
    /* The label stands right after the name, which therefore takes its own width and not the row's. */
    .labelled { flex: 0 1 auto; }
    .obsolete { text-decoration: line-through; color: var(--vv-ink-3); }
    vv-root-context-chip { flex: none; }
  `,
})
export class RootRowName {
  readonly root = input.required<RootSummary>();
}
