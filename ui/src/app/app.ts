import { ChangeDetectionStrategy, Component, computed, inject, signal } from '@angular/core';
import { AuthorSpace } from '../features/author-space';
import { BringIn } from '../features/bring-in';
import { NewTree } from '../features/new-tree';
import { Connections } from '../features/connections';
import { ConnectionsStore } from '../state/connections.store';
import { Engine } from '../engine/engine.service';
import { MigrationStore } from '../state/migration.store';
import { Library } from '../features/library';
import { VoiceScreen } from '../features/voice';
import { VoiceStore } from '../state/voice.store';
import { NotASpace } from '../features/not-a-space';
import { Workspace } from '../features/workspace';
import { SpaceStore } from '../state/space.store';
import { WorkStore } from '../state/work.store';

type Screen = 'loading' | 'library' | 'notASpace' | 'voice' | 'workspace' | 'authorSpace' | 'newTree';

@Component({
  selector: 'vv-root',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [AuthorSpace, BringIn, Connections, Library, NewTree, NotASpace, VoiceScreen, Workspace],
  templateUrl: './app.html',
  styleUrl: './app.css',
})
export class App {
  private readonly space = inject(SpaceStore);
  private readonly work = inject(WorkStore);
  protected readonly connections = inject(ConnectionsStore);
  protected readonly migration = inject(MigrationStore);

  protected readonly newTree = signal<string | null>(null);
  private readonly voice = inject(VoiceStore);

  protected readonly screen = computed<Screen>(() => {
    if (this.work.work()) return this.voice.open() ? 'voice' : 'workspace';
    const status = this.space.status();
    if (status === null) return 'loading';
    if (status.kind === 'notASpace') return 'notASpace';
    if (status.kind === 'none') return 'authorSpace';
    if (this.voice.open()) return 'voice';
    return this.newTree() ? 'newTree' : 'library';
  });

  constructor() {
    // Another folder became the author space: whatever was open belongs to the one it left.
    void inject(Engine).onSpaceChanged(() => void this.work.closeWork()).catch(() => undefined);
    void this.space.load().then(() => {
      if (this.space.status()?.kind === 'none') this.connections.welcome();
    });
  }
}
