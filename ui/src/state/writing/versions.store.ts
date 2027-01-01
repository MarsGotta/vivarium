import { Injectable, computed, effect, inject, signal, untracked } from '@angular/core';
import type { DeletedFile, NamedOutcome, VersionInfo, VersionList } from '../../engine/bindings';
import { EngineError } from '../../engine/error';
import { Engine } from '../../engine/engine.service';
import { NOW, versionName, versionRows, type VersionRow } from '../../rules/writing/versions';
import { OpenWorkStore } from '../tree/open-work.store';
import { EditorSessionStore, type Reading } from './editor-session.store';
import { TreeStore } from './tree.store';

/** What the Versions tab lists for the open branch. */
export interface Versions {
  /** "Ahora", then each version that changed the open branch, newest first. */
  rows: VersionRow[];
  /** The versions as the engine lists them. */
  list: VersionInfo[];
  /** The moment the rows were worded for, in seconds since 1970. */
  now: number;
  /** The list could not be read. */
  failed: boolean;
  /** Some saved text is in no version: its branch was switched away from, or gone, before the pause. */
  leftOut: boolean;
}

const nowInSeconds = (): number => Math.floor(Date.now() / 1000);

/** What the version history holds of the open work: the versions of the text in front, and what was deleted. */
@Injectable({ providedIn: 'root' })
export class VersionsStore {
  private readonly engine = inject(Engine);
  private readonly open = inject(OpenWorkStore);
  private readonly session = inject(EditorSessionStore);
  private readonly tree = inject(TreeStore);
  private versionReads = 0;
  private deletedReads = 0;
  private readonly answer = signal<Versions | null>(null);
  /** What the engine lists for the open branch, or null when there is nothing to list. */
  readonly listed = this.answer.asReadonly();
  /** The row of the list that is chosen: "Ahora", or the version being read. */
  readonly selectedVersion = computed(() => this.session.reading()?.id ?? NOW);
  private readonly deletedFiles = signal<readonly DeletedFile[]>([]);
  /** The branches and roots the author deleted, newest first: the «Borrados» row at the foot of the tree lists them. */
  readonly deleted = this.deletedFiles.asReadonly();

  constructor() {
    this.session.standBeside({
      shown: (_view, same) => {
        if (!same) this.answer.set(null);
        void this.loadVersions();
      },
      written: () => void this.loadVersions(),
    });
    effect(() => {
      this.open.visits();
      untracked(() => void this.refreshDeleted());
    });
    this.engine.onVersionsChanged(() => {
      void this.loadVersions();
      void this.refreshDeleted();
    }).catch(() => undefined);
  }

  /** Reads what the version history can give back of the work: nothing when the space keeps no versions. */
  async refreshDeleted(): Promise<void> {
    const read = ++this.deletedReads;
    const work = this.open.work();
    const list = work ? await this.engine.deletedFiles(work.id).catch(() => []) : [];
    // Asked again meanwhile, an older answer says less than the one to come.
    if (read === this.deletedReads) this.deletedFiles.set(list);
  }

  /**
   * Brings a deleted branch or root back to the path it had. «taken» when something is there now: nothing
   * was written then. A root comes back to the roots' list too.
   */
  async recoverDeleted(id: string): Promise<'done' | 'taken' | 'failed'> {
    let refused = false;
    const done = await this.tree.edit(async (workId) => {
      try {
        return await this.engine.restoreDeleted(workId, id);
      } catch (error) {
        refused = error instanceof EngineError && error.code === 'folderTaken';
        throw error;
      }
    });
    await this.refreshDeleted();
    if (done) return 'done';
    return refused ? 'taken' : 'failed';
  }

  /** Saves what is typed, then records the open branch as a version with the author's name. */
  async saveNamedVersion(name: string): Promise<NamedOutcome | 'failed'> {
    const work = this.open.work();
    const view = this.session.current();
    if (!work || !view || this.session.reading()) return 'failed';
    let outcome: NamedOutcome | 'failed' = 'failed';
    await this.session.settled(async () => {
      outcome = await this.engine.saveNamedVersion(work.id, view.id, name).catch(() => 'failed' as const);
      if (outcome === 'saved') void this.loadVersions();
    }, 'keepTyping');
    return outcome;
  }

  /** The author chose a row of the versions: "Ahora" is the branch as it is now, to edit; any other is read in its place. */
  chooseVersion(id: string): void {
    if (this.session.editorBusy()) return;
    if (id === NOW) this.backToNow();
    else void this.readVersion(id);
  }

  /** The author goes back to the branch as it is now: the editor's text again, to edit. */
  backToNow(): void {
    if (!this.session.editorBusy()) this.session.stopReading();
  }

  /**
   * The author asked to recover the version being read, even while its text is still being read: the
   * engine reads the version's bytes itself, and a button that waited for the text would swallow a click
   * made the moment the text shows. What is typed and not saved yet is saved
   * first, so that it goes into a version before the file changes; the version's exact bytes are then
   * written to the file and recorded as a new version. When the file changed outside since it was
   * read, the question a save asks is asked instead, and nothing is written.
   */
  async recover(): Promise<void> {
    const work = this.open.work();
    const view = this.session.current();
    const reading = this.session.reading();
    if (!work || !view || !reading || reading.issue === 'unreadable') return;
    await this.session.settled(async () => {
      try {
        this.session.show(await this.engine.restoreVersion(work.id, view.id, reading.id));
      } catch (error) {
        this.refusedRecovery(error);
      }
    });
  }

  /** Reads a version of the open branch to show it in place of the editor. Nothing is written. */
  private async readVersion(id: string): Promise<void> {
    const work = this.open.work();
    const loaded = this.session.loaded();
    const listed = this.listed();
    const version = listed?.list.find((entry) => entry.id === id);
    if (!work || !loaded || !listed || !version) return;
    const request: Reading = { id, name: versionName(version, listed.now), blocks: null, issue: null };
    this.session.read(request);
    try {
      const text = await this.engine.versionText(work.id, loaded.view.id, id);
      this.session.updateReading((reading) => (reading === request && this.session.loaded() === loaded ? { ...reading, blocks: text.blocks } : reading));
    } catch {
      this.session.updateReading((reading) => (reading === request && this.session.loaded() === loaded ? { ...reading, issue: 'unreadable' } : reading));
    }
  }

  /** What became of a recovery the engine refused: the file is as it was. */
  private refusedRecovery(error: unknown): void {
    if (error instanceof EngineError && error.code === 'externalEditConflict') {
      this.session.stopReading();
      this.session.askWhichToKeep();
      return;
    }
    this.session.updateReading((reading) => (reading ? { ...reading, issue: 'notRestored' } : reading));
  }

  /** Reads again the versions of the open branch: the engine is the only one that knows them. */
  private async loadVersions(): Promise<void> {
    const read = ++this.versionReads;
    const work = this.open.work();
    const view = this.session.current();
    if (!work || !view || !work.keepsVersions) {
      this.answer.set(null);
      return;
    }
    const loaded = await this.engine
      .branchVersions(work.id, view.id)
      .then(async (list) => ({ list, now: await this.engine.clockNow().catch(() => nowInSeconds()) }))
      .catch((): null => null);
    if (read !== this.versionReads) return;
    this.answer.set(this.worded(loaded));
  }

  /** The rows of a list that was read, or the same list saying it could not be read. */
  private worded(loaded: { list: VersionList; now: number } | null): Versions {
    if (!loaded) return { rows: [], list: [], now: nowInSeconds(), failed: true, leftOut: false };
    const { list, now } = loaded;
    return { rows: versionRows(list.versions, list.modifiedAt, now), list: list.versions, now, failed: false, leftOut: list.leftOut };
  }
}
