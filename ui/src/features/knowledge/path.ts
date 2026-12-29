import { ChangeDetectionStrategy, Component, ElementRef, afterNextRender, computed, inject, input, output, signal } from '@angular/core';
import { KiIcon } from '@kimen/angular';
import { fill } from '../../copy/es';
import { discoveries as copy } from '../../copy/discoveries';
import type { Discoveries } from '../../engine/bindings';
import type { Whose } from '../../rules/discoveries';
import { bands } from '../../rules/discoveries-path';
import { DiscoveryLine } from './line';
import type { Dropped } from './selection';

/** «Recorrido»: each secret along the work's first level, with who finds it out in each. */
@Component({
  selector: 'vv-discovery-path',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [DiscoveryLine, KiIcon],
  templateUrl: './path.html',
  styleUrl: './path.css',
})
export class DiscoveryPath {
  readonly read = input.required<Discoveries>();
  readonly whose = input<Whose>(null);
  readonly chosen = input<string | null>(null);
  readonly history = output<string>();
  readonly moment = output<{ secret: string; who: string }>();
  readonly dropped = output<Dropped>();
  protected readonly copy = copy;
  protected readonly closedOpen = signal(false);
  protected readonly view = computed(() => bands(this.read(), this.whose()));
  protected readonly closedTitle = computed(() => fill(this.read().readerOnly ? copy.inOrder : copy.closed, { count: String(this.view().closed.length) }));
  protected readonly count = computed(() => this.read().groups.length);
  protected readonly here = computed(() => {
    const at = this.read().here;
    return at === null ? -1 : (this.read().parts[at]?.group ?? -1);
  });
  protected readonly axis = computed(() => [
    ...this.read().groups.map((group, column) => ({
      column,
      text: column === this.here() ? fill(copy.here, { group: group.label }) : group.label,
    })),
    { column: this.count(), text: copy.undecidedColumn },
  ]);
  protected readonly columns = computed(() => this.axis().map((one) => one.column));
  /** A long work scrolls sideways past twelve columns, with the names fixed. */
  protected readonly long = computed(() => this.count() >= 12);
  protected readonly width = computed(() => (this.long() ? `${262 + this.count() * 64 + 84}px` : '100%'));
  private readonly host = inject<ElementRef<HTMLElement>>(ElementRef);

  constructor() {
    // A long work opens where she is.
    afterNextRender(() => {
      const today = this.host.nativeElement.querySelector<HTMLElement>('.ticks .today');
      if (this.long() && today) this.host.nativeElement.scrollLeft = today.offsetLeft - this.host.nativeElement.clientWidth / 2 + 262;
    });
  }

  /** The middle of a column; the last one, «Sin decidir», has its own width. */
  protected x(column: number): string {
    if (column >= this.count()) return 'calc(100% - 42px)';
    return `calc((100% - 84px) * ${((column + 0.5) / this.count()).toFixed(4)})`;
  }
}
