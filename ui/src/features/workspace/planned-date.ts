import { ChangeDetectionStrategy, Component, type ElementRef, afterRenderEffect, computed, inject, linkedSignal, signal, viewChild } from '@angular/core';
import { KiButton, KiIcon } from '@kimen/angular';
import { es } from '../../copy/es';
import { isIsoDate, plannedName, shortPlanned } from '../../rules/planned';
import { WorkStore } from '../../state/work.store';
import { Waits } from '../../shared/waits';

/**
 * The planned delivery date of the open branch, in its header, and the popover that sets it: as
 * Main.dc.html draws the control and EstadosOficio.dc.html the popover. It is shown, never counted.
 */
@Component({
  selector: 'vv-planned-date',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiIcon, Waits],
  templateUrl: './planned-date.html',
  styleUrl: './planned-date.css',
  host: { '(document:keydown.escape)': 'close()' },
})
export class PlannedDate {
  private readonly store = inject(WorkStore);
  protected readonly copy = es.planned;
  protected readonly open = linkedSignal({ source: () => this.store.current()?.id, computation: () => false });
  protected readonly busy = signal(false);
  protected readonly failed = signal(false);
  protected readonly text = signal('');
  protected readonly planned = computed(() => this.store.current()?.planned ?? null);
  protected readonly words = computed(() => {
    const date = this.planned();
    return date ? shortPlanned(date) : this.copy.none;
  });
  /** A published part has no planned day: the line under its title says the day it came out instead. */
  protected readonly published = computed(() => this.store.current()?.status === 'published');
  protected readonly name = computed(() => plannedName(this.planned()));
  protected readonly valid = computed(() => isIsoDate(this.text()));

  private readonly popover = viewChild<ElementRef<HTMLFormElement>>('popover');

  constructor() {
    afterRenderEffect({ write: () => this.popover()?.nativeElement.showPopover() });
  }

  protected toggle(): void {
    if (this.open()) {
      this.close();
      return;
    }
    this.text.set(this.planned() ?? '');
    this.failed.set(false);
    this.open.set(true);
  }

  protected close(): void {
    if (!this.busy()) this.open.set(false);
  }

  protected async save(): Promise<void> {
    if (this.valid()) await this.write(this.text());
  }

  protected async clear(): Promise<void> {
    await this.write(null);
  }

  private async write(date: string | null): Promise<void> {
    if (this.busy()) return;
    this.busy.set(true);
    const result = await this.store.setPlanned(date);
    this.busy.set(false);
    if (result) this.open.set(false);
    else this.failed.set(true);
  }
}
