// A relation, as the iPhone and the iPad draw it (P6): the two people and the words between them, where they are together
// along the story, and the last scenes they share.
import type { BranchNode, CanonSearch, RelationScenes, RootView } from '@engine/bindings';
import { initials } from '@ui/rules/connections';
import { approvedWord } from '@ui/rules/phrases';
import { fill } from '@ui/copy/es';

import { roots as words } from './copy';
import { barsOf, relationSummary, type AppearanceBar } from './root-card';

export interface Member {
  readonly id: string;
  readonly name: string;
  readonly initials: string;
}

export interface LatestScene {
  readonly key: string;
  readonly branchId: string;
  /** «Capítulo 4 (I) · Iris esconde las cartas». */
  readonly title: string;
  /** «publicada», «aprobada» or «borrador». */
  readonly state: string;
}

export interface RelationModel {
  readonly id: string;
  readonly name: string;
  /** The words between the two, when the relation has some. */
  readonly label: string | null;
  readonly members: readonly [Member, Member] | null;
  readonly names: string;
  readonly bars: readonly AppearanceBar[];
  readonly tally: string;
  readonly latest: readonly LatestScene[];
  /** «Canon · T1E5», when the transcripts have a line between them. */
  readonly canon: string | null;
  /** «Relaciones»: where the back link leads. */
  readonly back: string;
}

const LATEST = 3;

/** The words the relation is drawn with, when its file says some. */
export function labelOf(view: RootView): string | null {
  const row = view.fields.find((value) => value.field.key === 'x-vivarium-label');
  const text = row?.values.find((value) => value.trim() !== '')?.trim() ?? '';
  return text && text !== view.summary.name ? text : null;
}

/** «publicada», «aprobada» where the work comes out together, or «borrador». */
function stateOf(node: BranchNode | undefined): string {
  return node?.firm ? approvedWord(node) ?? 'publicada' : 'borrador';
}

export function relationModel(input: {
  readonly view: RootView;
  readonly together: RelationScenes;
  readonly nodes: readonly BranchNode[];
  readonly canon: readonly CanonSearch[];
  readonly back: string;
}): RelationModel {
  const { view, together, nodes } = input;
  const byId = new Map(nodes.map((node) => [node.id, node] as const));
  const shown = together.parts.map((part) => ({ part, scenes: part.scenes.filter((scene) => !scene.setAside) })).filter((item) => item.scenes.length > 0);
  const pair = together.members.length === 2 ? together.members : null;
  const members = pair
    ? ([pair[0], pair[1]].map((member) => ({ id: member.id, name: member.name, initials: initials(member.name) })) as [Member, Member])
    : null;
  const latest = shown
    .flatMap(({ part, scenes }) => scenes.map((scene) => ({ part, scene })))
    .slice(-LATEST)
    .reverse()
    .map(({ part, scene }) => ({
      key: `${part.branchId}#${scene.number}`,
      branchId: part.branchId,
      title: `${part.short} · ${scene.title ?? scene.row.sentence}`,
      state: stateOf(byId.get(part.branchId)),
    }));
  const documents = [...new Set(input.canon.flatMap((found) => found.hits.map((hit) => hit.documentTitle)))];
  const last = documents.at(-1);
  return {
    id: view.summary.id,
    name: view.summary.name,
    label: labelOf(view),
    members,
    names: members ? `${members[0].name} · ${members[1].name}` : view.summary.name,
    bars: barsOf(nodes, new Set(shown.map((item) => item.part.branchId))),
    tally: together.scenes
      ? relationSummary(together.scenes, together.groups, together.noun, together.plural)
      : '',
    latest,
    canon: last ? fill(words.relation.canon, { document: last }) : null,
    back: input.back,
  };
}
