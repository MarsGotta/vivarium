import { NgTemplateOutlet } from '@angular/common';
import { ChangeDetectionStrategy, Component, ElementRef, computed, inject, input, output } from '@angular/core';
import { KiButton, KiIcon } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { SearchArea, SearchGroup, SearchResult } from '../../engine/bindings';
import { type Piece, listKey, piecesOf } from '../../rules/search';
import { type Face, type FaceWork, areaName, faceOf } from '../../rules/search-faces';
import { SearchStore } from '../../state/search.store';
import { WorkStore } from '../../state/work.store';

interface Row {
  readonly result: SearchResult;
  readonly face: Face;
  readonly pieces: readonly Piece[];
}

interface Group {
  readonly group: SearchGroup;
  readonly key: string;
  readonly open: boolean;
  readonly rows: readonly Row[];
  readonly rest: number;
}

interface Section {
  readonly area: SearchArea;
  readonly name: string;
  readonly count: number;
  /** Its name and number over it; a filtered folded place says only how it is ordered. */
  readonly headed: boolean;
  readonly order: string | null;
  readonly groups: readonly Group[];
  readonly rows: readonly Row[];
  readonly rest: number;
}

/** A key pressed on a row, which the page reads as it reads the field's. */
export interface RowKey {
  readonly event: KeyboardEvent;
}

/** The results by place, in the order of the work; with hundreds, the branches and the roots folded by group (E89). */
@Component({
  selector: 'vv-search-results',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiIcon, NgTemplateOutlet],
  templateUrl: './search-results.html',
  styleUrl: './search-results.css',
})
export class SearchResults {
  readonly work = input.required<FaceWork>();
  readonly pressed = output<SearchResult>();
  readonly opened = output<SearchResult>();
  readonly keyed = output<KeyboardEvent>();
  protected readonly store = inject(SearchStore);
  private readonly open = inject(WorkStore);
  private readonly host = inject<ElementRef<HTMLElement>>(ElementRef);
  private readonly copy = es.search;

  protected readonly sections = computed<readonly Section[]>(() => {
    const [report, filter] = [this.store.answer()?.report, this.store.filter()];
    return (report?.areas ?? [])
      .filter((area) => filter === null || area.area === filter)
      .map((area) => {
        const groups = area.groups.map((group) => this.group(area.area, group));
        const key = listKey(area.area, null);
        return {
          area: area.area, name: areaName(area.area, this.work().materialName), count: area.count,
          headed: filter === null || groups.length === 0,
          order: groups.length && filter === 'branches' ? this.order() : null,
          groups, rows: groups.length ? [] : this.rows(key), rest: groups.length ? 0 : this.store.restOf(key, area.count),
        };
      });
  });

  /** The row of the result with that number, when it is on screen. */
  row(ordinal: number | null): HTMLElement | null {
    return this.host.nativeElement.querySelector<HTMLElement>(`[data-result="${ordinal}"]`);
  }

  private order(): string {
    return fill(this.copy.byTop, { plural: this.open.work()?.types[0]?.plural ?? '' });
  }

  private rows(key: string): readonly Row[] {
    const work = this.work();
    return this.store.resultsOf(key).map((result) => ({ result, face: faceOf(result, work), pieces: piecesOf(result.text, result.matches) }));
  }

  private group(area: SearchArea, group: SearchGroup): Group {
    const key = listKey(area, group.id);
    const open = this.store.open().has(key);
    return { group, key, open, rows: open ? this.rows(key) : [], rest: open ? this.store.restOf(key, group.count) : 0 };
  }

  protected press(result: SearchResult, event: Event): void {
    (event.currentTarget as HTMLElement).focus({ preventScroll: true });
    this.pressed.emit(result);
  }

  protected toggle(area: SearchArea, group: string): void {
    void this.store.toggle(area, group);
  }

  protected more(area: SearchArea, group: string | null): void {
    void this.store.more(area, group);
  }

  protected moreWords(rest: number): string {
    return fill(this.copy.more, { count: String(rest) });
  }
}
