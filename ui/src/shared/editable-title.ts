import { ChangeDetectionStrategy, Component, ElementRef, afterNextRender, computed, inject, input, signal, viewChild, Injector } from '@angular/core';
import { es } from '../copy/es';

/**
 * The title of a branch or a root, shown as the page's heading and changed where it stands: a click or Enter turns it into
 * a field, Enter or leaving it saves, Esc takes the change back, and an empty title is refused without a word of blame, unless
 * the title can be cleared: then Enter gives the branch its type's own name back.
 * What saving does is the caller's: it is the same call as the tree's «Renombrar».
 */
@Component({
  selector: 'vv-editable-title',
  changeDetection: ChangeDetectionStrategy.OnPush,
  templateUrl: './editable-title.html',
  styleUrl: './editable-title.css',
})
export class EditableTitle {
  /** The title as it is shown. */
  readonly text = input.required<string>();
  /** What the field starts with: the author's own title, which is empty when the kind of branch names it. */
  readonly value = input<string | null>(null);
  /** Whether it can be changed now: not while the editor saves, nor in a state that only shows the page. */
  readonly editable = input(true);
  /** Whether an empty title is allowed: the branch then takes the name its type gives it, as «Renombrar» with an empty field does. */
  readonly clearable = input(false);
  /** Saves a new title (empty when it was cleared). Resolves false when it could not be saved. */
  readonly save = input.required<(title: string) => Promise<boolean>>();
  protected readonly copy = es.editableTitle;
  private readonly injector = inject(Injector);
  private readonly field = viewChild<ElementRef<HTMLInputElement>>('field');
  private readonly opener = viewChild<ElementRef<HTMLButtonElement>>('opener');
  protected readonly editing = signal(false);
  protected readonly draft = signal('');
  protected readonly problem = signal<string | null>(null);
  protected readonly saving = signal(false);
  protected readonly start = computed(() => this.value() ?? this.text());

  protected begin(): void {
    if (!this.editable() || this.editing()) return;
    this.draft.set(this.start());
    this.problem.set(null);
    this.editing.set(true);
    afterNextRender(() => {
      const field = this.field()?.nativeElement;
      field?.focus();
      field?.select();
    }, { injector: this.injector });
  }

  protected typed(event: Event): void {
    if (event.target instanceof HTMLInputElement) this.draft.set(event.target.value);
    this.problem.set(null);
  }

  /** Saves the title. It stays open while the title is refused or could not be saved, and says so quietly. */
  protected async commit(restoreFocus = true): Promise<void> {
    if (this.saving() || !this.editing()) return;
    const title = this.draft().trim();
    if (title === this.start().trim()) return this.finish(restoreFocus);
    if (title === '' && !this.clearable()) {
      this.problem.set(this.copy.empty);
      return;
    }
    this.saving.set(true);
    const saved = await this.save()(title).catch(() => false);
    this.saving.set(false);
    if (saved) this.finish(restoreFocus);
    else this.problem.set(this.copy.failed);
  }

  /** Leaving the field saves a good title, wherever the author went next; an empty one goes back to what it was. */
  protected leave(): void {
    if (this.saving() || !this.editing()) return;
    if (this.draft().trim() === '') this.finish(false);
    else void this.commit(false);
  }

  protected cancel(event: Event): void {
    event.stopPropagation();
    this.finish();
  }

  private finish(restoreFocus = true): void {
    this.editing.set(false);
    this.problem.set(null);
    if (restoreFocus) afterNextRender(() => this.opener()?.nativeElement.focus(), { injector: this.injector });
  }
}
