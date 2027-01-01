import { ChangeDetectionStrategy, Component, computed, inject, input, output } from '@angular/core';
import { KiButton, KiIcon } from '@kimen/angular';
import { type OutsideRow, oneWords, rowButton, stateWord } from '../../rules/writing/outside-files';
import { OutsideStore } from '../../state/writing/outside.store';
import { OutsideActions } from './outside-actions';
import { OutsidePassages } from './outside-passages';

/** A line for each file that changed outside: what it is, what became of it and, one at a time, what changed in it. */
@Component({
  selector: 'vv-outside-rows',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiIcon, OutsideActions, OutsidePassages],
  templateUrl: './outside-rows.html',
  styles: `:host { display: contents; }`,
})
export class OutsideRows {
  readonly rows = input.required<readonly OutsideRow[]>();
  /** They are few: the button of each says what it shows. */
  readonly few = input(false);
  readonly openText = output<OutsideRow>();
  protected readonly outside = inject(OutsideStore);
  protected readonly lines = computed(() => {
    const open = this.outside.detail();
    const told = this.outside.told();
    return this.rows().map((row) => {
      const shown = open?.id === row.id;
      return {
        row,
        shown,
        state: stateWord(row),
        button: rowButton(row, shown, this.few()),
        why: row.change === 'changed' || !told ? null : oneWords(row, told, this.outside.now(), false).body,
        passages: shown ? open.passages : null,
      };
    });
  });

  protected press(row: OutsideRow): void {
    if (row.change === 'new') this.openText.emit(row);
    else void this.outside.toggle(row);
  }
}
