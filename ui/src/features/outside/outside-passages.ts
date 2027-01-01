import { ChangeDetectionStrategy, Component, computed, input } from '@angular/core';
import { es, fill } from '../../copy/es';
import { fieldLabel } from '../../rules/writing/outside-files';
import type { OutsideDetail } from '../../state/writing/outside.store';

/** What another program changed in a text, word by word: its fields in the interface's letter and its paragraphs in the prose's. */
@Component({
  selector: 'vv-outside-passages',
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: `
    @for (passage of read(); track $index) {
      <p class="vv-cf-d" [class.field]="passage.label !== null">@if (passage.label) {{{ passage.label }}}@for (piece of passage.pieces; track $index) {<span [class.vv-del]="piece.kind === 'removed'" [class.vv-add]="piece.kind === 'added'">{{ piece.text }}</span>}</p>
    }
    @if (issue(); as why) { <p class="vv-meta vv-cf-d field">{{ why }}</p> }
  `,
  styles: `:host { display: block; max-height: 264px; overflow: auto; }`,
})
export class OutsidePassages {
  readonly passages = input.required<OutsideDetail['passages']>();
  protected readonly read = computed(() => {
    const passages = this.passages();
    if (typeof passages === 'string') return [];
    return passages.map((passage) => {
      const label = fieldLabel(passage);
      return { pieces: passage.pieces, label: label === null ? null : fill(es.outsideFiles.field, { label }) };
    });
  });
  protected readonly issue = computed(() => {
    const passages = this.passages();
    if (passages === 'unread') return es.outsideFiles.unread;
    return passages !== 'reading' && passages.length === 0 ? es.outsideFiles.noPassages : null;
  });
}
