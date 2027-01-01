import { ChangeDetectionStrategy, Component, ElementRef, afterRenderEffect, computed, inject, input, output, signal, untracked, viewChild } from '@angular/core';
import { es } from '../../copy/es';
import type { WorkSummary } from '../../engine/bindings';
import { TreesStore } from '../../state/library/trees.store';

/** The name of a tree, which opens it. «Cambiar el nombre» turns it into a field where it stands: Enter saves and Esc takes the change back. */
@Component({
  selector: 'vv-tree-name',
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: `
    @if (editing()) {
      <input #field type="text" [value]="work().title" [readOnly]="saving()" [attr.aria-label]="copy.nameOf" [attr.aria-invalid]="problem() ? 'true' : null"
        spellcheck="false" autocorrect="off" autocapitalize="off" (keydown.enter)="save(field)" (keydown.escape)="leave($event)" (blur)="left(field)" />
      @if (problem(); as why) { <span class="problem" role="status">{{ why }}</span> }
    } @else {
      <button #opener type="button" class="work-open" (click)="opened.emit()">{{ work().title }}</button>
    }
  `,
  styles: `
    :host { display: block; min-width: 0; }
    .work-open, input { box-sizing: border-box; width: 100%; margin: 0; padding: 0; border: 0; background: transparent; color: inherit; font: inherit; text-align: left; }
    .work-open { cursor: pointer; }
    /* The whole card opens the tree: its name's button stretches over it. */
    .work-open::after { content: ''; position: absolute; inset: 0; border-radius: inherit; }
    .work-open:focus-visible { outline: none; }
    .work-open:focus-visible::after { outline: 2px solid var(--vv-moss); outline-offset: 2px; }
    input { display: block; height: 1lh; position: relative; z-index: 1; border-radius: var(--vv-r-sm); caret-color: var(--vv-moss); }
    input:focus-visible { outline: 1px solid var(--vv-moss); outline-offset: 3px; }
    .problem { display: block; font: 12px/18px var(--vv-font-ui); color: var(--vv-ink-2); }
  `,
})
export class TreeName {
  readonly work = input.required<WorkSummary>();
  readonly opened = output();
  private readonly trees = inject(TreesStore);
  private readonly field = viewChild<ElementRef<HTMLInputElement>>('field');
  private readonly opener = viewChild<ElementRef<HTMLButtonElement>>('opener');
  protected readonly copy = es.library;
  protected readonly saving = signal(false);
  protected readonly problem = signal<string | null>(null);
  protected readonly editing = computed(() => this.trees.renaming() === this.work().id);
  private back = false;

  constructor() {
    afterRenderEffect(() => {
      const field = this.field()?.nativeElement;
      const opener = this.opener()?.nativeElement;
      untracked(() => {
        if (field) {
          field.focus();
          field.select();
        } else if (this.back) opener?.focus();
        this.back = false;
      });
    });
  }

  protected async save(field: HTMLInputElement, focus = true): Promise<void> {
    if (this.saving()) return;
    const name = field.value.trim();
    if (name === '') this.problem.set(es.editableTitle.empty);
    else if (name === this.work().title) this.finish(focus);
    else {
      this.saving.set(true);
      const saved = await this.trees.rename(this.work(), name);
      this.saving.set(false);
      if (saved) this.finish(focus);
      else this.problem.set(es.editableTitle.failed);
    }
  }

  protected leave(event: Event): void {
    event.stopPropagation();
    this.finish(true);
  }

  /** Going somewhere else keeps a good name; an empty one goes back to what it was. */
  protected left(field: HTMLInputElement): void {
    if (this.saving() || !this.editing()) return;
    if (field.value.trim() === '') this.finish(false);
    else void this.save(field, false);
  }

  private finish(focus: boolean): void {
    this.back = focus;
    this.problem.set(null);
    this.trees.renaming.set(null);
  }
}
