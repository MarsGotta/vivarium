import { ChangeDetectionStrategy, Component, ElementRef, afterNextRender, computed, inject, input, signal, viewChild } from '@angular/core';
import { KiButton, KiInput } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { RootSummary } from '../../engine/bindings';
import { WorkStore } from '../../state/work.store';
import { Waits } from '../../shared/waits';

@Component({
  selector: 'vv-root-name-dialog',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiInput, Waits],
  templateUrl: './root-name-dialog.html',
  styleUrl: './root-name-dialog.css',
})
export class RootNameDialog {
  readonly target = input.required<RootSummary>();
  private readonly work = inject(WorkStore);
  private readonly modal = viewChild.required<ElementRef<HTMLDialogElement>>('modal');
  protected readonly copy = es.roots;
  protected readonly title = computed(() => fill(this.copy.renameTitle, { name: this.target().name }));
  protected readonly hint = computed(() => fill(this.copy.renameHint, { name: this.target().name }));
  protected readonly edited = signal<string | null>(null);
  protected readonly busy = signal(false);
  protected readonly failed = signal(false);

  constructor() {
    afterNextRender(() => this.modal().nativeElement.showModal());
  }

  protected inputName(event: Event): void {
    const field = event.target;
    if (field instanceof HTMLElement && 'value' in field && typeof field.value === 'string') {
      this.edited.set(field.value);
    }
  }

  protected close(event?: Event): void {
    event?.preventDefault();
    if (!this.busy()) this.work.roots.renameTarget.set(null);
  }

  protected async confirm(): Promise<void> {
    const name = this.edited()?.trim();
    if (!name || name === this.target().name || this.busy()) return;
    this.busy.set(true);
    this.failed.set(false);
    try {
      await this.work.enterRoots(async () => {
        await this.work.roots.rename(this.target(), name);
        this.work.roots.renameTarget.set(null);
      });
      this.failed.set(this.work.roots.renameTarget() !== null);
    } catch {
      this.failed.set(true);
    } finally {
      this.busy.set(false);
    }
  }
}
