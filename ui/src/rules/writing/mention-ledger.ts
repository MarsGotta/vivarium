// Plain TypeScript, no framework: what the mentions check knows of each block, so that a typing pause looks again only at
// the blocks whose text changed, and the editor redraws only their links.
import type { MentionMark, MentionParagraph } from '../../engine/bindings';
import { type MentionGroup, groupMentions } from './mention-groups';

/** What a pause changed: the blocks to ask the engine about, and the blocks that are gone. */
export interface MentionPlan {
  readonly changed: MentionParagraph[];
  readonly removed: string[];
}

/** The blocks whose links are drawn again, and the links they now have. */
export interface MentionUpdate {
  readonly blocks: ReadonlySet<string>;
  readonly groups: MentionGroup[];
}

export class MentionLedger {
  private readonly checked = new Map<string, MentionParagraph>();
  private readonly marks = new Map<string, MentionMark[]>();
  private readonly groups = new Map<string, MentionGroup[]>();
  private readonly byKey = new Map<string, MentionGroup>();

  /** Which blocks of `snapshot` the engine has not seen with this text and place, and which blocks it knew that are gone. */
  plan(snapshot: readonly MentionParagraph[]): MentionPlan {
    const present = new Set<string>();
    const changed: MentionParagraph[] = [];
    for (const item of snapshot) {
      present.add(item.blockId);
      const known = this.checked.get(item.blockId);
      if (known?.text !== item.text || known.index !== item.index) changed.push(item);
    }
    const removed = [...this.checked.keys()].filter((id) => !present.has(id));
    return { changed, removed };
  }

  /** Takes the engine's answer for the planned blocks. Everything else keeps what it had. */
  apply(plan: MentionPlan, found: readonly MentionMark[], undrawn: ReadonlySet<string> = new Set()): MentionUpdate {
    const blocks = new Set([...plan.changed.map((item) => item.blockId), ...plan.removed]);
    // A block whose text did not change but whose links the editor dropped (typed and taken back, undone, pasted over) is drawn from
    // what is already known of it.
    const redraw = [...undrawn].filter((id) => !blocks.has(id));
    for (const id of blocks) this.forget(id);
    for (const item of plan.changed) this.checked.set(item.blockId, item);
    const fresh = groupMentions(found.filter((mark) => blocks.has(mark.blockId)));
    this.keep(blocks, found, fresh);
    for (const id of redraw) {
      blocks.add(id);
      fresh.push(...(this.groups.get(id) ?? []));
    }
    return { blocks, groups: fresh };
  }

  private keep(blocks: ReadonlySet<string>, found: readonly MentionMark[], fresh: readonly MentionGroup[]): void {
    for (const mark of found) {
      if (blocks.has(mark.blockId)) this.marks.set(mark.blockId, [...(this.marks.get(mark.blockId) ?? []), mark]);
    }
    for (const group of fresh) {
      this.groups.set(group.blockId, [...(this.groups.get(group.blockId) ?? []), group]);
      this.byKey.set(group.key, group);
    }
  }

  /** The blocks that have links drawn, as far as this ledger knows. */
  linked(): Set<string> {
    return new Set(this.groups.keys());
  }

  /** Forgets one block: the rules changed, or the dismissal of one of its names. */
  forget(blockId: string): void {
    this.checked.delete(blockId);
    this.marks.delete(blockId);
    for (const group of this.groups.get(blockId) ?? []) this.byKey.delete(group.key);
    this.groups.delete(blockId);
  }

  /** Forgets everything: another branch, or other names. */
  clear(): void {
    this.checked.clear();
    this.marks.clear();
    this.groups.clear();
    this.byKey.clear();
  }

  /** The link whose element carries `key`. */
  group(key: string): MentionGroup | undefined {
    return this.byKey.get(key);
  }

  /** Every link the blocks have now. */
  all(): MentionGroup[] {
    return [...this.groups.values()].flat();
  }
}
