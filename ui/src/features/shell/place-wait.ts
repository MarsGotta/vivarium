import { ChangeDetectionStrategy, Component, computed, inject } from '@angular/core';
import { es } from '../../copy/es';
import { noticed } from '../../shared/noticed';
import { Wait } from '../../shared/wait';
import { RootStore } from '../../state/roots/root.store';
import { WorkStore } from '../../state/writing/work.store';

/** The part or the root the author asked for takes its time: the gap with its shape stands over what she leaves (CargaPantallas). */
@Component({
  selector: 'vv-place-wait',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [Wait],
  template: `@if (waits()) { <div class="cover"><vv-wait noticed [shape]="root() ? 'root' : 'part'" [label]="root() ? copy.openingRoot : copy.openingPart" /></div> }`,
  styles: `
    :host { display: contents; }
    .cover { position: absolute; inset: 0; z-index: 2; padding: 64px 40px; overflow: hidden; background: var(--vv-paper); }
    .cover > vv-wait { max-width: 640px; margin: 0 auto; }
  `,
})
export class PlaceWait {
  private readonly store = inject(WorkStore);
  private readonly roots = inject(RootStore);
  protected readonly copy = es.waits;
  protected readonly root = computed(() => this.roots.opening() !== null);
  protected readonly waits = noticed(() => this.store.openingPart() !== null || this.root());
}
