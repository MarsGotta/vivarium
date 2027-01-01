import { ChangeDetectionStrategy, Component, ElementRef, Injector, ViewEncapsulation, afterNextRender, computed, inject, input, linkedSignal, model, signal, viewChild } from '@angular/core';
import { es, fill } from '../../../copy/es';
import type { OutlineUnit } from '../../../engine/bindings';
import { lineText } from '../../../rules/documents/outline-edit';
import { OutlineEditStore } from '../../../state/documents/outline-edit.store';
import { DocRuns } from '../doc-prose';

/**
 * What happens in a unit, changed where it is (EscaletaEstados, «Escribir un resumen en su sitio»): a press turns the words
 * into a field, ↵ ends, Esc leaves them as they were, and leaving its card saves them. Only the outline is written.
 */
@Component({
  selector: 'vv-outline-summary',
  changeDetection: ChangeDetectionStrategy.OnPush,
  encapsulation: ViewEncapsulation.None,
  imports: [DocRuns],
  template: `
    @if (editing()) {
      <textarea #field class="de-field" [attr.aria-label]="copy.summaryField" [placeholder]="copy.summaryPlaceholder" [value]="draft()"
        (input)="draft.set(field.value)" (keydown)="key($event)" (click)="pressed($event)" (dblclick)="picked($event)" (window:blur)="commit()"></textarea>
    } @else {
      <button type="button" class="vv-plain de-say" [attr.data-empty]="said() ? null : ''" [attr.aria-label]="label()" (click)="start($event)">
        @if (kept()?.text; as words) {
          <p>{{ words }}</p>
        } @else if (said()) {
          <p [vvRuns]="unit().line"></p>
        } @else {
          <p>{{ empty() }}</p>
        }
      </button>
    }
  `,
  styles: `
    vv-outline-summary { display: flex; flex-direction: column; flex: 1; min-width: 0; }
    /* A button centres its words in the room it is given: in a column they start at its top. */
    vv-outline-summary .de-say { display: flex; flex-direction: column; align-items: stretch; justify-content: flex-start; flex: 1; width: 100%; margin: 0; padding: 0; border: 0; background: none; text-align: left; font: inherit; color: inherit; cursor: text; }
    vv-outline-summary .de-say p { margin: 0; font-family: var(--vv-font-prose); font-size: calc(13px * var(--vv-text-scale, 1)); line-height: calc(19px * var(--vv-text-scale, 1)); color: var(--vv-ink-2); border-radius: 4px; }
    vv-outline-summary .de-say[data-empty] p { color: var(--vv-ink-3); }
    vv-outline-summary .de-field { flex: 1; width: 100%; box-sizing: border-box; min-height: calc(62px * var(--vv-text-scale, 1)); border: 0; outline: 0; resize: none; padding: 0; background: transparent; font-family: var(--vv-font-prose); font-size: calc(13px * var(--vv-text-scale, 1)); line-height: calc(19px * var(--vv-text-scale, 1)); color: var(--vv-ink); field-sizing: content; }
  `,
})
export class OutlineSummary {
  readonly unit = input.required<OutlineUnit>();
  /** What a unit with nothing said yet reads. */
  readonly empty = input<string>(es.outlineViews.summaryPlaceholder);
  /** Whether the field is open: the card shows it, and can open it. */
  readonly editing = model(false);
  protected readonly copy = es.outlineViews;
  private readonly edit = inject(OutlineEditStore);
  private readonly injector = inject(Injector);
  private readonly field = viewChild<ElementRef<HTMLTextAreaElement>>('field');
  protected readonly draft = signal('');
  /** What the field opened with: left as it was, she only looked, and the line may have changed from outside meanwhile. */
  private opened = '';
  /** The author pressed inside the open field: a double click there picks a word, and does not open the part. */
  private inside = false;
  private readonly line = computed(() => lineText(this.unit()));
  /** The words written here last, until the outline is read again with them: what the card says meanwhile, and what it opens with. */
  protected readonly kept = linkedSignal<string, { text: string; saved: boolean } | null>({
    source: this.line,
    // While they are on their way, what is read is what was there before them.
    computation: (_, before) => (before?.value?.saved ? null : (before?.value ?? null)),
  });
  protected readonly said = computed(() => this.kept()?.text ?? this.line());
  protected readonly label = computed(() => fill(this.copy.editSummary, { unit: this.unit().title }));

  start(event?: Event): void {
    event?.stopPropagation();
    if (this.editing()) return;
    this.inside = false;
    this.opened = this.said();
    this.draft.set(this.opened);
    this.editing.set(true);
    afterNextRender(
      () => {
        const field = this.field()?.nativeElement;
        field?.focus();
        field?.setSelectionRange(field.value.length, field.value.length);
      },
      { injector: this.injector },
    );
  }

  /** The second press of the double click that opened the field is not one of its own. */
  protected pressed(event: MouseEvent): void {
    event.stopPropagation();
    if (event.detail < 2) this.inside = true;
  }

  protected picked(event: Event): void {
    if (this.inside) event.stopPropagation();
  }

  /** Whether she wrote in the field something the outline does not say yet. */
  typed(): boolean {
    return this.editing() && this.draft() !== this.opened && this.draft() !== this.said();
  }

  protected key(event: KeyboardEvent): void {
    event.stopPropagation();
    if (event.key !== 'Escape' && event.key !== 'Enter') return;
    event.preventDefault();
    // The keys go back to the card, which opens the part with ⌘↵.
    this.field()?.nativeElement.closest<HTMLElement>('[tabindex]')?.focus();
    if (event.key === 'Escape') this.cancel();
    else void this.commit();
  }

  /** «Cancelar», as Esc: the words stay as they were. */
  cancel(): void {
    this.editing.set(false);
  }

  /** The focus goes from its card: the words are saved. While it stays in the card, so does the field. */
  left(event: FocusEvent): void {
    const card = event.currentTarget;
    if (card instanceof Node && event.relatedTarget instanceof Node && card.contains(event.relatedTarget)) return;
    void this.commit();
  }

  /** «Listo», as ↵: the words are written. When they cannot be, the field opens again with them. */
  async commit(): Promise<boolean> {
    if (!this.editing()) return true;
    const text = this.draft().trim();
    this.editing.set(false);
    if (text === this.opened || text === this.said()) return true;
    this.kept.set({ text, saved: false });
    const made = await this.edit.change({ kind: 'summary', branch: this.unit().id, text });
    if (this.kept()?.text === text) this.kept.set(made && { text, saved: true });
    if (!made) this.editing.set(true);
    return made !== null;
  }
}
