import { ChangeDetectionStrategy, Component, afterRenderEffect, computed, inject, signal } from '@angular/core';
import { AuthorSpace, NewTree, Library, NotASpace } from '../features/library';
import { BookHost } from '../features/publishing';
import { BringInView } from '../features/bring-in';
import { Connections } from '../features/team';
import { dropSplash } from '../shared/splash';
import { NoticesHost } from '../features/base';
import { TextMenu } from '../features/language';
import { AddToRoot } from '../state/roots/add-to-root.store';
import { AppMenu } from '../state/shell/app-menu';
import { ChatStore } from '../state/team/chat.store';
import { TrayStore } from '../state/team/tray.store';
import { ConnectionsStore } from '../state/team/connections.store';
import { DictationStore } from '../state/language/dictation.store';
import { StandIn } from '../state/team/stand-in.store';
import type { ChangeSpaceAnswer } from '../engine/client/library';
import { Engine } from '../engine/engine.service';
import { MigrationStore } from '../state/bring-in/migration.store';
import { AuthorPages } from '../state/shell/author-pages';
import { CommentsStore } from '../state/review/comments.store';
import { AuthorPage, DictationPill, Workspace } from '../features/shell';
import { HeldForms } from '../state/library/held-forms';
import { SpaceStore } from '../state/library/space.store';
import { VersionsStore } from '../state/writing/versions.store';
import { TreeStore } from '../state/writing/tree.store';
import { VisitStore } from '../state/writing/visit.store';
import { AppClosing } from './app-closing';
import { WorkStore } from '../state/writing/work.store';
import { EditorSessionStore } from '../state/writing/editor-session.store';
import { OpenWorkStore } from '../state/tree/open-work.store';
import { OpeningWork } from './opening-work';
import { UnsavedDialog } from './unsaved-dialog';

type Screen = 'loading' | 'library' | 'notASpace' | 'voice' | 'workspace' | 'authorSpace' | 'newTree';

@Component({
  selector: 'vv-root',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [BookHost, AuthorSpace, BringInView, Connections, DictationPill, Library, NewTree, NotASpace, NoticesHost, OpeningWork, AuthorPage, TextMenu, UnsavedDialog, Workspace],
  templateUrl: './app.html',
  styleUrl: './app.css',
})
export class App {
  private readonly space = inject(SpaceStore);
  private readonly work = inject(WorkStore);
  private readonly visit = inject(VisitStore);
  private readonly closing = inject(AppClosing);
  private readonly openWork = inject(OpenWorkStore);
  private readonly session = inject(EditorSessionStore);
  private readonly chat = inject(ChatStore);
  private readonly tray = inject(TrayStore);
  private readonly dictation = inject(DictationStore);
  protected readonly connections = inject(ConnectionsStore);
  protected readonly migration = inject(MigrationStore);

  private readonly addToRoot = inject(AddToRoot);
  /** The tree the menu of the text acts on, if one is open. */
  protected readonly textMenuWork = computed(() => this.openWork.id() ?? null);

  protected readonly newTree = signal<string | null>(null);
  private readonly pages = inject(AuthorPages);

  protected readonly screen = computed<Screen>(() => {
    // With a work open the author's own pages stand in the centre of its workspace: the lateral and the bar stay.
    if (this.openWork.work()) return 'workspace';
    const status = this.space.status();
    if (status === null) return 'loading';
    if (status.kind === 'notASpace') return 'notASpace';
    if (status.kind === 'none') return 'authorSpace';
    if (this.pages.open()) return 'voice';
    return this.newTree() ? 'newTree' : 'library';
  });

  constructor() {
    // Starts the macOS menu bar's link with the screen.
    inject(AppMenu);
    // The cards of the comments, the versions and the tree follow the open text from the first one shown.
    inject(CommentsStore);
    inject(VersionsStore);
    inject(TreeStore);
    // Says when Claude does a task in the place of Codex.
    inject(StandIn);
    const engine = inject(Engine);
    const pages = this.pages;
    inject(HeldForms).holdForSettings();
    // The picture of the start stays over the empty screen until the first one is drawn (see index.html).
    afterRenderEffect(() => {
      if (this.screen() !== 'loading') dropSplash(document);
    });
    // Ajustes › Espacio de autoría asks this window, which has what is open, to go to another space.
    void engine.onChangeSpaceRequest((folder) => void this.changeSpaceFor(engine, pages, folder)).catch(() => undefined);
    // Only this window has her text, so only it answers when the app is asked to close: first with the words she is dictating.
    void engine.onCloseRequested(() => void this.dictation.settle().then(() => this.closing.close())).catch(() => undefined);
    // A finding of Salud, in the Settings window, asks this window to open a place or a root: its work first, when it is not open.
    void engine.onOpenPlaceRequest(({ workId, kind, id }) => void this.work.openRequested(workId, { place: { kind, id } })).catch(() => undefined);
    // Ajustes › Memoria del equipo asks this window, which has the open work, to prepare the team there.
    void engine.onPrepareTeamRequest(() => void this.prepareTeamFor(engine)).catch(() => undefined);
    // Ajustes asks this window for the page of the copy and for Tu voz.
    void engine.onOpenCloudPage(() => void this.showForSettings(engine, () => pages.showCloud())).catch(() => undefined);
    void engine.onOpenVoicePage(() => void this.showForSettings(engine, () => pages.showVoice())).catch(() => undefined);
    void this.space.load().then(() => {
      if (this.space.status()?.kind === 'none') this.connections.welcome();
    });
  }

  /** «Crear una raíz» with a word the dictionary does not have. */
  protected createRoot(name: string): void {
    void this.addToRoot.create({ name });
  }

  /** Goes to the author space Settings asks for and tells it how it went: whatever was open belongs to the one it left. */
  private async changeSpaceFor(engine: Engine, pages: AuthorPages, folder: string): Promise<void> {
    await this.dictation.settle();
    const answer = await this.visit.changeSpace(folder).catch((): ChangeSpaceAnswer => 'failed');
    if (answer === 'changed') {
      pages.dropAll();
      // What she typed in it stays held under the space it was for.
      this.newTree.set(null);
    }
    await engine.answerChangeSpace(answer).catch(() => undefined);
  }

  /** Shows a page Ajustes asked for, with what she typed saved first; the window comes to the front either way, to say why not. */
  private async showForSettings(engine: Engine, show: () => Promise<boolean>): Promise<void> {
    if (await this.session.flushPending()) await show();
    await engine.showMainWindow();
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
