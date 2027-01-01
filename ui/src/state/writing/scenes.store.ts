import { Injectable, computed, effect, inject, signal, untracked } from '@angular/core';
import type { SceneAction, SceneData, SceneInfo, SceneKind, SceneList, SceneReceipt, SceneSuggestions } from '../../engine/bindings';
import { EngineError } from '../../engine/error';
import { Engine } from '../../engine/engine.service';
import { hasSceneData, sceneData, sceneOfBlock, sceneOpenedBy } from '../../rules/writing/scenes';
import { EditorBridge } from './editor-bridge';
import { EditorSessionStore } from './editor-session.store';
import { OpenWorkStore } from '../tree/open-work.store';

/** Where the scene popover stands, and which scene it is about. */
export interface ScenePopover {
  /** The scene's place in the part, from 0. */
  index: number;
  /** The place the popover hangs from, in the window. */
  left: number;
  top: number;
}

/** What a scene says about itself, as the engine takes it. */
function dataOf(scene: SceneInfo): SceneData {
  return sceneData({ when: scene.when ?? '', place: scene.place ?? '', present: scene.present.join(', '), kind: scene.kind ?? '' });
}

/** A scene the author started, so that undo can take it away again and redo put it back. */
interface Started {
  branchId: string;
  /** Which block the scene was started after, counted among the blocks that are not read-only. */
  after: number;
  /** The scene's id, once it has one. */
  scene: string | null;
  /** How many steps the editor could undo when the scene was started: the scene is undone once these are all that is left. */
  depth: number;
  /** How many edits of their own the author had made when the scene was undone: redo is the next step only while they type nothing. */
  undoneAt?: number;
}

/**
 * The scenes of the open work: the list the navigator shows (collapsed under each part), and what the
 * author does to the scenes of the part in the editor. The engine is the truth; this mirrors it.
 */
@Injectable({ providedIn: 'root' })
export class SceneStore {
  private readonly engine = inject(Engine);
  private readonly session = inject(EditorSessionStore);
  private readonly openWork = inject(OpenWorkStore);
  private readonly bridge = inject(EditorBridge);
  private reads = 0;
  readonly list = signal<SceneList | null>(null);
  readonly popover = signal<ScenePopover | null>(null);
  /** The places and characters the scene in the popover names, offered to fill its data quickly. */
  readonly suggestions = signal<SceneSuggestions | null>(null);
  private suggested = 0;
  /** The scene whose removal waits for the author to say yes: both scenes have data. */
  readonly pendingRemoval = signal<number | null>(null);
  private readonly undone: Started[] = [];
  private readonly redone: Started[] = [];
  /** The parts whose scenes the navigator shows. */
  readonly shown = signal<ReadonlySet<string>>(new Set());
  readonly kinds = computed<SceneKind[]>(() => this.list()?.kinds ?? []);
  /** The scenes of the part in the editor, as the editor holds it. */
  readonly open = computed<readonly SceneInfo[]>(() => this.session.current()?.scenes ?? []);

  constructor() {
    effect(() => {
      const id = this.openWork.id();
      this.session.loaded();
      untracked(() => void this.refresh(id));
    });
  }

  /** Reads the work's scenes again. */
  async refresh(workId = this.openWork.id()): Promise<void> {
    if (!workId) {
      this.list.set(null);
      return;
    }
    const read = (this.reads += 1);
    try {
      const next = await this.engine.workScenes(workId);
      if (read === this.reads) this.list.set(next);
    } catch {
      if (read === this.reads) this.list.set(null);
    }
  }

  /** The scenes of one part, in order; none until the work's scenes are read. */
  scenesOf(branchId: string): readonly SceneInfo[] {
    return this.list()?.parts.find((part) => part.branchId === branchId)?.scenes ?? [];
  }

  /** Whether the navigator lists scenes under this part: it has more than one. */
  hasScenes(branchId: string): boolean {
    return this.scenesOf(branchId).length > 1;
  }

  toggle(branchId: string): void {
    this.shown.update((open) => {
      const next = new Set(open);
      if (!next.delete(branchId)) next.add(branchId);
      return next;
    });
  }

  /** The scene of the part in the editor that a block belongs to. */
  sceneOf(blockId: string): SceneInfo | null {
    const blocks = this.order().map((block) => block.id);
    return sceneOfBlock(this.open(), blocks, blockId);
  }

  /** Hangs the scene popover from a divider of the editor. */
  openFor(blockId: string, anchor: DOMRect): void {
    const scene = sceneOpenedBy(this.open(), blockId);
    if (scene) this.popover.set({ index: scene.index, left: anchor.left, top: anchor.bottom });
  }

  close(): void {
    this.popover.set(null);
    this.suggestions.set(null);
  }

  /** Reads what the prose of a scene names, for the popover's suggestions. */
  async suggest(index: number): Promise<void> {
    const work = this.openWork.work();
    const branch = this.session.current();
    const read = (this.suggested += 1);
    this.suggestions.set(null);
    if (!work || !branch) return;
    try {
      const found = await this.engine.sceneSuggestions(work.id, branch.id, index);
      if (read === this.suggested) this.suggestions.set(found);
    } catch {
      if (read === this.suggested) this.suggestions.set(null);
    }
  }

  /** Starts a scene after a block of the part in the editor. The new scene's id, or null when nothing was written. */
  async start(blockId: string): Promise<string | null> {
    const branch = this.session.current()?.id;
    if (!branch) return null;
    const after = this.writtenIndex(blockId);
    const depth = this.session.undoDepth();
    const receipt = await this.act({ kind: 'splitAfter', block: blockId });
    const id = receipt?.started ?? null;
    if (id) {
      this.undone.push({ branchId: branch, after, scene: id, depth });
      this.redone.length = 0;
      const line = this.open().find((scene) => scene.id === id)?.breakBlock;
      if (line) this.bridge.editor?.scenes.goOnUnder(line);
    }
    return id;
  }

  /**
   * The blocks of the part as the editor has them now: what was read when the part was opened knows nothing of a paragraph
   * written since.
   */
  private order(): readonly { id: string; written: boolean }[] {
    return this.bridge.editor?.scenes.blockOrder() ?? [];
  }

  /** The place of a block among those the author writes in; markers, breaks and empty lines come and go. */
  private writtenIndex(blockId: string): number {
    return this.order().filter((block) => block.written).findIndex((block) => block.id === blockId);
  }

  private writtenBlock(index: number): string {
    return this.order().filter((block) => block.written)[index]?.id ?? '';
  }

  /**
   * Whether undo has a scene to take away, or redo one to put back, for the part in the editor, when the editor
   * can undo `depth` steps. A scene is the next step to undo once what was typed after it is undone, and the next to redo
   * until something is typed in its place.
   */
  hasHistory(redo: boolean, depth: number): boolean {
    const entry = (redo ? this.redone : this.undone).at(-1);
    if (!entry || entry.branchId !== this.session.current()?.id) return false;
    return redo ? entry.depth === depth && entry.undoneAt === this.session.typedEdits() : depth <= entry.depth;
  }

  /** Undoes the last scene started, or redoes the last one undone, as one more edit of the part. */
  async travel(redo: boolean): Promise<boolean> {
    const from = redo ? this.redone : this.undone;
    const entry = from.pop();
    if (!entry || entry.branchId !== this.session.current()?.id) return false;
    if (redo) {
      const id = await this.act({ kind: 'splitAfter', block: this.writtenBlock(entry.after) }).then((receipt) => receipt?.started ?? null);
      if (id) this.undone.push({ ...entry, scene: id, undoneAt: undefined });
      return id !== null;
    }
    const scene = this.open().find((one) => one.id === entry.scene);
    if (!scene || !(await this.join(scene.index))) return false;
    this.redone.push({ ...entry, undoneAt: this.session.typedEdits() });
    return true;
  }

  /**
   * Takes a scene break away: the scene joins the one before it, which keeps its data. When only the later
   * scene has data it goes to the earlier one first; when both have, the author is asked (`pendingRemoval`).
   */
  async remove(index: number, confirmed = false): Promise<boolean> {
    const scenes = this.open();
    const later = scenes.find((scene) => scene.index === index);
    const earlier = scenes.find((scene) => scene.index === index - 1);
    if (!later || !earlier) return false;
    const both = hasSceneData(later) && hasSceneData(earlier);
    if (both && !confirmed) {
      this.pendingRemoval.set(index);
      return false;
    }
    this.pendingRemoval.set(null);
    if (hasSceneData(later) && !both && !(await this.save(earlier.index, dataOf(later)))) return false;
    return this.join(index);
  }

  /** Takes away the scene break that is the block `blockId`. */
  async removeBreak(blockId: string, confirmed = false): Promise<boolean> {
    const scene = sceneOpenedBy(this.open(), blockId);
    return scene ? this.remove(scene.index, confirmed) : false;
  }

  /** Joins a scene to the one before it. */
  async join(index: number): Promise<boolean> {
    return (await this.act({ kind: 'join', scene: index })) !== null;
  }

  /** Writes what the author says about a scene. */
  async save(index: number, data: SceneData): Promise<boolean> {
    return (await this.act({ kind: 'set', scene: index, data })) !== null;
  }

  /**
   * Changes the scenes of the open branch (the engine writes only markers, breaks and the author's data
   * about a scene) and opens the branch again from what was saved. Null when nothing was written.
   */
  private async act(action: SceneAction): Promise<SceneReceipt | null> {
    const work = this.openWork.work();
    const opened = this.session.loaded();
    if (!work || !opened || this.session.reading()) return null;
    let receipt: SceneReceipt | null = null;
    let outside = false;
    await this.session.settled(async () => {
      try {
        receipt = await this.engine.sceneAction(work.id, opened.view.id, opened.revision, action);
        this.session.show(await this.engine.openBranch(work.id, opened.view.id), true);
      } catch (error) {
        outside = error instanceof EngineError && error.code === 'externalEditConflict';
      }
    });
    if (outside) await this.session.foundChanged(work.id, opened.view.id);
    return receipt;
  }
}
