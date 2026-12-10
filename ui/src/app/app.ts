import { ChangeDetectionStrategy, Component, computed, inject } from '@angular/core';
import { Connections } from '../features/connections';
import { ConnectionsStore } from '../state/connections.store';
import { Library } from '../features/library';
import { NotASpace } from '../features/not-a-space';
import { Workspace } from '../features/workspace';
import { SpaceStore } from '../state/space.store';
import { WorkStore } from '../state/work.store';

type Screen = 'loading' | 'library' | 'notASpace' | 'workspace';

@Component({
  selector: 'vv-root',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [Connections, Library, NotASpace, Workspace],
  templateUrl: './app.html',
  styleUrl: './app.css',
})
export class App {
  private readonly space = inject(SpaceStore);
  private readonly work = inject(WorkStore);
  protected readonly connections = inject(ConnectionsStore);

  protected readonly screen = computed<Screen>(() => {
    if (this.work.work()) return 'workspace';
    const status = this.space.status();
    if (status === null) return 'loading';
    return status.kind === 'notASpace' ? 'notASpace' : 'library';
  });

  constructor() {
    void this.space.load().then(() => {
      if (this.space.status()?.kind === 'none') this.connections.welcome();
    });
  }
}
