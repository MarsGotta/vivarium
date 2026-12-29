import { ChangeDetectionStrategy, Component, afterRenderEffect, computed, inject, signal } from '@angular/core';
import { AuthorSpace } from '../features/author-space';
import { BookHost } from '../features/book';
import { BringIn } from '../features/bring-in';
import { NewTree } from '../features/new-tree';
import { Connections } from '../features/connections';
import { dropSplash } from '../shared/splash';
import { Toast } from '../shared/toast';
import { TextMenu } from '../shared/text-menu';
import { AddToRoot } from '../state/add-to-root.store';
import { AppMenu } from '../state/app-menu';
import { ChatStore } from '../state/chat.store';
import { TrayStore } from '../state/tray.store';
import { ConnectionsStore } from '../state/connections.store';
import { StandIn } from '../state/stand-in.store';
import { Engine } from '../engine/engine.service';
import { MigrationStore } from '../state/migration.store';
import { Library } from '../features/library';
import { AuthorPages } from '../state/author-pages';
import { CloudStore } from '../state/cloud.store';
import { PracticeStore } from '../state/practice.store';
import { RulesStore } from '../state/rules.store';
import { VoiceStore } from '../state/voice.store';
import { NotASpace } from '../features/not-a-space';
import { AuthorPage, Workspace } from '../features/workspace';
import { HeldForms } from '../state/held-forms';
import { SpaceStore } from '../state/space.store';
import { WorkStore } from '../state/work.store';
import { OpeningWork } from './opening-work';
import { UnsavedDialog } from './unsaved-dialog';

type Screen = 'loading' | 'library' | 'notASpace' | 'voice' | 'workspace' | 'authorSpace' | 'newTree';

@Component({
  selector: 'vv-root',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [BookHost, AuthorSpace, BringIn, Connections, Library, NewTree, NotASpace, OpeningWork, AuthorPage, TextMenu, Toast, UnsavedDialog, Workspace],
  templateUrl: './app.html',
  styleUrl: './app.css',
})
export class App {
  private readonly space = inject(SpaceStore);
  /** Starts the macOS menu bar's link with the screen. */
  private readonly menu = inject(AppMenu);
  private readonly work = inject(WorkStore);
  private readonly chat = inject(ChatStore);
  private readonly tray = inject(TrayStore);
  protected readonly connections = inject(ConnectionsStore);
  protected readonly migration = inject(MigrationStore);
  protected readonly standIn = inject(StandIn);

  private readonly addToRoot = inject(AddToRoot);
  /** The tree the menu of the text acts on, if one is open. */
  protected readonly openWork = computed(() => this.work.work()?.id ?? null);

  protected readonly newTree = signal<string | null>(null);
  private readonly voice = inject(VoiceStore);
  private readonly practice = inject(PracticeStore);
  private readonly rules = inject(RulesStore);
  private readonly cloud = inject(CloudStore);

  protected readonly screen = computed<Screen>(() => {
    // With a work open the author's own pages stand in the centre of its workspace: the lateral and the bar stay.
    if (this.work.work()) return 'workspace';
    const status = this.space.status();
    if (status === null) return 'loading';
    if (status.kind === 'notASpace') return 'notASpace';
    if (status.kind === 'none') return 'authorSpace';
    if (this.authorPageOpen()) return 'voice';
    return this.newTree() ? 'newTree' : 'library';
  });

  /** Whether one of the author's own pages (voice, practice, preferences, caps) takes the window. */
  private authorPageOpen(): boolean {
    return this.voice.open() || this.practice.open() || this.rules.open() || this.cloud.open();
  }

  constructor() {
    // Another folder became the author space: whatever was open belongs to the one it left.
    const engine = inject(Engine);
    const pages = inject(AuthorPages);
    inject(HeldForms).holdForSettings();
    // The picture of the start stays over the empty screen until the first one is drawn (see index.html).
    afterRenderEffect(() => {
      if (this.screen() !== 'loading') dropSplash(document);
    });
    void engine.onSpaceChanged(() => {
      pages.dropAll();
      void this.work.closeWork();
      if (Date.now() < this.cloud.keepOpenUntil) void pages.showCloud();
    }).catch(() => undefined);
    // A finding of Salud, in the Settings window, asks this window to open a place or a root: its work first, when it is not open.
    void engine.onOpenPlaceRequest(({ workId, kind, id }) => void this.work.openRequested(workId, { place: { kind, id } })).catch(() => undefined);
    void engine.onOpenRootRequest(({ workId, rootId }) => void this.work.openRequested(workId, { rootId })).catch(() => undefined);
    // Ajustes › Memoria del equipo asks this window, which has the open work, to prepare the team there.
    void engine.onPrepareTeamRequest(() => void this.prepareTeamFor(engine)).catch(() => undefined);
    // Ajustes › Espacio de autoría asks this window for the page of the copy.
    void engine.onOpenCloudPage(() => void pages.showCloud().then(() => engine.showMainWindow())).catch(() => undefined);
    void this.space.load().then(() => {
      if (this.space.status()?.kind === 'none') this.connections.welcome();
    });
  }

  /** «Crear una raíz» with a word the dictionary does not have. */
  protected createRoot(name: string): void {
    void this.addToRoot.create({ name });
  }

  /** Prepares the team in the open work and tells Settings how it went; the window comes to the front only when it started. */
  private async prepareTeamFor(engine: Engine): Promise<void> {
    const answer = await this.chat.prepareTeamForSettings();
    if (answer === 'started') {
      this.tray.preparation.set('running');
      await engine.showMainWindow().catch(() => undefined);
    }
    await engine.answerPrepareTeam(answer).catch(() => undefined);
  }
}
