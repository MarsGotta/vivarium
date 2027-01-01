import { ChangeDetectionStrategy, Component, computed, inject } from '@angular/core';
import { sameName } from '../../../rules/roots/properties';
import { RootPageStore } from '../../../state/roots/root-page.store';
import { RootStore } from '../../../state/roots/root.store';
import { NewRootStore } from '../../../state/roots/new-root.store';

interface DraftRow {
  readonly name: string;
  readonly help: string;
  /** The kit's field the AI proposes for, when this property is one of them. */
  readonly key: string | null;
}

/**
 * A root being made (RaizNueva): the properties its template marks, empty, with their help in grey, or what the AI proposed for
 * them, which she can still change. A click on an empty one makes the root and opens it, once it has a name.
 */
@Component({
  selector: 'vv-draft-rows',
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: `
    @for (row of rows(); track row.name) {
      <div class="row" [attr.data-row]="row.name">
        <button type="button" class="vv-plain name">{{ row.name }}</button>
        @if (row.key !== null && form.filled(row.key) !== undefined) {
          <textarea #filled class="vv-add" rows="1" [attr.aria-label]="row.name" [value]="form.filled(row.key) ?? ''"
            (input)="form.changeFill(row.key, filled.value)" spellcheck="false" autocorrect="off" autocapitalize="off"></textarea>
        } @else {
          <span class="help">{{ row.help }}</span>
        }
      </div>
    }
  `,
  host: { '(click)': 'clicked($event)' },
  styles: `
    :host { display: block; }
    /* RaizNueva draws each hairline as the page of a root does: inside the row's side room, not across it. */
    .row { position: relative; display: grid; grid-template-columns: minmax(0, min(calc(150px * var(--vv-text-scale, 1)), 40%)) minmax(0, 1fr); gap: 0 12px; margin: 0 -12px; padding: 9px 12px;
      font-size: var(--vv-text-ui); line-height: 20px; }
    .row::before { content: ''; position: absolute; left: 12px; right: 12px; top: 0; height: 1px; background: var(--vv-line); }
    .name { justify-self: start; text-align: left; color: var(--vv-ink-3); }
    .help { color: var(--vv-ink-3); }
    textarea { display: block; field-sizing: content; min-height: 1lh; width: 100%; box-sizing: border-box; border: 0; padding: 0; resize: none; font: inherit;
      background: var(--vv-add-bg); color: var(--vv-add); border-radius: 2px; }
  `,
})
export class DraftRows {
  protected readonly roots = inject(RootStore);
  protected readonly form = inject(NewRootStore);
  private readonly page = inject(RootPageStore);
  private readonly fields = computed(() => this.roots.draft()?.fields.filter((field) => field.key !== 'sources' && !field.structured) ?? []);
  protected readonly rows = computed<DraftRow[]>(() => {
    const keyOf = (name: string): string | null => this.fields().find((field) => sameName(field.property ?? field.label, name))?.key ?? null;
    const marked = (this.page.template()?.properties ?? []).filter((one) => one.shownAtCreation)
      .map((one) => ({ name: one.name, help: one.help, key: keyOf(one.name) }));
    // What the AI proposed beyond what the template marks is shown too, so nothing of it is hidden.
    const extra = this.fields().filter((field) => this.form.filled(field.key) !== undefined && !marked.some((row) => row.key === field.key))
      .map((field) => ({ name: field.property ?? field.label, help: field.hint, key: field.key }));
    return [...marked, ...extra];
  });

  protected clicked(event: Event): void {
    const target = event.target as HTMLElement;
    const name = target.closest('textarea') ? null : target.closest('[data-row]')?.getAttribute('data-row');
    const row = this.rows().find((one) => one.name === name);
    if (row) void this.start(row);
  }

  private async start(row: DraftRow): Promise<void> {
    if (!this.form.name().trim()) {
      document.querySelector<HTMLInputElement>('vv-root-head h1 input')?.focus();
      return;
    }
    await this.form.create();
    await this.page.add(row.name, this.page.template()?.properties.find((one) => one.name === row.name)?.holds ?? 'text');
  }
}
