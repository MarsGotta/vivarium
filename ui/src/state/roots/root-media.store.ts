import { Injectable, inject, linkedSignal, signal } from '@angular/core';
import { es } from '../../copy/es';
import { mediaCopy, mediaRefusal } from '../../copy/media';
import type { RootMediaEdit, RootView } from '../../engine/bindings';
import { Engine } from '../../engine/engine.service';
import { EngineError } from '../../engine/error';
import { bytesOf } from '../../engine/media-bytes';
import { kindOfName } from '../../rules/roots/root-media';
import { OpenWorkStore } from '../tree/open-work.store';
import { RootCatalogueStore } from './root-catalogue.store';
import { RootStore } from './root.store';

/** The picture, the cover and the gallery of the open root: the files copied in beside it and the changes to them. */
@Injectable({ providedIn: 'root' })
export class RootMediaStore {
  private readonly engine = inject(Engine);
  private readonly openWork = inject(OpenWorkStore);
  private readonly listed = inject(RootCatalogueStore);
  private readonly roots = inject(RootStore);
  private readonly refused = linkedSignal<number, string | null>({ source: this.roots.departures, computation: () => null });
  /** Why a picture or a file was not added, in one calm line; none while all goes well. */
  readonly mediaNotice = this.refused.asReadonly();
  /** The writes to the media of a root, one after another: each reads the revision the one before left, so none is refused as an outside edit. */
  private mediaWrites: Promise<unknown> = Promise.resolve();
  private readonly waiting = signal(0);
  /** How many media writes are waiting or running: the gallery moves nothing by its places while one is, since its places are about to change. */
  readonly mediaPending = this.waiting.asReadonly();

  /** Waits for the media writes begun so far. */
  async mediaSettled(): Promise<void> {
    await this.mediaWrites;
  }

  /**
   * Changes the open root's picture, cover or gallery, over the text the author sees (what she wrote is saved first). The writes run in
   * turn, and the change is for the root it was begun on: if another root is open by the time it runs or answers, it is dropped.
   * `copied` says a file was already copied in beside the root, which the notice then says stays there.
   */
  editMedia(edit: RootMediaEdit, rootId?: string, copied = false): Promise<boolean> {
    const target = rootId ?? this.roots.view()?.summary.id;
    this.waiting.update((count) => count + 1);
    const run = this.mediaWrites.then(() => this.writeMedia(edit, target, copied)).finally(() => this.waiting.update((count) => count - 1));
    this.mediaWrites = run.catch(() => false);
    return run;
  }

  /** Takes a file the author dropped or chose as the root's picture (`picture`) or cover (`cover`). */
  async takeImage(file: File, as: 'picture' | 'cover'): Promise<void> {
    // A name Vivarium does not know goes to the engine, which says why (HEIC, a format it does not show); a sound or a film is not a picture.
    const kind = kindOfName(file.name);
    if (kind !== null && kind !== 'image') {
      this.refused.set(es.rootMedia.onlyImages);
      return;
    }
    const rootId = this.roots.view()?.summary.id;
    const link = await this.copyIn(file);
    if (link) await this.editMedia(as === 'picture' ? { kind: 'setPicture', file: link } : { kind: 'setCover', file: link }, rootId, true);
  }

  /** Adds each file the author dropped or chose to the end of the gallery, in the order they came. */
  async addToGallery(files: readonly File[]): Promise<void> {
    const rootId = this.roots.view()?.summary.id;
    for (const [index, file] of files.entries()) {
      const link = await this.copyIn(file);
      if (!link) return;
      if (!(await this.editMedia({ kind: 'addMedia', file: link, caption: '' }, rootId, true))) {
        if (index < files.length - 1) this.refused.update((line) => `${line ?? ''} ${es.rootMedia.restSkipped}`.trim());
        return;
      }
    }
  }

  /** Copies a file in beside the open root and returns its link, or says why it was not added. */
  private async copyIn(file: File): Promise<string | null> {
    const workId = this.listed.workId();
    const view = this.roots.view();
    if (!workId || !view) return null;
    try {
      return await this.engine.importMedia(workId, view.summary.id, file.name, await bytesOf(file));
    } catch (error) {
      this.refused.set((error instanceof EngineError && mediaRefusal(error.code)) || mediaCopy.media.failed);
      return null;
    }
  }

  /** The open root, once what she wrote is saved, when it is the one a change was begun on (or any, when none is named). */
  private async settledRoot(rootId?: string): Promise<RootView | null> {
    if (!this.roots.view() || this.openWork.held() || !(await this.roots.flush())) return null;
    const view = this.roots.view();
    // The author may have gone to another root while a file was being copied in: the change is for the root it was begun on.
    return view && (rootId === undefined || view.summary.id === rootId) ? view : null;
  }

  private async writeMedia(edit: RootMediaEdit, rootId: string | undefined, copied: boolean): Promise<boolean> {
    const workId = this.listed.workId();
    const view = workId ? await this.settledRoot(rootId) : null;
    if (!workId || !view) {
      // Never silent while the root is the one that is open: a file that was copied in stays in the folder, and she is told so.
      if (rootId === undefined || this.roots.view()?.summary.id === rootId) this.refused.set(copied ? es.rootMedia.failedAfterCopy : es.rootMedia.busy);
      return false;
    }
    try {
      const saved = await this.engine.editRootMedia(workId, view.summary.id, view.revision, edit);
      this.listed.put(saved.summary);
      return this.showMedia(saved);
    } catch (error) {
      return this.refuseMedia(view.summary.id, error, copied);
    }
  }

  /** A late answer never puts a root's view over the one that is open now. */
  private showMedia(saved: RootView): boolean {
    if (!this.roots.showSaved(saved)) return false;
    this.refused.set(null);
    return true;
  }

  private refuseMedia(rootId: string, error: unknown, copied: boolean): false {
    if (this.roots.view()?.summary.id !== rootId) return false;
    const conflict = error instanceof EngineError && error.code === 'externalEditConflict';
    this.refused.set(conflict ? es.rootMedia.conflict : copied ? es.rootMedia.failedAfterCopy : es.rootMedia.failed);
    return false;
  }
}
