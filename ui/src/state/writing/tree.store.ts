import { Injectable, computed, inject, linkedSignal, untracked } from '@angular/core';
import type { AddOption, BranchMove, BranchNode, OutsideFile, TreeEdit } from '../../engine/bindings';
import { EngineError } from '../../engine/error';
import { Engine } from '../../engine/engine.service';
import { ancestorsOf, neighbourKept, placeToResume, visibleNodes } from '../../rules/tree/tree';
import { movedNodes } from '../../rules/writing/outside-files';
import { RootStore } from '../roots/root.store';
import { OpenWorkStore } from '../tree/open-work.store';
import { EditorSessionStore } from './editor-session.store';
import { EngineWritesStore } from './engine-writes.store';
import { ResumeStore } from './resume.store';

/** Whether what could not be read is not there any more. */
const isGone = (error: unknown): boolean => error instanceof EngineError && error.code === 'notFound';

/**
 * The tree of the open work: which rows are unfolded, every change of its branches, and how it follows its folder. It stands with
 * the writing, not with the open work, because each change is made with the text of the editor at rest.
 */
@Injectable({ providedIn: 'root' })
export class TreeStore {
  private readonly engine = inject(Engine);
  private readonly roots = inject(RootStore);
  private readonly open = inject(OpenWorkStore);
  private readonly session = inject(EditorSessionStore);
  private readonly writes = inject(EngineWritesStore);
  private readonly resume = inject(ResumeStore);
  /** Another work starts with the way to where she would go on unfolded. */
  private readonly unfolded = linkedSignal({
    source: this.open.visits,
    computation: (): ReadonlySet<string> => untracked(() => {
      const nodes = this.open.work()?.nodes ?? [];
      const place = placeToResume(nodes);
      return new Set(place === null ? [] : ancestorsOf(nodes, place));
    }),
  });
  readonly expanded = this.unfolded.asReadonly();
  readonly rows = computed(() => visibleNodes(this.open.work()?.nodes ?? [], this.expanded()));

  constructor() {
    // The row of the text in front is always in sight.
    this.session.standBeside({ shown: (view) => { if (view) this.unfold(view.id); } });
    this.engine.onCloudArrived((_device, paths) => void this.followArrivals(paths)).catch(() => undefined);
  }

  /** Unfolds what holds the branch. */
  private unfold(id: string): void {
    const nodes = this.open.work()?.nodes ?? [];
    this.unfolded.update((open) => new Set([...open, ...ancestorsOf(nodes, id)]));
  }

  toggle(id: string): void {
    this.unfolded.update((open) => {
      const next = new Set(open);
      if (!next.delete(id)) next.add(id);
      return next;
    });
  }

  expand(id: string): void {
    this.unfolded.update((open) => new Set(open).add(id));
  }

  collapse(id: string): void {
    this.unfolded.update((open) => {
      const next = new Set(open);
      next.delete(id);
      return next;
    });
  }

  optionsAround(): Promise<AddOption[]> {
    const work = this.open.work();
    return work ? this.engine.addOptions(work.id, this.session.current()?.id ?? null) : Promise.resolve([]);
  }

  /** Adds a branch where the option says, shows it in the editor and puts the caret in it. Resolves its id. */
  async addBranch(option: AddOption): Promise<string | null> {
    const work = this.open.work();
    if (!work) return null;
    let id: string | null = null;
    await this.session.settled(async () => {
      this.resume.end();
      const added = await this.engine.addBranch(work.id, option.parent?.id ?? null, option.level?.id ?? null);
      const fresh = await this.open.readAgain(work.id);
      // The new branch is inside its container: open it out so the row can be seen.
      const parent = added.parent ?? option.parent?.id;
      if (parent) this.unfolded.update((open) => new Set([...open, parent, ...ancestorsOf(fresh.nodes, parent)]));
      this.session.show(await this.engine.openBranch(work.id, added.id));
      this.roots.leave();
      this.session.focusText();
      id = added.id;
    });
    return id;
  }

  /** The «+» of a row: adds the branch the kit suggests inside it (or one with no type), and shows it. */
  async addInside(node: BranchNode): Promise<void> {
    const work = this.open.work();
    if (!work) return;
    const options = (await this.engine.addOptions(work.id, node.id)).filter((candidate) => candidate.parent?.id === node.id);
    const option = options.find((candidate) => candidate.suggested) ?? options.find((candidate) => candidate.level === null);
    if (option) await this.addBranch(option);
  }

  /** Gives a branch another type, or none. Resolves false when nothing was written. */
  setBranchType(id: string, typeId: string | null): Promise<boolean> {
    return this.edit((workId) => this.engine.setBranchType(workId, id, typeId));
  }

  /** Gives a branch a name of the author's own, or takes it away. Resolves false when nothing was written. */
  renameBranch(id: string, name: string | null): Promise<boolean> {
    return this.edit((workId) => this.engine.renameBranch(workId, id, name));
  }

  /** Takes a branch that is not published out of the tree. The file stays where it is. */
  archiveBranch(id: string): Promise<boolean> {
    return this.edit((workId) => this.engine.archiveBranch(workId, id));
  }

  /** Deletes a branch that is not published, with what it holds. The version history keeps a copy. */
  deleteBranch(id: string): Promise<boolean> {
    return this.edit((workId) => this.engine.deleteBranch(workId, id));
  }

  /** Saves the editor before the store changes paths or the revision of an open file. */
  async moveBranch(node: BranchNode, action: BranchMove): Promise<string | null> {
    const work = this.open.work();
    if (!work || !node.movable) return null;
    let moved: string | null = null;
    await this.session.settled(async () => {
      const result = await this.engine.moveBranch(work.id, node.id, action);
      moved = result.id;
      this.open.treeChanged(work, result);
      this.unfolded.update((open) => new Set([...open, ...ancestorsOf(result.nodes, result.id)]));
      await this.writes.showAgain(work);
    });
    return moved;
  }

  /** Brings an archived branch back, last among its siblings. */
  restoreBranch(id: string): Promise<boolean> {
    return this.edit((workId) => this.engine.restoreBranch(workId, id));
  }

  /**
   * Changes the tree on disk. What is typed is saved first; the branch in the editor stays in front wherever the change
   * took it, and when it is the one that left the tree its neighbour takes its place.
   */
  async edit(change: (workId: string) => Promise<TreeEdit>): Promise<boolean> {
    const work = this.open.work();
    if (!work) return false;
    let done = false;
    await this.session.settled(async () => {
      let edit: TreeEdit;
      try {
        edit = await change(work.id);
      } catch {
        return;
      }
      this.open.treeChanged(work, edit);
      done = true;
      const open = this.session.loaded()?.view.id;
      if (open !== undefined) this.resume.end();
      await this.writes.showAgain(work, open === undefined ? null : neighbourKept(work.nodes, open, edit.nodes, this.expanded()));
    });
    return done;
  }

  /**
   * The tree, the open text and the roots as other programs left the folder. A part that is missing keeps its row until she says
   * what to do with it, and so the tree waits for her too, also when this notice is not the one that says it is missing.
   */
  async followFolder(files: readonly OutsideFile[]): Promise<void> {
    const moved = new Map(files.flatMap((file) => (file.was === null ? [] : [[file.was, file.id] as const])));
    const work = this.open.work();
    if (!work) return;
    if (moved.size > 0) this.open.treeChanged(work, { nodes: movedNodes(work.nodes, moved) });
    this.session.followMove(moved);
    const waits = files.some((file) => file.change === 'missing' && file.place === 'branch');
    if (!waits) await this.open.readTree((nodes) => this.dropsGoneText(work.id, nodes));
    if (files.some((file) => file.place === 'root')) await this.roots.followFolder(files.map((file) => file.id), moved);
  }

  /**
   * The tree and the roots as another device's changes leave them, without a word. The editor is told of the open text apart; one that
   * was deleted there gives its place to the part beside it, as when she deletes it here, also behind a root.
   */
  private async followArrivals(paths: readonly string[]): Promise<void> {
    const work = this.open.id() ?? '';
    const ids = paths.filter((path) => path.startsWith(`${work}/`)).map((path) => path.slice(work.length + 1));
    if (ids.length === 0) return;
    const went = await this.openOneWent(work, ids);
    if (went && this.roots.active()) await this.followWentBehind();
    else if (!went || !await this.edit(() => this.engine.treeOnDisk(work))) {
      await this.open.readTree((nodes) => this.dropsGoneText(work, nodes));
    }
    await this.roots.followFolder(ids, new Map());
  }

  /** The text behind a root went with what arrived: its row leaves the tree, and what is there now takes its place. */
  private async followWentBehind(): Promise<void> {
    const was = this.open.work();
    const open = this.session.loaded()?.view.id;
    await this.open.readTree();
    // A part she pressed meanwhile is the one she means.
    if (!was || open === undefined || this.session.loaded()?.view.id !== open) return;
    await this.writes.followBehind(was, neighbourKept(was.nodes, open, this.open.work()?.nodes ?? [], this.expanded()));
  }

  /** Whether the text in the editor is one of these and its file is not there any more. */
  private async openOneWent(work: string, ids: readonly string[]): Promise<boolean> {
    const open = this.session.loaded()?.view.id;
    return open !== undefined && ids.includes(open) && this.isFileGone(work, open);
  }

  /**
   * Whether these rows, just read, take away the one of the text in the editor with its file gone: her answer, a notice on its way
   * or what another device sent says in a moment what becomes of it.
   */
  private async dropsGoneText(work: string, nodes: readonly BranchNode[]): Promise<boolean> {
    const open = this.session.loaded()?.view.id;
    const lists = (rows: readonly BranchNode[]): boolean => rows.some((node) => node.id === open);
    return open !== undefined && !lists(nodes) && lists(this.open.work()?.nodes ?? []) && this.isFileGone(work, open);
  }

  /** Whether the file of the text in the editor, `open`, is not there any more and it is still the one there. */
  private async isFileGone(work: string, open: string): Promise<boolean> {
    const gone = await this.engine.peekBranch(work, open).then(() => false, isGone);
    return gone && this.session.loaded()?.view.id === open;
  }

  /**
   * The text in the editor, when its file is not there any more, gives its place to the one beside it. Its row stays: the notice of
   * what changed outside is about it. False when the file is there.
   */
  async leaveGone(): Promise<boolean> {
    const work = this.open.work();
    const open = this.session.loaded()?.view.id;
    if (!work || open === undefined || !await this.isFileGone(work.id, open)) return false;
    const rest = work.nodes.filter((node) => node.id !== open);
    await this.writes.followBehind(work, neighbourKept(work.nodes, open, rest, this.expanded()));
    return true;
  }

  /** The part whose file is gone leaves the tree, and the editor when it was there: nothing is written. */
  leaveMissing(id: string): Promise<boolean> {
    this.session.dropTyped(id);
    return this.edit((workId) => this.engine.treeOnDisk(workId));
  }
}
