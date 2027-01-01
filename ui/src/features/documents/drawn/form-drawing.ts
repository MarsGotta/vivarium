import { ChangeDetectionStrategy, Component, computed } from '@angular/core';
import { KiForm, KiInput } from '@kimen/angular';
import { type Row, formOf, withFormRow, withoutLine } from '../../../rules/documents/fence';
import { Fenced } from './fenced';

/** A `ficha` fence: one field for each `campo: valor` line, for the author to fill in. It collects no answers. */
@Component({
  selector: 'vv-form-drawing',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiForm, KiInput],
  template: `
    <ki-form [showActions]="false">
      @for (row of lines(); track $index) {
        <div class="row" [attr.data-stands-for]="$index + ' ' + row.name">
          @if (locked()) {
            <span class="name">{{ row.name }}</span>
            <span class="said">{{ row.value || copy.empty }}</span>
          } @else {
            <ki-input class="name" size="sm" labelHidden [label]="copy.field" [placeholder]="copy.field" [value]="row.name"
              [attr.data-first-field]="$index === 0 ? '' : null" (focusin)="field()" (input)="write($index, 'name', $event)" (keydown)="key($event)" />
            <ki-input size="sm" labelHidden [label]="row.name || copy.value" [placeholder]="row.name ? copy.empty : copy.value" [value]="row.value"
              (focusin)="field()" (input)="write($index, 'value', $event)" (keydown)="key($event)" />
          }
        </div>
      }
    </ki-form>
    @if (form().unread.length > 0) { <pre class="words"><code>{{ form().unread.join('\n') }}</code></pre> }
  `,
  styleUrls: ['./drawing.css', './form-drawing.css'],
})
export class FormDrawing extends Fenced {
  protected readonly form = computed(() => formOf(this.text()));
  /** The fields and, while the block is open, the empty one the next is written in. */
  protected readonly lines = computed<readonly (Row | { line: null; name: string; value: string })[]>(() => {
    const rows = this.form().rows;
    return this.open() ? [...rows, { line: null, name: '', value: '' }] : rows;
  });

  protected override empty(): boolean {
    return this.form().rows.length === 0 && this.form().unread.length === 0;
  }

  protected write(at: number, part: 'name' | 'value', event: Event): void {
    const row = this.lines()[at]!;
    // A name ends at the first colon, so it holds none.
    const next = { name: row.name, value: row.value, [part]: part === 'name' ? this.typed(event).replaceAll(':', '') : this.typed(event) };
    if (row.line === null && !next.name && !next.value) return;
    this.put(withFormRow(this.text(), row.line, next.name, next.value));
  }

  protected override tidy(): void {
    const emptied = this.form().rows.filter((row) => !row.name && !row.value).reverse();
    if (emptied.length > 0) this.put(emptied.reduce((text, row) => withoutLine(text, row.line), this.text()));
  }
}
