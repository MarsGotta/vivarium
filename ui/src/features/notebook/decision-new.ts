import { ChangeDetectionStrategy, Component, ElementRef, computed, effect, inject, output, untracked, viewChild } from '@angular/core';
import { KiButton, KiIcon } from '@kimen/angular';
import { es } from '../../copy/es';
import { heldForm } from '../../state/library/held-forms';
import { NotebookStore } from '../../state/notebook/notebook.store';
import { WorkStore } from '../../state/writing/work.store';
import { OpenWorkStore } from '../../state/tree/open-work.store';

/** Where a new decision is written: a line at the top of the page that opens where it is (P16). */
@Component({
  selector: 'vv-decision-new',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiIcon],
  template: `
    @if (open()) {
      <form class="editor" (submit)="save($event)">
        <textarea #field rows="2" [attr.aria-label]="copy.written" [placeholder]="copy.write" [value]="form()" (input)="write($event)"
          (keydown.meta.enter)="save($event)" (keydown.escape)="cancel()"></textarea>
        <div class="editor-ways">
          <ki-button type="submit" variant="secondary" size="xs" [disabled]="!form().trim()" [loading]="store.busy()" [loadingLabel]="copy.saving" (click)="save($event)">{{ copy.save }}</ki-button>
          <ki-button variant="quaternary" size="xs" (click)="cancel()">{{ copy.cancel }}</ki-button>
          <span class="vv-meta">{{ copy.saveHint }}</span>
        </div>
      </form>
    } @else {
      <button type="button" class="vv-plain closed" (click)="store.startEntry('decision')"><ki-icon name="plus" aria-hidden="true" />{{ copy.write }}</button>
    }
  `,
  styleUrl: './notebook-pages.css',
  styles: `
    .closed { display: flex; align-items: center; gap: 8px; width: 100%; box-sizing: border-box; min-height: 44px; margin-top: 20px; padding: var(--vv-s2) 14px; border: 1px solid var(--vv-line); border-radius: 12px; background: var(--vv-raised); font-size: calc(14px * var(--vv-text-scale, 1)); color: var(--vv-ink-3); }
    .closed:hover { border-color: var(--vv-line-2); }
    .closed ki-icon { width: 16px; height: 16px; color: var(--vv-moss); }
  `,
})
export class DecisionNew {
  protected readonly store = inject(NotebookStore);
  private readonly work = inject(WorkStore);
  private readonly openWork = inject(OpenWorkStore);
  protected readonly copy = es.notebook.pages;
  readonly written = output<string>();
  protected readonly form = heldForm(() => `new-decision/${this.openWork.id() ?? ''}`, () => {
    const id = this.openWork.id() ?? '';
    return { name: es.notebook.pages.written, show: () => this.work.openRequested(id, { form: () => this.work.openNotebook(null, 'decision') }) };
  }, '');
  protected readonly open = computed(() => this.store.creating() === 'decision' || this.form() !== '');
  private readonly field = viewChild<ElementRef<HTMLTextAreaElement>>('field');

  constructor() {
    effect(() => this.field()?.nativeElement.focus());
    effect(() => {
      const draft = this.store.draft();
      if (!draft) return;
      untracked(() => {
        // What she had half written stays, and the draft goes on a line of its own after it.
        const written = this.form().trimEnd();
        if (!written) this.form.set(draft);
        else if (!written.includes(draft)) this.form.set(`${written}\n${draft}`);
        this.store.begin('');
      });
    });
  }

  protected write(event: Event): void {
    this.store.writing('decision');
    this.form.set((event.target as HTMLTextAreaElement).value);
  }

  protected cancel(): void {
    this.form.drop();
    this.form.set('');
    this.store.startEntry(null);
  }

  protected async save(event: Event): Promise<void> {
    event.preventDefault();
    const text = this.form().trim();
    if (!text) return;
    const entry = await this.store.writeDown(text);
    if (!entry) return;
    this.cancel();
    this.written.emit(entry.id);
  }
}
