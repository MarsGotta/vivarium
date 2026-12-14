import { ChangeDetectionStrategy, Component, computed, inject, input } from '@angular/core';
import { es, fill } from '../../copy/es';
import type { RootValue } from '../../engine/bindings';
import { hasLink, valuePieces } from '../../rules/roots';
import { RootStore } from '../../state/root.store';
import { WorkStore } from '../../state/work.store';
import { RootRecords } from './root-records';

/**
 * What one row of a root's card says (PropPersonaje): its list of people, its text to type in, or, when the value names another
 * root by a link, the link's words that open it. The author's own fields are typed in the same way as the kit's.
 */
@Component({
  selector: 'vv-root-field-value',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [RootRecords],
  template: `
    @let row = field();
    @if (row.field.structured) {
      <vv-root-records [field]="row" />
      @if (unnoted()) {
        <span class="unnoted">{{ copy.unnoted }}</span>
      }
    } @else if (pieces(); as linked) {
      <span class="field-text">
        @for (piece of linked; track $index) {
          @if (piece.rootId; as target) {
            <a href="#" class="field-link" [attr.aria-label]="openLabel(piece.text)" (click)="open($event, target)">{{ piece.text }}</a>
          } @else {
            <span>{{ piece.text }}</span>
          }
        }
      </span>
    } @else if (row.editable) {
      <textarea #text rows="1" [attr.aria-label]="row.field.label" [value]="roots.fieldText(row)" [placeholder]="row.field.hint"
        [readOnly]="roots.busy()" (input)="change(text.value)" spellcheck="false" autocorrect="off" autocapitalize="off"></textarea>
    } @else {
      <span class="field-text" [attr.title]="row.fromText ? copy.fromText : null">{{ row.values.join(' · ') }}</span>
    }
  `,
  styleUrl: './root-fields.css',
})
export class RootFieldValue {
  readonly field = input.required<RootValue>();
  protected readonly roots = inject(RootStore);
  private readonly work = inject(WorkStore);
  protected readonly copy = es.roots;
  private readonly known = computed(() => new Set((this.roots.catalogue.hasValue() ? this.roots.catalogue.value().roots : []).map((root) => root.id)));
  /** A list the kind of root is about, with nobody in it yet and nobody being added: it says so. */
  protected readonly unnoted = computed(() => !this.field().records.length && this.roots.recordTarget()?.key !== this.field().field.key);
  /** The value's pieces when it holds a link: its words show, never its marks. */
  protected readonly pieces = computed(() => {
    const row = this.field();
    if (!row.values.some(hasLink)) return null;
    return valuePieces(row.values.join(' · '), this.roots.view()?.summary.id ?? '', this.known());
  });

  protected change(value: string): void {
    const row = this.field();
    if (row.own === null) this.roots.changeField(row.field.key, value);
    else this.roots.changeOwn(row, value);
  }

  protected open(event: Event, id: string): void {
    event.preventDefault();
    void this.work.openMentionRoot(id);
  }

  protected openLabel(name: string): string {
    return fill(this.copy.openLinked, { name });
  }
}
