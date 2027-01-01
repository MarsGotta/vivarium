import { Injectable, inject } from '@angular/core';
import type { CopyReceipt, OutputsReceipt, PublicationChange, PublishReceipt } from '../../engine/bindings';
import { EngineError } from '../../engine/error';
import { Engine } from '../../engine/engine.service';
import { OpenWorkStore } from '../tree/open-work.store';
import { EditorBridge } from '../writing/editor-bridge';
import { EditorSessionStore, type Loaded } from '../writing/editor-session.store';

/** What the author does to publish the open part: its date, its state, the copy and the files that leave, and marking it published. */
@Injectable({ providedIn: 'root' })
export class PublicationStore {
  private readonly engine = inject(Engine);
  private readonly open = inject(OpenWorkStore);
  private readonly session = inject(EditorSessionStore);
  private readonly bridge = inject(EditorBridge);

  /** Flushes typing through the usual save path before asking the engine to read the saved file. */
  async copyForPublishing(workId: string, branchId: string): Promise<CopyReceipt | 'outside' | 'failed'> {
    const loaded = this.session.loadedBranch(workId, branchId);
    if (!loaded?.view.publishable) return 'failed';
    const settled = await this.session.settle();
    const current = this.session.loadedBranch(workId, branchId);
    if (!current) return 'failed';
    if (!settled) return this.session.waitsForHer() ? 'outside' : 'failed';
    if (loaded !== current) return 'outside';
    return this.engine.copyForPublishing(workId, branchId, loaded.revision).catch((error: unknown) =>
      error instanceof EngineError && error.code === 'externalEditConflict' ? 'outside' : 'failed');
  }

  /** Sets or clears the planned date. */
  async setPlanned(planned: string | null): Promise<boolean> {
    if (!this.session.loaded()?.view.publishable) return false;
    return await this.session.writeOnSaved(
      (workId, loaded) => this.engine.setBranchPlanned(workId, loaded.view.id, planned, loaded.revision),
      (receipt, loaded) => loaded.planned.set(receipt.planned),
    ) === 'done';
  }

  /**
   * Changes the part's publication state on the saved revision: draft, approved or scheduled for a day.
   * Approving locks the text; a part that goes back to a draft is writable again.
   */
  async setPublicationState(change: PublicationChange): Promise<boolean> {
    if (!this.session.loaded()?.view.publishable) return false;
    const result = await this.session.writeOnSaved((workId, loaded) => this.engine.setBranchState(workId, loaded.view.id, change, loaded.revision), (receipt, loaded) => {
      loaded.planned.set(receipt.planned);
      loaded.reopened.set(false);
      this.session.statusChosen(loaded.view, receipt.status, receipt.locked);
      this.open.datePlanned(loaded.view.id, receipt.planned);
    });
    return result === 'done';
  }

  /**
   * Writes the HTML and the PDF of the saved part to the outputs folder, asking for the folder first when
   * the author has not chosen one.
   */
  async saveOutputs(workId: string, branchId: string, ask: boolean): Promise<OutputsReceipt | 'cancelled' | 'outside' | 'inside' | 'failed'> {
    const loaded = this.session.loadedBranch(workId, branchId);
    if (!loaded?.view.publishable) return 'failed';
    const settled = await this.session.settle();
    if (this.session.loadedBranch(workId, branchId) !== loaded) return 'outside';
    if (!settled) return this.session.waitsForHer() ? 'outside' : 'failed';
    try {
      const chosen = ask ? await this.engine.chooseOutputsFolder(workId) : await this.engine.outputsFolder(workId);
      return chosen === null ? 'cancelled' : await this.engine.writeOutputs(workId, branchId, loaded.revision);
    } catch (error) {
      return outputsFailure(error);
    }
  }

  publishCurrent(workId: string, branchId: string): Promise<'published' | 'alreadyPublished' | 'outside' | 'failed'> {
    return this.session.whilePublishing(workId, branchId, () => this.confirmPublish(workId, branchId));
  }

  private async confirmPublish(workId: string, branchId: string): Promise<'published' | 'alreadyPublished' | 'failed'> {
    const loaded = this.session.loadedBranch(workId, branchId);
    const editor = this.bridge.editor;
    if (!loaded || !editor) return 'failed';
    const pending = this.session.pendingText();
    const review = pending ? editor.proposals.review() : null;
    const receipt = await this.engine.publishBranch(workId, branchId, { edits: pending?.edits ?? null, base: loaded.revision, review });
    if (this.session.loadedBranch(workId, branchId) !== loaded) return 'failed';
    this.showPublication(loaded, receipt);
    if (receipt.outcome === 'marked' && pending) this.session.textTaken(pending);
    return receipt.outcome === 'marked' ? 'published' : 'alreadyPublished';
  }

  private showPublication(loaded: Loaded, receipt: PublishReceipt): void {
    if (receipt.blocks) {
      this.session.show({ ...loaded.view, status: 'published', locked: true, blocks: receipt.blocks, comments: receipt.comments,
        revision: receipt.revision, readingMinutes: receipt.readingMinutes });
    } else {
      this.session.writtenOutsideSave(loaded.view.id, receipt.revision, receipt.readingMinutes);
      this.session.statusChosen(loaded.view, 'published', true);
    }
  }
}

/** What a refused write of the outputs means to the author. */
function outputsFailure(error: unknown): 'outside' | 'inside' | 'failed' {
  const code = error instanceof EngineError ? error.code : null;
  return code === 'externalEditConflict' ? 'outside' : code === 'invalid' ? 'inside' : 'failed';
}
