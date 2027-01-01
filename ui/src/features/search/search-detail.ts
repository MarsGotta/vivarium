import { ChangeDetectionStrategy, Component, computed, inject, input, output } from '@angular/core';
import { KiButton } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { SearchResult } from '../../engine/bindings';
import { piecesOf } from '../../rules/search/search';
import { type FaceWork, contextLine, headOf, saidAs, shortName } from '../../rules/search/search-faces';
import { Side } from '../../shared/side';
import type { Verdict } from '../../state/search/search.store';
import { OpenWorkStore } from '../../state/tree/open-work.store';

/** The chosen result at the right: its sentence between the one before and the one after, or what became of it (E91, E97). */
@Component({
  selector: 'vv-search-detail',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, Side],
  templateUrl: './search-detail.html',
  styleUrl: './search-detail.css',
})
export class SearchDetail {
  readonly result = input.required<SearchResult>();
  readonly words = input.required<string>();
  readonly work = input.required<FaceWork>();
  readonly verdict = input<Verdict | null>(null);
  /** The detail stands over the list, in a narrow window: it has its cross. */
  readonly over = input(false);
  readonly opened = output<SearchResult>();
  readonly closed = output<void>();
  readonly removed = output<void>();
  private readonly openWork = inject(OpenWorkStore);
  protected readonly copy = es.search;
  protected readonly head = computed(() => headOf(this.result(), this.work()));
  protected readonly pieces = computed(() => piecesOf(this.result().text, this.result().matches));
  /** What stands before the sentence itself: «Claude: », a field's label. */
  protected readonly lead = computed(() => {
    const { text, at } = this.result();
    return saidAs(text, at).slice(0, -text.length);
  });
  protected readonly before = computed(() => contextLine(this.result().before));
  protected readonly after = computed(() => contextLine(this.result().after));
  protected readonly name = computed(() => shortName(this.result().place, this.work()));
  protected readonly changedBody = computed(() => fill(this.copy.changedBody, { name: this.name(), words: this.words() }));
  protected readonly goneTitle = computed(() => fill(this.copy.gone, { name: this.name() }));
  protected readonly unreadBody = computed(() => fill(this.copy.unreadOne, { names: this.name() }));
  /** «Abrir la parte», in the words of the work's kit. */
  protected readonly openChanged = computed(() => {
    const place = this.result().place;
    const node = place.area === 'branches' ? this.openWork.work()?.nodes.find((one) => one.id === place.branchId) : undefined;
    if (!node) return this.copy.open;
    return fill(es.calendar.open, { the: es.calendar.the[node.level.gender], noun: node.level.noun });
  });

  /** ⌘↵: what «Abrir» does, when there is a way there. */
  protected go(): void {
    if (this.verdict() === null) this.opened.emit(this.result());
  }
}
