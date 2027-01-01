import { ChangeDetectionStrategy, Component, ViewEncapsulation, computed, inject, input } from '@angular/core';
import { KiIcon } from '@kimen/angular';
import { es, fill } from '../../../copy/es';
import type { OutlineView } from '../../../engine/bindings';
import { markTip, markWord } from '../../../rules/documents/outline-edit';
import { lane, visibleLines } from '../../../rules/documents/outline-views';
import { Tip } from '../../../shared/tip';
import { OutlineViewsStore } from '../../../state/documents/outline-views.store';
import { gridColumns } from './outline-shared';

/**
 * The lines the author draws under the Recorrido's stations (DocEscaleta): one row per thread, a small point where it
 * shows, a large one where it weighs and a key at a key moment, its run between two stations that both have one. Pointing
 * at a mark says what happens there; pressing it opens the station. The first line drawn is the centre, in moss.
 */
@Component({
  selector: 'vv-outline-lanes',
  changeDetection: ChangeDetectionStrategy.OnPush,
  encapsulation: ViewEncapsulation.None,
  imports: [KiIcon, Tip],
  template: `
    @for (row of rows(); track row.root) {
      <div class="de-grid de-row de-line" [style.grid-template-columns]="columns()" [attr.data-line]="row.root">
        <div class="de-lbl"><b>{{ row.name }}</b>{{ row.kind }}</div>
        @for (cell of row.cells; track $index) {
          <div class="de-lane" [attr.data-c]="row.centre ? 'on' : 'off'" [attr.data-l]="cell.left ? 'on' : 'off'" [attr.data-r]="cell.right ? 'on' : 'off'">
            @if (cell.mark; as mark) {
              <button type="button" class="vv-plain de-at" [attr.aria-label]="mark.label" [vvTip]="mark.tip" (click)="open(mark.station)">
                @if (mark.key) {
                  <span class="de-key"><ki-icon name="key-round" /></span>
                } @else {
                  <span class="de-mk" [attr.data-v]="mark.strength"></span>
                }
              </button>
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
  private readonly views = inject(OutlineViewsStore);
  protected readonly columns = computed(() => gridColumns(this.outline()));
  protected readonly rows = computed(() => {
    const outline = this.outline();
    return visibleLines(outline.lines, this.views.chosenLines(this.workId())).flatMap((at, row) => {
      const line = outline.lines[at];
      if (!line) return [];
      const cells = lane(outline.stations, at).map((cell, place) => {
        const station = outline.stations[place];
        const mark = cell.mark;
        return {
          left: cell.left,
          right: cell.right,
          mark:
            mark && station
              ? {
                  station: station.id,
                  key: mark.key !== null,
                  strength: mark.strength,
                  tip: markTip(line, mark, station, outline),
                  label: fill(es.outlineViews.markLabel, { thread: line.name, station: station.name, word: markWord(mark, outline) }),
                }
              : null,
        };
      });
      return [{ root: line.root, name: line.name, kind: line.kind, centre: row === 0, cells }];
    });
  });

  protected open(station: string): void {
    this.views.openStation(this.workId(), station);
  }
}
