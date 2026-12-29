import { Injectable, computed, effect, inject, signal, untracked } from '@angular/core';
import { es } from '../../copy/es';
import type { VersionChoice, VersionScreen } from '../../editor/two-versions-marks';
import type { CloudAnswer, CloudQuestion, BranchNode } from '../../engine/bindings';
import { Engine } from '../../engine/engine.service';
import { partName } from '../../rules/notebook-lines';
import { answeredOf, answeredWords, asksAgain, keepsBoth, versionPlaces } from '../../rules/two-versions';
import { AuthorPages } from '../../state/author-pages';
import { CloudStore } from '../../state/cloud.store';
import { EditorBridge } from '../../state/editor-bridge';
import { WorkStore } from '../../state/work.store';

/** A part she eliminated, and whether it was the one in the editor. */
interface Gone {
  readonly workId: string;
  readonly branchId: string;
  readonly open: boolean;
}

/** How long «Deshacer» waits on the notice of an answer. */
const NOTICE_MS = 8000;
const ANSWERS: Readonly<Record<Exclude<VersionChoice, 'later'>, CloudAnswer>> = { first: 'mine', second: 'theirs', both: 'both' };

const keyOf = (question: CloudQuestion): string => `${question.workId ?? ''}/${question.branchId ?? ''}`;

const element = <K extends keyof HTMLElementTagNameMap>(tag: K): HTMLElementTagNameMap[K] => document.createElement(tag);

/** What she does with a question of the copy on the Mac: seeing the two versions where they are, answering and taking it back. */
@Injectable({ providedIn: 'root' })
export class VersionsDesk {
  private readonly cloud = inject(CloudStore);
  private readonly work = inject(WorkStore);
  private readonly bridge = inject(EditorBridge);
  private readonly pages = inject(AuthorPages);
  private readonly engine = inject(Engine);
  private readonly copy = es.cloud.question;
  /** The question whose two versions she is looking at. */
  readonly opened = signal<string | null>(null);
  /** Those whose passages the text does not hold as told: their card keeps every answer. */
  readonly unplaced = signal<ReadonlySet<string>>(new Set());
  /** The notice of her last answer, while it can be taken back. */
  readonly kept = signal<(ReturnType<typeof answeredOf> & { readonly words: string; readonly gone: Gone | null }) | null>(null);
  /** The question whose last answer could not be given. */
  readonly refused = signal<string | null>(null);
  /** An answer, «Deshacer» and «Ver diferencias» go one after another: the next one starts from what the last one left. */
  private turn: Promise<unknown> = Promise.resolve();
  private noticeTimer: ReturnType<typeof setTimeout> | null = null;
  /** The boxes on screen: the question they are of. */
  private drawn: string | null = null;
  private readonly elsewhere = signal<ReadonlyMap<string, { readonly name: string; readonly node: BranchNode }>>(new Map());

  /** The part of each question as the app names it elsewhere, «8 (III)». */
  readonly names = computed((): ReadonlyMap<string, string> => {
    const work = this.work.work();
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
      const kept = this.kept();
      if (kept && asksAgain(kept, this.cloud.status().questions)) untracked(() => this.tell(null));
    });
  }

  named(question: CloudQuestion): CloudQuestion {
    const name = this.names().get(keyOf(question));
    return name ? { ...question, title: name } : question;
  }

  private async nameElsewhere(questions: readonly CloudQuestion[]): Promise<void> {
    const open = this.work.work()?.id;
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
    const work = this.work.work();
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
    if (this.work.current()?.id !== branchId || this.work.roots.active()) await this.work.openBranch(branchId);
    if (!await this.work.flushPending()) return;
    await this.cloud.refresh();
    this.cloud.bringBack(keyOf(question));
    this.opened.set(id);
  }

  /** Whether the question's part is the one in the editor. */
  private here(question: CloudQuestion): boolean {
    return this.work.work()?.id === question.workId && this.work.loaded()?.view.id === question.branchId;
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
    if (workId === null || branchId === null || this.work.work()?.id !== workId) return null;
    return { workId, branchId, open: this.work.loaded()?.view.id === branchId };
  }

  /** The part leaves the tree and the editor, and «Borrados» lists it, as after any deletion. */
  private async leave({ branchId }: Gone): Promise<void> {
    await this.work.leaveMissing(branchId);
    await this.work.refreshDeleted();
  }

  private async comeBack({ workId, branchId, open }: Gone): Promise<void> {
    if (this.work.work()?.id !== workId) return;
    await this.work.readTree();
    await this.work.refreshDeleted();
    if (open) await this.work.openBranch(branchId);
  }

  answer(question: CloudQuestion, answer: CloudAnswer): Promise<void> {
    return this.inTurn(() => this.give(question, answer));
  }

  /** What she typed is saved first, so that the answer is written over all of it. */
  private async give(question: CloudQuestion, answer: CloudAnswer): Promise<void> {
    this.refused.set(null);
    if (!this.cloud.status().questions.some((one) => one.id === question.id)) return;
    if (!await this.work.flushPending()) return this.refused.set(question.id);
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

  private tell(kept: ReturnType<VersionsDesk['kept']>): void {
    this.kept.set(kept);
    if (this.noticeTimer) clearTimeout(this.noticeTimer);
    if (kept) this.noticeTimer = setTimeout(() => this.kept.set(null), NOTICE_MS);
  }

  /** «Deshacer»: the text and the question are back, and the two versions with them. */
  undo(): Promise<void> {
    const kept = this.kept();
    if (!kept) return Promise.resolve();
    // Gone at once: a second press has nothing to act on.
    this.tell(null);
    return this.inTurn(() => this.takeBack(kept));
  }

  private async takeBack(kept: NonNullable<ReturnType<VersionsDesk['kept']>>): Promise<void> {
    const saved = await this.work.flushPending();
    if (saved) await this.cloud.undo(kept.id);
    // It stays on offer: «Deshacer» is how she tries again.
    if (!saved || this.cloud.failed()) return this.tell({ ...kept, words: this.copy.failed });
    if (kept.gone) await this.comeBack(kept.gone);
    const question = this.cloud.status().questions.find((one) => one.id === kept.id);
    if (question && this.placed(question)) await this.show(question);
  }
}
