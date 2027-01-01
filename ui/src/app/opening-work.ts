import { ChangeDetectionStrategy, Component, computed, inject } from '@angular/core';
import { es, fill } from '../copy/es';
import { noticed } from '../shared/noticed';
import { Skeleton } from '../shared/skeleton';
import { Wait } from '../shared/wait';
import { SpaceStore } from '../state/library/space.store';
import { OpenWorkStore } from '../state/tree/open-work.store';

/** A work on its way from the library (CargaPantallas): its bar with its name, and the gap of the lateral and of the text. */
@Component({
  selector: 'vv-opening-work',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [Skeleton, Wait],
  template: `
    @if (waits()) {
      <div class="vv-window opening">
        <header class="bar" data-tauri-drag-region><div class="vv-controls-slot" aria-hidden="true" data-tauri-drag-region></div><b>{{ title() }}</b></header>
        <div class="row">
          <div class="lateral"><vv-skeleton shape="lateral" /></div>
          <main><vv-wait noticed shape="part" [label]="label()" (halted)="openWork.stopOpening()" /></main>
        </div>
      </div>
    }
  `,
  styles: `
    :host { display: contents; }
    .opening { position: fixed; inset: 0; z-index: 5; display: flex; flex-direction: column; }
    .bar { flex: none; display: flex; align-items: center; min-height: 52px; padding: 0 12px 0 18px; font-size: 13px; }
    .row { flex: 1 1 0; min-height: 0; display: flex; border-top: 1px solid var(--vv-line); }
    .lateral { flex: 0 0 248px; box-sizing: border-box; padding: 20px 16px; border-right: 1px solid var(--vv-line); }
    main { flex: 1 1 0; min-width: 0; padding: 64px 40px; background: var(--vv-paper); }
    main > vv-wait { max-width: 640px; margin: 0 auto; }
  `,
})
export class OpeningWork {
  private readonly openWork = inject(OpenWorkStore);
  private readonly space = inject(SpaceStore);
  protected readonly waits = noticed(() => this.openWork.opening() !== null && this.openWork.work() === null);
  protected readonly title = computed(() => {
    const status = this.space.status();
    return status?.kind === 'space' ? status.works.find((work) => work.id === this.openWork.opening())?.title ?? '' : '';
  });
  protected readonly label = computed(() => fill(es.waits.openingWork, { title: this.title() }));
}
