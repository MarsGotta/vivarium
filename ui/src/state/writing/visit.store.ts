import { Injectable, inject } from '@angular/core';
import type { BranchView, WorkView } from '../../engine/bindings';
import type { ChangeSpaceAnswer } from '../../engine/client/library';
import { Engine } from '../../engine/engine.service';
import { leaveField } from '../../rules/leave-field';
import { HeldForms } from '../library/held-forms';
import { SpaceStore } from '../library/space.store';
import { RootMediaStore } from '../roots/root-media.store';
import { RootStore } from '../roots/root.store';
import { Notices } from '../base/notices.store';
import { OpenWorkStore } from '../tree/open-work.store';
import { PracticeStore } from '../voice/practice.store';
import { VoiceStore } from '../voice/voice.store';
import { EditorSessionStore } from './editor-session.store';
import { ResumeStore, type Resuming } from './resume.store';

/** The visit to a work: opening it, closing it and leaving for another author space, with what is saved before she goes. */
@Injectable({ providedIn: 'root' })
export class VisitStore {
  private readonly engine = inject(Engine);
  private readonly roots = inject(RootStore);
  private readonly media = inject(RootMediaStore);
  private readonly space = inject(SpaceStore);
  private readonly open = inject(OpenWorkStore);
  private readonly session = inject(EditorSessionStore);
  private readonly resume = inject(ResumeStore);
  private readonly practice = inject(PracticeStore);
  private readonly forms = inject(HeldForms);
  private readonly voice = inject(VoiceStore);
  private readonly notices = inject(Notices);

  /** Opens the latest library selection, with the text she was at in front of it. */
  openWork(id: string): Promise<void> {
    return this.open.open(id, (wanted) => this.session.settled(async () => {
      const work = await this.engine.openWork(id);
      const [resume, now, species] = await Promise.all([this.engine.resume(id), this.engine.clockNow(), this.open.speciesOf(id)]);
      if (!wanted()) return;
      // The work opens whatever happens to the text she was at: the others are there to open.
      const view = resume.follow ? await this.engine.openBranch(id, resume.follow.branchId).catch(() => null) : null;
      if (!wanted()) return;
      this.open.hear(work, species);
      this.showWork(work, view, { ...resume, now });
    }));
  }

  private showWork(work: WorkView, view: BranchView | null, resume: Resuming): void {
    this.open.show(work);
    this.notices.follow(work.id);
    this.roots.setWork(work.id);
    this.session.close();
    if (view) this.session.show(view);
    this.resume.begin(resume);
  }

  /** Saves what is unsaved, closes the work in the engine and goes back to the library. */
  async closeWork(): Promise<void> {
    await this.open.opened();
    await this.session.settled(async () => {
      await this.open.close();
      this.letWorkGo();
    });
  }

  /** No work stays open: the library takes its place. */
  private letWorkGo(): void {
    this.open.forget();
    this.notices.follow(null);
    this.roots.setWork(null);
    this.session.clear();
    this.resume.end();
  }

  /**
   * Goes to the author space at `folder` once everything she wrote in this one is saved, and lets go of the work that was open. When
   * something could not be saved, or the folder is not a space, everything stays as it was.
   */
  async changeSpace(folder: string): Promise<ChangeSpaceAnswer> {
    let answer: ChangeSpaceAnswer = 'unsaved';
    await this.leaving(async () => {
      const status = await this.engine.changeSpace(folder);
      answer = status.kind === 'notASpace' ? 'notASpace' : 'changed';
      if (status.kind === 'notASpace') return;
      this.space.apply(status);
      this.letWorkGo();
    });
    return answer;
  }

  /**
   * Runs `move`, which takes the author space to another folder, once everything she wrote is saved. The engine lets go of the work to
   * move it, so what she had open is opened again in its place, moved or not. False when something could not be saved: nothing moves.
   */
  async moveSpace(move: () => Promise<void>): Promise<boolean> {
    let ran = false;
    await this.leaving(async () => {
      ran = true;
      this.open.withdraw();
      try {
        await move();
      } finally {
        await this.forms.followSpace();
        await this.openAgain().catch(() => this.letWorkGo());
      }
    });
    return ran;
  }

  /** The work she has in front, its text and its root are opened again in the engine and shown as their files are now. */
  private async openAgain(): Promise<void> {
    const work = this.open.work();
    if (!work) return;
    const text = this.session.loaded()?.view.id;
    const root = this.roots.view()?.summary.id;
    await this.open.readAgain(work.id);
    if (text) this.session.show(await this.engine.openBranch(work.id, text), true);
    if (root) await this.roots.takeFile(work.id, root);
    await this.open.serve(work.id);
  }

  /** Runs `action`, which takes her out of the author space, once everything she wrote is saved; not at all when something could not be. */
  private async leaving(action: () => Promise<void>): Promise<void> {
    if (await this.settleAround()) await this.session.settled(action);
  }

  /** Ends what is saved apart from the open text: a picture, the voice and the guide. False when the guide could not be saved. */
  async settleAround(): Promise<boolean> {
    leaveField();
    await this.open.opened();
    await this.session.transitionDone();
    await this.media.mediaSettled();
    const guide = await this.practice.settle();
    await this.voice.settle();
    return guide;
  }
}
