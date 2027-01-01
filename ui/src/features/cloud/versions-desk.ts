import { Injectable, computed, effect, inject, signal, untracked } from '@angular/core';
import { es } from '../../copy/es';
import type { VersionChoice, VersionScreen } from '../../editor/two-versions-marks';
import type { CloudAnswer, CloudQuestion, BranchNode } from '../../engine/bindings';
import { Engine } from '../../engine/engine.service';
import { partName } from '../../rules/notebook/notebook-lines';
import { answeredOf, answeredWords, asksAgain, keepsBoth, versionPlaces } from '../../rules/writing/two-versions';
import { AuthorPages } from '../../state/shell/author-pages';
import { CloudStore } from '../../state/cloud/cloud.store';
import { EditorBridge } from '../../state/writing/editor-bridge';
import { RootStore } from '../../state/roots/root.store';
import { WorkStore } from '../../state/writing/work.store';
import { VersionsStore } from '../../state/writing/versions.store';
import { TreeStore } from '../../state/writing/tree.store';
import { EditorSessionStore } from '../../state/writing/editor-session.store';
import { OpenWorkStore } from '../../state/tree/open-work.store';
import { type Notice, Notices } from '../../state/base/notices.store';

/** A part she eliminated, and whether it was the one in the editor. */
interface Gone {
  readonly workId: string;
  readonly branchId: string;
  readonly open: boolean;
}

const ANSWERS: Readonly<Record<Exclude<VersionChoice, 'later'>, CloudAnswer>> = { first: 'mine', second: 'theirs', both: 'both' };

const keyOf = (question: CloudQuestion): string => `${question.workId ?? ''}/${question.branchId ?? ''}`;

const element = <K extends keyof HTMLElementTagNameMap>(tag: K): HTMLElementTagNameMap[K] => document.createElement(tag);

/** What she answered and what it took with it, in the words that tell it. */
type Kept = ReturnType<typeof answeredOf> & { readonly words: string; readonly gone: Gone | null };

/** What she does with a question of the copy on the Mac: seeing the two versions where they are, answering and taking it back. */
@Injectable({ providedIn: 'root' })
export class VersionsDesk {
  private readonly cloud = inject(CloudStore);
  private readonly work = inject(WorkStore);
  private readonly history = inject(VersionsStore);
  private readonly tree = inject(TreeStore);
  private readonly session = inject(EditorSessionStore);
  private readonly openWork = inject(OpenWorkStore);
  private readonly roots = inject(RootStore);
  private readonly bridge = inject(EditorBridge);
  private readonly pages = inject(AuthorPages);
  private readonly engine = inject(Engine);
  private readonly copy = es.cloud.question;
  /** The question whose two versions she is looking at. */
  readonly opened = signal<string | null>(null);
  /** Those whose passages the text does not hold as told: their card keeps every answer. */
  readonly unplaced = signal<ReadonlySet<string>>(new Set());
  private readonly notices = inject(Notices);
  /** Her last answer and the notice that offers to take it back. */
  private readonly said = signal<{ readonly kept: Kept; readonly notice: Notice } | null>(null);
  /** The question whose last answer could not be given. */
  readonly refused = signal<string | null>(null);
  /** An answer, «Deshacer» and «Ver diferencias» go one after another: the next one starts from what the last one left. */
  private turn: Promise<unknown> = Promise.resolve();
  /** The boxes on screen: the question they are of. */
  private drawn: string | null = null;
  private readonly elsewhere = signal<ReadonlyMap<string, { readonly name: string; readonly node: BranchNode }>>(new Map());

  /** The part of each question as the app names it elsewhere, «8 (III)». */
  readonly names = computed((): ReadonlyMap<string, string> => {
    const work = this.openWork.work();
    const here = work ? work.nodes.map((node) => [`${work.id}/${node.id}`, partName(node, work.nodes)] as const) : [];
    const there = [...this.elsewhere()].map(([key, part]) => [key, part.name] as const);
    return new Map([...there, ...here]);
  });

  constructor() {
    effect(() => {
      const questions = this.cloud.status().questions;
      untracked(() => void this.nameElsewhere(questions));
    });
    effect(() => {
      const said = this.said();
      if (said && asksAgain(said.kept, this.cloud.status().questions)) untracked(() => this.notices.drop(said.notice));
    });
  }

  named(question: CloudQuestion): CloudQuestion {
    const name = this.names().get(keyOf(question));
    return name ? { ...question, title: name } : question;
  }

  private async nameElsewhere(questions: readonly CloudQuestion[]): Promise<void> {
    const open = this.openWork.id();
    const works = new Set(questions.flatMap((question) => (question.workId && question.workId !== open ? [question.workId] : [])));
    for (const id of works) {
      const tree = await this.engine.treeOnDisk(id).catch(() => null);
      if (!tree) continue;
      const found = tree.nodes.map((node) => [`${id}/${node.id}`, { name: partName(node, tree.nodes), node }] as const);
      this.elsewhere.update((names) => new Map([...names, ...found]));
    }
  }

  /** The part of a question, as its tree has it. */
  private partOf(question: CloudQuestion): BranchNode | undefined {
    const work = this.openWork.work();
    const here = work?.id === question.workId ? work?.nodes.find((node) => node.id === question.branchId) : undefined;
    return here ?? this.elsewhere().get(keyOf(question))?.node;
  }

  /** Whether the two versions of this question can be drawn in its text. */
  placed(question: CloudQuestion): boolean {
    return question.places.length > 0 && !this.unplaced().has(question.id);
  }

  private inTurn(act: () => Promise<void>): Promise<void> {
    const mine = this.turn.then(act);
    this.turn = mine.catch(() => undefined);
    return mine;
  }

  /** «Ver diferencias»: to the part, with what she typed saved, so that the places are those of the file. */
  open(question: CloudQuestion): Promise<void> {
    return this.inTurn(() => this.show(question));
  }

  private async show(question: CloudQuestion): Promise<void> {
    const { id, workId, branchId } = question;
    if (workId === null || branchId === null || !await this.pages.closeAll()) return;
    if (!await this.work.reach(workId)) return;
    if (this.session.current()?.id !== branchId || this.roots.active()) await this.work.openBranch(branchId);
    if (!await this.session.flushPending()) return;
    await this.cloud.refresh();
    this.cloud.bringBack(keyOf(question));
    this.opened.set(id);
  }

  /** Whether the question's part is the one in the editor. */
  private here(question: CloudQuestion): boolean {
    return this.openWork.id() === question.workId && this.session.loaded()?.view.id === question.branchId;
  }

  /** Puts the boxes over the open text, or takes them away, as things are now. */
  draw(): void {
    const id = this.opened();
    const question = this.cloud.status().questions.find((one) => one.id === id);
    const here = question !== undefined && this.here(question);
    const editor = this.bridge.editor;
    if (!editor) return;
    untracked(() => {
      if (this.drawn !== null && (!here || this.drawn !== id)) {
        editor.hideVersions();
        this.drawn = null;
      }
      if (!question || !here || editor.versionsShown()) return;
      if (editor.showVersions(versionPlaces(question, 'Mac', this.cloud.now()), this.screen(question))) this.drawn = question.id;
      else this.unplaced.update((ids) => new Set([...ids, question.id]));
    });
  }

  private screen(question: CloudQuestion): VersionScreen {
    return {
      pick: this.copy.pick,
      both: keepsBoth(question) ? this.copy.keepBothInText : null,
      later: this.copy.later,
      button: (label, quiet, press) => {
        const button = element('ki-button' as 'span');
        button.setAttribute('variant', quiet ? 'quaternary' : 'secondary');
        button.setAttribute('size', 'sm');
        button.textContent = label;
        button.addEventListener('click', press);
        return button;
      },
      icon: (name) => {
        const icon = element('ki-icon' as 'span');
        icon.setAttribute('name', name);
        icon.setAttribute('aria-hidden', 'true');
        return icon;
      },
      choose: (choice) => void (choice === 'later' ? this.putOff(question.id) : this.answer(question, ANSWERS[choice])),
    };
  }

  putOff(id: string): void {
    this.cloud.putOff(id);
    this.opened.set(null);
  }

  /** What goes with an answer that eliminates: a part of the work on screen, or nothing to move. */
  private goneBy({ workId, branchId }: CloudQuestion): Gone | null {
    if (workId === null || branchId === null || this.openWork.id() !== workId) return null;
    return { workId, branchId, open: this.session.loaded()?.view.id === branchId };
  }

  /** The part leaves the tree and the editor, and «Borrados» lists it, as after any deletion. */
  private async leave({ branchId }: Gone): Promise<void> {
    await this.tree.leaveMissing(branchId);
    await this.history.refreshDeleted();
  }

  private async comeBack({ workId, branchId, open }: Gone): Promise<void> {
    if (this.openWork.id() !== workId) return;
    await this.openWork.readTree();
    await this.history.refreshDeleted();
    if (open) await this.work.openBranch(branchId);
  }

  answer(question: CloudQuestion, answer: CloudAnswer): Promise<void> {
    return this.inTurn(() => this.give(question, answer));
  }

  /** What she typed is saved first, so that the answer is written over all of it. */
  private async give(question: CloudQuestion, answer: CloudAnswer): Promise<void> {
    this.refused.set(null);
    if (!this.cloud.status().questions.some((one) => one.id === question.id)) return;
    if (!await this.session.flushPending()) return this.refused.set(question.id);
    // Read before answering: a part she eliminates is in no tree afterwards.
    const words = answeredWords(question, answer, this.partOf(question));
    const answered = answeredOf(question, this.cloud.status().questions);
    this.opened.set(null);
    const gone = answer === 'remove' ? this.goneBy(question) : null;
    await this.cloud.answer(question.id, answer);
    if (this.cloud.failed()) return this.refused.set(question.id);
    if (words !== null) this.tell({ ...answered, words, gone });
    if (gone) await this.leave(gone);
  }

  private tell(kept: Kept): void {
    const action = { label: this.copy.undo, run: () => void this.inTurn(() => this.takeBack(kept)) };
    const notice = this.notices.say({ text: kept.words, icon: kept.words === this.copy.failed ? 'info' : 'check', action });
    this.said.set({ kept, notice });
  }

  /** «Deshacer»: the text and the question are back, and the two versions with them. */
  private async takeBack(kept: Kept): Promise<void> {
    const saved = await this.session.flushPending();
    if (saved) await this.cloud.undo(kept.id);
    // It stays on offer: «Deshacer» is how she tries again.
    if (!saved || this.cloud.failed()) return this.tell({ ...kept, words: this.copy.failed });
    if (kept.gone) await this.comeBack(kept.gone);
    const question = this.cloud.status().questions.find((one) => one.id === kept.id);
    if (question && this.placed(question)) await this.show(question);
  }
}
