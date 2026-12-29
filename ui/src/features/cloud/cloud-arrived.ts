import { ChangeDetectionStrategy, Component, computed, effect, inject, signal, untracked } from '@angular/core';
import { KiIcon, KiIconButton } from '@kimen/angular';
import { es, fill, agree } from '../../copy/es';
import { CloudStore } from '../../state/cloud.store';
import { WorkStore } from '../../state/work.store';

/** How long the notice stays before it goes by itself. */
const SHOWN_MS = 8000;

/** «Esta parte ha cambiado en tu iPhone» (CopiaEstados): only for the text she has open; what is new is marked in it. */
@Component({
  selector: 'vv-cloud-arrived',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiIcon, KiIconButton],
  template: `
    @if (words(); as title) {
      <section class="vv-cf" role="status" [attr.aria-label]="title">
        <div class="vv-cf-h">
          <div class="said"><b>{{ title }}</b><small>{{ copy.body }}</small></div>
          <ki-icon-button variant="quaternary" size="xs" [label]="copy.close" (click)="dismiss()"><ki-icon name="x" /></ki-icon-button>
        </div>
      </section>
    }
  `,
})
export class CloudArrived {
  private readonly cloud = inject(CloudStore);
  private readonly work = inject(WorkStore);
  protected readonly copy = es.cloud.arrived;
  private readonly gone = signal(false);
  protected readonly words = computed(() => {
    const came = this.cloud.arrived();
    const open = this.work.current();
    const workId = this.work.work()?.id;
    if (!came || !open || !workId || this.gone() || this.work.roots.active()) return null;
    if (this.work.markedPart() !== open.id || !came.paths.includes(`${workId}/${open.id}`)) return null;
    return fill(agree(this.copy.title, open.level.gender), { noun: open.level.noun, device: came.device });
  });

  constructor() {
    effect((onCleanup) => {
      if (!this.cloud.arrived()) return;
      untracked(() => this.gone.set(false));
      const timer = setTimeout(() => this.gone.set(true), SHOWN_MS);
      onCleanup(() => clearTimeout(timer));
    });
  }

  protected dismiss(): void {
    this.gone.set(true);
  }
}
