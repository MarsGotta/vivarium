// Where a root is named along the story, and how a relation says where it opens (P6).
import type { BranchNode, RootMentions } from '@engine/bindings';
import { episodeDots } from '@ui/rules/roots/connections';
import { fill } from '@ui/copy/es';

import { roots as words } from '../../copy/copy';

export interface AppearanceBar {
  readonly label: string;
  /** 0 when the root is named in none of its chapters, up to 1 when it is named in all of them. */
  readonly share: number;
}

/**
 * One bar for each outermost branch (the episode): how many of its chapters hold the given branches, in their own text or in
 * one of their parts.
 */
export function barsOf(nodes: readonly BranchNode[], branchIds: ReadonlySet<string>): AppearanceBar[] {
  const lit = new Set<string>();
  for (const node of nodes) {
    if (!branchIds.has(node.id)) continue;
    lit.add(node.id);
    if (node.parentId !== null) lit.add(node.parentId);
  }
  return episodeDots(nodes, lit).map((group) => ({
    label: group.label,
    share: group.dots.length ? group.dots.filter((dot) => lit.has(dot.chapter.id)).length / group.dots.length : 0,
  }));
}

/** Where the root is named, by episode. */
export function appearancesOf(nodes: readonly BranchNode[], mentions: RootMentions | null): AppearanceBar[] {
  return barsOf(nodes, new Set((mentions?.rows ?? []).map((row) => row.branchId)));
}

/** «14 escenas juntas» etc. are said by `scenesTogether`; this says where a relation row opens. */
export function relationSummary(count: number, groups: number, noun: string, plural: string): string {
  return fill(count === 1 ? words.relation.sceneIn : words.relation.scenes, { count: String(count), groups: String(groups), group: groups === 1 ? noun : plural });
}
