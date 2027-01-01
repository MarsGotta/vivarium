import { Injectable, inject } from '@angular/core';
import type { RootSummary, SpeciesEdit, SpeciesLevel, SpeciesView, WorkView } from '../../engine/bindings';
import { EngineError } from '../../engine/error';
import { Engine } from '../../engine/engine.service';
import { becameOf } from '../../rules/tree/tree';
import { RootStore } from '../roots/root.store';
import { OpenWorkStore } from '../tree/open-work.store';
import { EditorSessionStore } from './editor-session.store';
import { ResumeStore } from './resume.store';

/**
 * What the engine writes in the open work besides the text she types: what is typed is saved first, and what is in front is then
 * shown as its file says, so that nothing it holds is written over the change.
 */
@Injectable({ providedIn: 'root' })
export class EngineWritesStore {
  private readonly engine = inject(Engine);
  private readonly roots = inject(RootStore);
  private readonly open = inject(OpenWorkStore);
  private readonly session = inject(EditorSessionStore);
  private readonly resume = inject(ResumeStore);

  /**
   * A page beside the text writes files of the work (Entregas): what the author typed is saved first, then the tree and what is
   * in front are read again. False when the editor could not settle, and nothing was written; a refusal of `write` is thrown.
   */
  async writeBeside(write: () => Promise<void>): Promise<boolean> {
    return this.session.settled(async () => {
      const work = this.open.work();
      await write();
      if (!work) return;
      await this.open.readAgain(work.id);
      await this.showAgain(work);
    });
  }

  /** After a change to the tree's settings: the species, the tree and the open text are read again. */
  private async retree(change: () => Promise<SpeciesView>): Promise<boolean> {
    return this.writeBeside(async () => {
      const species = await change();
      const work = this.open.work();
      if (work) this.open.hear(await this.engine.openWork(work.id), species);
    });
  }

  setSpecies(workId: string, edit: SpeciesEdit): Promise<boolean> {
    return this.retree(() => this.engine.setSpecies(workId, edit));
  }

  addLevel(workId: string, level: SpeciesLevel): Promise<boolean> {
    return this.retree(() => this.engine.addLevel(workId, level));
  }

  removeLevel(workId: string, levelId: string, noteTitle: string): Promise<boolean> {
    return this.retree(() => this.engine.removeLevel(workId, levelId, noteTitle));
  }

  undoLevel(workId: string): Promise<boolean> {
    return this.retree(() => this.engine.undoLevel(workId));
  }

  /**
   * Runs a change the engine writes into a part's saved file. The editor is settled first, whichever part it holds: a change to
   * one may write in another, as a block that moves does, or take it elsewhere. What is in front is then shown as it was saved,
   * so that nothing it holds is written over the change. Returns whether the change was made.
   */
  async changeSavedPart(branchId: string, change: () => Promise<void>): Promise<boolean> {
    const work = this.open.work();
    // Asked for while another change is on its way, it is made after it.
    if (!work || !await this.session.untilEditorFree()) return false;
    const opened = this.session.loaded()?.view.id === branchId;
    if (opened && this.session.reading()) return false;
    let done = false;
    let outside = false;
    await this.session.settled(async () => {
      try {
        await change();
        done = true;
        await this.showAgain(work);
      } catch (error) {
        outside = opened && error instanceof EngineError && error.code === 'externalEditConflict';
        if (!outside) throw error;
      }
    });
    if (outside) await this.session.foundChanged(work.id, branchId);
    return done;
  }

  /** Deletes a root. When it is the one on screen, the text comes back in its place. False when nothing was deleted. */
  async removeRoot(root: RootSummary): Promise<boolean> {
    return this.session.settled(async () => {
      this.resume.end();
      const shown = this.roots.view()?.summary.id === root.id;
      await this.roots.remove(root);
      const [work, open] = [this.open.work(), this.session.loaded()?.view.id];
      if (!shown || !work) return;
      // Its editor is made anew: the text is read again even when nothing changed in its file.
      const text = open === undefined ? null : await this.engine.openBranch(work.id, open).catch(() => null);
      if (text) this.session.show(text, true);
      else this.session.letGo();
      this.roots.leave();
    });
  }

  /** Moves a root to another group of the roots. False when the text could not be saved first. */
  moveRootToGroup(root: RootSummary, groupId: string): Promise<boolean> {
    return this.session.settled(async () => {
      this.resume.end();
      if (await this.roots.moveToGroup(root, groupId)) this.session.rootMoved();
    });
  }

  /**
   * Decides something the engine may write in `target`: a proposal of the chat, its «Deshacer» or a draft. When that is the open part
   * it is shown again, with the caret where it was and what she typed still to be undone. False when it was not decided.
   */
  async applyChatDecision(target: string | null, decide: () => Promise<void>): Promise<boolean> {
    return this.session.settled(async () => {
      const current = this.session.loaded();
      const work = this.open.work();
      await decide();
      if (target && work && current?.view.id === target) {
        this.session.show(await this.engine.openBranch(work.id, target), true);
      }
    });
  }

  /**
   * What is in front once Vivarium wrote in the work, `was` until then: the root on its page and the text, each as its file is now.
   * The engine kept the text open wherever the change took it, and says where that is: it stays in the editor, with her line in it,
   * and is left alone when nothing happened to it. One that is no longer in the tree gives its place to `next`, or to no text.
   */
  async showAgain(was: WorkView, next: string | null = null): Promise<void> {
    const madeAnew = await this.leaveUnreadRoot();
    const loaded = this.session.loaded();
    if (!loaded) return;
    const text = await this.engine.openText(was.id).catch(() => null);
    const became = becameOf(loaded, text, was.nodes, this.open.work()?.nodes ?? []);
    if (!text || became === 'gone') return this.giveWay(was.id, next);
    // What it offered to go on with is named as it was.
    if (became === 'elsewhere') this.resume.end();
    if (became !== 'same' || madeAnew) this.session.show(text, true);
  }

  /**
   * What stands behind a root once another device moved or deleted it, or another program took it: where the engine says it is now, or
   * `next` in its place, or no text. She may be typing in the root, so nothing is held, and a part she pressed meanwhile is left alone.
   */
  async followBehind(was: WorkView, next: string | null): Promise<void> {
    const loaded = this.session.loaded();
    if (!loaded || !await this.session.untilEditorFree()) return;
    const moved = await this.engine.openText(was.id).catch(() => null);
    const text = moved ?? (next === null ? null : await this.engine.peekBranch(was.id, next).catch(() => null));
    if (this.session.loaded() !== loaded) return;
    if (text) this.session.show(text, moved !== null);
    else this.session.letGo();
  }

  /** True when the root on the screen cannot be read any more: the text takes the centre, in an editor made anew. */
  private leaveUnreadRoot(): Promise<boolean> {
    return this.roots.followWork().then(() => false, () => {
      this.roots.leave();
      return true;
    });
  }

  /** The text in front is no longer in the tree: `next` takes its place, or no text does. */
  private async giveWay(work: string, next: string | null): Promise<void> {
    if (next === null) this.session.letGo();
    else this.session.show(await this.engine.openBranch(work, next));
  }
}
