import { ChangeDetectionStrategy, Component, computed, inject } from '@angular/core';
import { KiBadge, KiButton, KiCard } from '@kimen/angular';
import { es } from '../../copy/es';
import { ConnectionsStore } from '../../state/connections.store';
import { SpaceStore } from '../../state/space.store';
import { WorkStore } from '../../state/work.store';

/** The author space and its works, as the library draws them: only what works today. */
@Component({
  selector: 'vv-library',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiBadge, KiButton, KiCard],
  templateUrl: './library.html',
  styleUrl: './library.css',
})
export class Library {
  private readonly space = inject(SpaceStore);
  private readonly work = inject(WorkStore);
  protected readonly copy = es.library;
  protected readonly connections = inject(ConnectionsStore);
  protected readonly connectionsCopy = es.connections;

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
}
