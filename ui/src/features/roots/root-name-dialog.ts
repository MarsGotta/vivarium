import { ChangeDetectionStrategy, Component, ElementRef, afterNextRender, computed, inject, input, signal, viewChild } from '@angular/core';
import { KiButton, KiInput } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { RootSummary } from '../../engine/bindings';
import { RootStore } from '../../state/roots/root.store';
import { WorkStore } from '../../state/writing/work.store';
import { Waits } from '../../shared/waits';

@Component({
  selector: 'vv-root-name-dialog',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiInput, Waits],
  templateUrl: './root-name-dialog.html',
  styleUrl: '../../shared/native-dialog.css',
})
export class RootNameDialog {
  readonly target = input.required<RootSummary>();
  private readonly work = inject(WorkStore);
  private readonly roots = inject(RootStore);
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
    if (!this.busy()) this.roots.renameDone();
  }

  protected async confirm(): Promise<void> {
    const name = this.edited()?.trim();
    if (!name || name === this.target().name || this.busy()) return;
    this.busy.set(true);
    this.failed.set(false);
    const renamed = await this.work.enterRoots(() => this.roots.rename(this.target(), name)).catch(() => false);
    this.busy.set(false);
    if (renamed) this.roots.renameDone();
    else this.failed.set(true);
  }
}
