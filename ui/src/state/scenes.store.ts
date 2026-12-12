import { Injectable, computed, effect, inject, signal, untracked } from '@angular/core';
import type { SceneData, SceneInfo, SceneKind, SceneList, SceneSuggestions } from '../engine/bindings';
import { Engine } from '../engine/engine.service';
import { sceneOfBlock, sceneOpenedBy } from '../rules/scenes';
import { WorkStore } from './work.store';

/** Where the scene popover stands, and which scene it is about. */
export interface ScenePopover {
  /** The scene's place in the part, from 0. */
  index: number;
  /** The place the popover hangs from, in the window. */
  left: number;
  top: number;
}

/**
 * The scenes of the open work: the list the navigator shows (collapsed under each part), and what the
 * author does to the scenes of the part in the editor. The engine is the truth; this mirrors it.
 */
@Injectable({ providedIn: 'root' })
export class SceneStore {
  private readonly engine = inject(Engine);
  private readonly work = inject(WorkStore);
  private reads = 0;
  readonly list = signal<SceneList | null>(null);
  readonly popover = signal<ScenePopover | null>(null);
  /** The places and characters the scene in the popover names, offered to fill its data quickly. */
  readonly suggestions = signal<SceneSuggestions | null>(null);
  private suggested = 0;
  /** The parts whose scenes the navigator shows. */
  readonly shown = signal<ReadonlySet<string>>(new Set());
  readonly kinds = computed<SceneKind[]>(() => this.list()?.kinds ?? []);
  /** The scenes of the part in the editor, as the editor holds it. */
  readonly open = computed<readonly SceneInfo[]>(() => this.work.current()?.scenes ?? []);

  constructor() {
    effect(() => {
      const id = this.work.work()?.id;
      this.work.loaded();
      untracked(() => void this.refresh(id));
    });
  }

  /** Reads the work's scenes again. */
  async refresh(workId = this.work.work()?.id): Promise<void> {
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
    const blocks = this.work.current()?.blocks.map((block) => block.id) ?? [];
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
    const work = this.work.work();
    const branch = this.work.current();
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
    const receipt = await this.work.sceneAction({ kind: 'splitAfter', block: blockId });
    return receipt?.started ?? null;
  }

  /** Joins a scene to the one before it. */
  async join(index: number): Promise<boolean> {
    return (await this.work.sceneAction({ kind: 'join', scene: index })) !== null;
  }

  /** Writes what the author says about a scene. */
  async save(index: number, data: SceneData): Promise<boolean> {
    return (await this.work.sceneAction({ kind: 'set', scene: index, data })) !== null;
  }
}
