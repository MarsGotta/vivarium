import { ChangeDetectionStrategy, Component, ElementRef, Injector, ViewEncapsulation, afterNextRender, computed, inject, input, model, signal, viewChild } from '@angular/core';
import { es, fill } from '../../../copy/es';
import type { OutlineUnit } from '../../../engine/bindings';
import { lineText } from '../../../rules/outline-edit';
import { OutlineEditStore } from '../../../state/outline-edit.store';
import { DocRuns } from '../doc-prose';

/**
 * What happens in a unit, changed where it is (EscaletaEstados, «Escribir un resumen en su sitio»): a press turns the words
 * into a field, ↵ ends, Esc leaves them as they were, and leaving the field saves them. Only the outline is written.
 */
@Component({
  selector: 'vv-outline-summary',
  changeDetection: ChangeDetectionStrategy.OnPush,
  encapsulation: ViewEncapsulation.None,
  imports: [DocRuns],
  template: `
    @if (editing()) {
      <textarea #field class="de-field" [attr.aria-label]="copy.summaryField" [placeholder]="copy.summaryPlaceholder" [value]="draft()"
        (input)="draft.set(field.value)" (keydown)="key($event)" (blur)="commit()" (click)="$event.stopPropagation()"></textarea>
    } @else {
      <button type="button" class="vv-plain de-say" [attr.data-empty]="said() ? null : ''" [attr.aria-label]="label()" (click)="start($event)">
        @if (said()) {
          <p [vvRuns]="unit().line"></p>
        } @else {
          <p>{{ copy.summaryPlaceholder }}</p>
        }
      </button>
    }
  `,
  styles: `
    vv-outline-summary { display: flex; flex-direction: column; flex: 1; min-width: 0; }
    vv-outline-summary .de-say { display: block; flex: 1; width: 100%; margin: 0; padding: 0; border: 0; background: none; text-align: left; font: inherit; color: inherit; cursor: text; }
    vv-outline-summary .de-say p { margin: 0; font-family: var(--vv-font-prose); font-size: calc(13px * var(--vv-text-scale, 1)); line-height: calc(19px * var(--vv-text-scale, 1)); color: var(--vv-ink-2); border-radius: 4px; }
    vv-outline-summary .de-say[data-empty] p { color: var(--vv-ink-3); }
    vv-outline-summary .de-field { flex: 1; width: 100%; box-sizing: border-box; min-height: calc(62px * var(--vv-text-scale, 1)); border: 0; outline: 0; resize: none; padding: 0; background: transparent; font-family: var(--vv-font-prose); font-size: calc(13px * var(--vv-text-scale, 1)); line-height: calc(19px * var(--vv-text-scale, 1)); color: var(--vv-ink); field-sizing: content; }
  `,
})
export class OutlineSummary {
  readonly unit = input.required<OutlineUnit>();
  /** Whether the field is open: the card shows it, and can open it. */
  readonly editing = model(false);
  protected readonly copy = es.outlineViews;
  private readonly edit = inject(OutlineEditStore);
  private readonly injector = inject(Injector);
  private readonly field = viewChild<ElementRef<HTMLTextAreaElement>>('field');
  protected readonly draft = signal('');
  protected readonly said = computed(() => lineText(this.unit()));
  protected readonly label = computed(() => fill(this.copy.editSummary, { unit: this.unit().title }));

  start(event?: Event): void {
    event?.stopPropagation();
    if (this.editing()) return;
    this.draft.set(this.said());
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

  /** Whether the field holds something the outline does not say yet. */
  typed(): boolean {
    return this.editing() && this.draft() !== this.said();
  }

  protected key(event: KeyboardEvent): void {
    event.stopPropagation();
    if (event.key === 'Escape') {
      event.preventDefault();
      this.editing.set(false);
    } else if (event.key === 'Enter') {
      event.preventDefault();
      this.commit();
    }
  }

  commit(): void {
    if (!this.editing()) return;
    const text = this.draft().trim();
    this.editing.set(false);
    if (text !== this.said()) void this.edit.change({ kind: 'summary', branch: this.unit().id, text });
  }
}
