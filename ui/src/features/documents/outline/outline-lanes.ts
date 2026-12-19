import { ChangeDetectionStrategy, Component, ViewEncapsulation, computed, inject, input } from '@angular/core';
import { KiIcon, KiTooltip } from '@kimen/angular';
import { es, fill } from '../../../copy/es';
import type { OutlineView } from '../../../engine/bindings';
import { lane, visibleLines } from '../../../rules/outline-views';
import { OutlineViewsStore } from '../../../state/outline-views.store';
import { gridColumns } from './outline-shared';

/**
 * The lines the author draws under the Recorrido's stations (DocEscaleta): one row per root, a mark where it appears (larger
 * where the outline's section names it), its run between two stations that both have one, and a key where the outline keeps
 * something about it for the end. The first line drawn is the centre, in moss.
 */
@Component({
  selector: 'vv-outline-lanes',
  changeDetection: ChangeDetectionStrategy.OnPush,
  encapsulation: ViewEncapsulation.None,
  imports: [KiIcon, KiTooltip],
  template: `
    @for (row of rows(); track row.root) {
      <div class="de-grid de-row de-line" [style.grid-template-columns]="columns()" [attr.data-line]="row.root">
        <div class="de-lbl"><b>{{ row.name }}</b>{{ row.kind }}</div>
        @for (cell of row.cells; track $index) {
          <div class="de-lane" [attr.data-c]="row.centre ? 'on' : 'off'" [attr.data-l]="cell.left ? 'on' : 'off'" [attr.data-r]="cell.right ? 'on' : 'off'">
            @if (cell.mark?.key; as key) {
              <ki-tooltip [label]="keyText(key)" placement="top"><span class="de-key" tabindex="0" [attr.aria-label]="keyLabel(key)"><ki-icon name="key-round" /></span></ki-tooltip>
            } @else if (cell.mark; as mark) {
              <span class="de-mk" [attr.data-v]="mark.strength"></span>
            }
          </div>
        }
      </div>
    }
  `,
})
export class OutlineLanes {
  readonly workId = input.required<string>();
  readonly outline = input.required<OutlineView>();
  private readonly copy = es.outlineViews;
  private readonly views = inject(OutlineViewsStore);
  protected readonly columns = computed(() => gridColumns(this.outline()));
  protected readonly rows = computed(() => {
    const outline = this.outline();
    return visibleLines(outline.lines, this.views.chosenLines(this.workId())).map((at, row) => {
      const line = outline.lines[at];
      return { root: line?.root ?? '', name: line?.name ?? '', kind: line?.kind ?? '', centre: row === 0, cells: lane(outline.stations, at) };
    });
  });

  protected keyText(text: string): string {
    return fill(this.copy.keyText, { label: this.outline().keptLabel, text });
  }

  protected keyLabel(text: string): string {
    return fill(this.copy.keyMoment, { text: this.keyText(text) });
  }
}
