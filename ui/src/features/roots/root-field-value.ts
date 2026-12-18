import { ChangeDetectionStrategy, Component, computed, inject, input, signal } from '@angular/core';
import { KiIcon, KiIconButton, KiOption, KiSelect } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { RootValue } from '../../engine/bindings';
import { hasLink, relativeLink, valuePieces, withLinkTo } from '../../rules/roots';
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
  imports: [KiIcon, KiIconButton, KiOption, KiSelect, RootRecords],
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
          @if (editableLinks() && piece.link !== null) {
            <ki-icon-button class="link-change" variant="quaternary" size="xs" [label]="changeLabel(piece.text)" (click)="pick(piece.link)">
              <ki-icon name="pen-line" />
            </ki-icon-button>
          }
        }
      </span>
      @if (picking() !== null) {
        <ki-select class="link-picker" size="sm" [label]="copy.linkPicker" [value]="current()" [disabled]="roots.busy()" (change)="chosen($event)">
          @for (root of choices(); track root.id) {
            <ki-option [value]="root.id">{{ root.name }}</ki-option>
          }
        </ki-select>
      }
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
    const text = this.words();
    if (!hasLink(text)) return null;
    return valuePieces(text, this.roots.view()?.summary.id ?? '', this.known());
  });
  /** What the value says now: her pending change when she has made one that is not saved yet, so that a second change builds on the first. */
  private readonly words = computed(() => {
    const row = this.field();
    return row.values.length === 1 ? this.roots.fieldText(row) : row.values.join(' · ');
  });

  /** Which link of the value she is choosing the root of, when she is. */
  protected readonly picking = signal<number | null>(null);
  /** A value that is one text with links in it can be changed here: the link says which root, and the words stay hers. */
  protected readonly editableLinks = computed(() => this.field().editable && this.field().values.length === 1);
  /** The roots a link can name: any other root of the work that is not broken. */
  protected readonly choices = computed(() => {
    const own = this.roots.view()?.summary.id;
    return (this.roots.catalogue.hasValue() ? this.roots.catalogue.value().roots : []).filter((root) => !root.malformed && root.id !== own);
  });
  /** The root the link being changed names now, so the picker starts there. */
  protected readonly current = computed(() => {
    const at = this.picking();
    return this.pieces()?.find((piece) => piece.link === at)?.rootId ?? '';
  });

  protected pick(link: number): void {
    this.picking.update((now) => (now === link ? null : link));
  }

  /** Writes the link back as a Markdown link to the root she chose, named by it, through the same save as any field. */
  protected chosen(event: Event): void {
    const at = this.picking();
    const from = this.roots.view()?.summary.id;
    const target = this.choices().find((root) => root.id === (event.currentTarget as HTMLSelectElement).value);
    if (at === null || !from || !target) return;
    this.picking.set(null);
    this.change(withLinkTo(this.words(), at, target.name, relativeLink(from, target.id)));
  }

  protected changeLabel(name: string): string {
    return fill(this.copy.changeLink, { name });
  }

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
