import { ChangeDetectionStrategy, Component, ElementRef, afterNextRender, inject, input, output, signal, viewChild } from '@angular/core';
import { KiIcon } from '@kimen/angular';
import { es } from '../../copy/es';
import { RootCatalogueStore } from '../../state/roots/root-catalogue.store';

@Component({
  selector: 'vv-root-group-name',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiIcon],
  templateUrl: './root-group-name.html',
  styleUrl: './root-group-name.css',
})
export class RootGroupName {
  readonly type = input.required<string>();
  readonly closed = output<void>();
  private readonly rootList = inject(RootCatalogueStore);
  private readonly field = viewChild.required<ElementRef<HTMLInputElement>>('field');
  protected readonly copy = es.roots;
  protected readonly busy = signal(false);
  protected readonly failed = signal(false);

  constructor() {
    afterNextRender(() => this.field().nativeElement.focus());
  }

  protected cancel(): void {
    if (!this.busy()) this.closed.emit();
  }

  protected async create(event: Event): Promise<void> {
    event.preventDefault();
    const name = this.field().nativeElement.value.trim();
    if (!name || this.busy()) return;
    this.busy.set(true);
    this.failed.set(false);
    try {
      await this.rootList.createGroup(this.type(), name);
      this.closed.emit();
    } catch {
      this.failed.set(true);
    } finally {
      this.busy.set(false);
    }
  }
}
