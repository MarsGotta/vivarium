import { ChangeDetectionStrategy, Component, ElementRef, effect, inject, input, viewChild } from '@angular/core';
import { KiButton } from '@kimen/angular';
import { es } from '../../copy/es';
import type { RootReference, RootValue } from '../../engine/bindings';
import { RootStore, type RootRecordTarget } from '../../state/root.store';
import { WorkStore } from '../../state/work.store';
import { Waits } from '../../shared/waits';

@Component({
  selector: 'vv-root-record-editor',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, Waits],
  templateUrl: './root-record-editor.html',
  styleUrl: './root-fields.css',
})
export class RootRecordEditor {
  protected readonly copy = es.roots;
  protected readonly roots = inject(RootStore);
  private readonly work = inject(WorkStore);
  private readonly form = viewChild<ElementRef<HTMLFormElement>>('form');
  readonly field = input.required<RootValue>();
  readonly target = input.required<RootRecordTarget>();

  constructor() {
    effect(() => {
      this.form()?.nativeElement.querySelector<HTMLElement>('input:not([readonly]), textarea:not([readonly])')?.focus();
    });
  }

  protected references(target: RootReference | undefined): { id: string; label: string }[] {
    if (target === 'branch') return this.work.work()?.nodes ?? [];
    if (target !== 'root' || !this.roots.catalogue.hasValue()) return [];
    return this.roots.catalogue.value().roots.filter((root) => !root.malformed).map((root) => ({ id: root.id, label: root.name }));
  }

  protected finish(event: Event): void {
    event.preventDefault();
    this.roots.closeRecord(this.target());
  }
}
