import { ChangeDetectionStrategy, Component, computed, inject } from '@angular/core';
import { KiBadge, KiButton, KiCard, KiIcon, KiIconButton } from '@kimen/angular';
import { es } from '../../copy/es';
import { Engine } from '../../engine/engine.service';
import { longPlanned } from '../../rules/planned';
import { ConnectionsStore } from '../../state/connections.store';
import { SpaceStore } from '../../state/space.store';
import { WorkStore } from '../../state/work.store';

/** The author space and its works, as the library draws them: only what works today. */
@Component({
  selector: 'vv-library',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiBadge, KiButton, KiCard, KiIcon, KiIconButton],
  templateUrl: './library.html',
  styleUrl: './library.css',
})
export class Library {
  private readonly space = inject(SpaceStore);
  private readonly work = inject(WorkStore);
  private readonly engine = inject(Engine);
  protected readonly copy = es.library;
  protected readonly connections = inject(ConnectionsStore);
  protected readonly connectionsCopy = es.connections;

  protected readonly hasSpace = computed(() => this.space.status()?.kind === 'space');

  protected readonly folder = computed(() => {
    const status = this.space.status();
    return status?.kind === 'space' ? status.folder : '';
  });

  protected readonly works = computed(() => {
    const status = this.space.status();
    return status?.kind === 'space' ? status.works : [];
  });

  protected open(id: string): void {
    void this.work.openWork(id);
  }

  protected openSettings(): void {
    void this.engine.openSettings();
  }

  protected delivery(date: string): string {
    return longPlanned(date);
  }
}
