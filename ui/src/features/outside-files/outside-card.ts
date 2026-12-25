import { ChangeDetectionStrategy, Component, computed, inject, output } from '@angular/core';
import { KiButton, KiIcon, KiIconButton } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import { LISTED, type OutsideRow, lineWords, listedRows, manyWords, oneWords } from '../../rules/outside-files';
import { OutsideStore } from '../../state/outside.store';
import { WorkStore } from '../../state/work.store';
import { OutsideActions } from './outside-actions';
import { OutsidePassages } from './outside-passages';
import { OutsideRows } from './outside-rows';

/** The notice of what other programs changed (CambiosFuera): a card at the foot of the centre, and the line it leaves when it is closed. */
@Component({
  selector: 'vv-outside-card',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiIcon, KiIconButton, OutsideActions, OutsidePassages, OutsideRows],
  templateUrl: './outside-card.html',
  styleUrl: './outside-card.css',
})
export class OutsideCard {
  readonly openText = output<OutsideRow>();
  readonly openList = output();
  protected readonly outside = inject(OutsideStore);
  private readonly work = inject(WorkStore);
  protected readonly copy = es.outsideFiles;
  /** The only file that changed, whose name goes in the title; a new one keeps its line, where it can be opened. */
  protected readonly one = computed(() => {
    const [only, ...others] = this.outside.rows();
    return only && others.length === 0 && only.change !== 'new' ? only : null;
  });
  private readonly marked = computed(() => this.one()?.change === 'changed' && this.work.markedPart() === this.one()?.id && !this.work.roots.active());
  protected readonly words = computed(() => {
    const told = this.outside.told();
    const rows = this.outside.rows();
    const [first] = rows;
    if (!told || !first) return null;
    return rows.length === 1 ? oneWords(first, told, this.outside.now(), this.marked()) : manyWords(rows, told, this.outside.now());
  });
  protected readonly listed = computed(() => (this.one() ? [] : listedRows(this.outside.rows())));
  protected readonly few = computed(() => this.outside.rows().length <= LISTED);
  protected readonly line = computed(() => lineWords(this.outside.rows().length));
  protected readonly seeAll = computed(() => fill(this.copy.seeAll, { count: String(this.outside.rows().length) }));
  /** What a card of one file offers under its title: nothing for the open part, whose new words are marked, nor for another file name. */
  protected readonly acts = computed(() => {
    const one = this.one();
    return one && !this.marked() && one.change !== 'renamed' ? one : null;
  });
  protected readonly passages = computed(() => {
    const open = this.outside.detail();
    return open && open.id === this.one()?.id ? open.passages : null;
  });
}
