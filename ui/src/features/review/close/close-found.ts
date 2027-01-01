import { ChangeDetectionStrategy, Component, computed, input, output, signal } from '@angular/core';
import { KiButton, KiIcon } from '@kimen/angular';
import { discoveries as copy } from '../../../copy/discoveries';
import type { Discoveries } from '../../../engine/bindings';
import { type Left, inPart } from '../../../rules/review/close-found';
import { READER } from '../../../rules/story/discoveries';
import { DiscoveryParts } from '../../story';
import { Segments, type Segment } from '../../../shared/segments';

/** «Editar» on a discovery the close proposes: the pieces of the panel, inside the card. */
@Component({
  selector: 'vv-close-found',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [DiscoveryParts, KiButton, KiIcon, Segments],
  templateUrl: './close-found.html',
  styleUrl: './close-found.css',
})
export class CloseFound {
  readonly left = input.required<Left>();
  readonly read = input.required<Discoveries>();
  readonly closing = input.required<string>();
  readonly changed = output<Left>();
  protected readonly copy = copy;
  protected readonly turns: readonly Segment<'suspects' | 'knows'>[] = [{ value: 'suspects', label: copy.suspectsIt }, { value: 'knows', label: copy.knowsIt }];
  protected readonly menu = signal<{ x: number; y: number } | null>(null);
  protected readonly people = computed(() => [
    { id: READER, name: copy.reader },
    ...(this.read().readerOnly ? [] : this.read().people),
  ]);
  protected readonly parts = computed(() => this.read().parts.map((one, part) => ({ part, label: one.label })));
  protected readonly label = computed(() => this.read().parts.find((one) => one.id === this.left().part)?.label ?? '');

  protected open(event: MouseEvent): void {
    const box = (event.currentTarget as HTMLElement).getBoundingClientRect();
    this.menu.set({ x: box.left, y: box.bottom + 4 });
  }

  protected place(at: number): void {
    this.menu.set(null);
    this.changed.emit(inPart(this.left(), this.read(), this.closing(), at));
  }
}
