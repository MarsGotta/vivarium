import { ChangeDetectionStrategy, Component, input, output, signal } from '@angular/core';
import { KiIcon } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { RootGroup, RootSummary } from '../../engine/bindings';

@Component({
  selector: 'vv-root-folder',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiIcon],
  templateUrl: './root-folder.html',
  styleUrl: './root-folder.css',
  host: {
    role: 'group',
    '[attr.aria-label]': 'folder().name',
    '[class.vv-drop-target]': 'target()',
  },
})
export class RootFolder {
  readonly folder = input.required<RootGroup & { readonly roots: readonly RootSummary[] }>();
  readonly target = input(false);
  readonly add = output<void>();
  protected readonly expanded = signal(true);
  protected readonly empty = es.roots.dropRoots;

  protected toggle(): void {
    this.expanded.update((expanded) => !expanded);
  }

  protected addLabel(): string {
    return fill(es.roots.addToGroup, { group: this.folder().name });
  }
}
