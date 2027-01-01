import { ChangeDetectionStrategy, Component, input, output } from '@angular/core';
import { KiButton, KiIcon, KiIconButton, KiTooltip } from '@kimen/angular';
import { es } from '../../../copy/es';
import type { RootDecision, RootIdeaCard, RootType, Zeed, ZeedField } from '../../../engine/bindings';

@Component({
  selector: 'aside[vv-tree-seed]',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiIcon, KiIconButton, KiTooltip],
  host: { '[attr.aria-label]': 'copy.side' },
  templateUrl: './tree-seed.html',
  styleUrl: './tree-seed.css',
})
export class TreeSeed {
  readonly zeed = input.required<Zeed>();
  readonly roots = input.required<RootIdeaCard[]>();
  readonly types = input.required<RootType[]>();
  /** What the species calls the three fields; none keeps the usual names. */
  readonly names = input<readonly string[]>([]);
  /** The fields the last reply changed: drawn in moss on a tint, as the drawing marks what is new. */
  readonly changed = input<readonly ZeedField[]>([]);
  readonly edited = output<{ key: keyof Zeed; value: string }>();
  readonly decided = output<{ index: number; decision: RootDecision }>();
  protected readonly copy = es.newTree;
  protected readonly help = es.treeHelp;
  protected readonly fields = ['premise', 'centralProblem', 'intention'] as const;

  protected rootType(id: string): RootType | undefined {
    return this.types().find((type) => type.id === id);
  }
}
