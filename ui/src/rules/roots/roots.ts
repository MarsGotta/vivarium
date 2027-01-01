import type { RootCatalogue, RootGroup, RootSummary, RootType } from '../../engine/bindings';

export interface RootTypeRows {
  readonly id: string;
  readonly label: string;
  /** The type the row lists; none for the row that gathers several types under one heading, and for the unknown ones. */
  readonly kind: RootType | null;
  /** The types the row lists, each keeping its own icon on its roots. */
  readonly members: readonly RootType[];
  readonly icon: string;
  readonly roots: RootSummary[];
  readonly groups: (RootGroup & { readonly roots: RootSummary[] })[];
}

const nameOrder = new Intl.Collator('es', { sensitivity: 'base' });

function compareRoots(a: RootSummary, b: RootSummary): number {
  return ((a.order ?? Infinity) - (b.order ?? Infinity)) || nameOrder.compare(a.name, b.name);
}

export function reorderSiblings(roots: readonly RootSummary[], id: string, targetId: string, before: boolean): RootSummary[] {
  const root = roots.find((item) => item.id === id);
  if (!root || root.malformed || id === targetId) return [];
  const siblings = roots.filter((item) => !item.malformed && item.typeId === root.typeId && item.groupId === root.groupId)
    .sort(compareRoots);
  const remaining = siblings.filter((item) => item.id !== id);
  const destination = remaining.findIndex((item) => item.id === targetId);
  if (destination < 0) return [];
  remaining.splice(destination + (before ? 0 : 1), 0, root);
  return remaining.every((item, index) => item === siblings[index]) ? [] : remaining;
}

/** The rows once the files of some roots have another revision; none when no row says anything new. */
export function revisedRows(rows: readonly RootSummary[], revised: readonly (readonly [string, string])[]): RootSummary[] | null {
  const now = new Map(revised);
  const next = rows.map((row) => {
    const revision = now.get(row.id);
    return revision === undefined || revision === row.revision ? row : { ...row, revision };
  });
  return next.some((row, at) => row !== rows[at]) ? next : null;
}

/**
 * The rows with `root`, as its file says now, in the place of the one that had `oldId`, or at the end. Which of its aliases count
 * no mentions comes from the names of every root, which one file does not know: the row keeps it.
 */
export function rowPut(rows: readonly RootSummary[], root: RootSummary, oldId: string): RootSummary[] {
  const had = rows.find((old) => old.id === oldId)?.uncountedAliases ?? [];
  const row = { ...root, uncountedAliases: had.filter((alias) => root.aliases.includes(alias)) };
  return rows.some((old) => old.id === oldId) ? rows.map((old) => old.id === oldId ? row : old) : [...rows, row];
}

function searchable(value: string): string {
  return value.toLocaleLowerCase('es').normalize('NFC');
}

export function rootGroups(catalogue: RootCatalogue | undefined, query: string, other: string, includeType: string | null): RootTypeRows[] {
  if (!catalogue) return [];
  const needle = searchable(query.trim());
  const matching = catalogue.roots
    .filter((root) => [root.name, ...root.aliases, ...root.formerNames].some((value) => searchable(value).includes(needle)))
    .sort(compareRoots);
  const types = new Set(catalogue.types.map((type) => type.id));
  const rows: RootTypeRows[] = catalogue.types.map((type) => {
    const groups = catalogue.groups.filter((group) => group.typeId === type.id);
    const groupIds = new Set(groups.map((group) => group.id));
    const roots = matching.filter((root) => root.typeId === type.id);
    return {
      id: type.id,
      kind: type,
      members: [type],
      label: type.plural,
      icon: type.icon,
      roots: roots.filter((root) => root.groupId === null || !groupIds.has(root.groupId)),
      groups: groups.map((group) => ({ ...group, roots: roots.filter((root) => root.groupId === group.id) }))
        .filter((group) => !needle || group.roots.length > 0),
    };
  });
  const unknown = matching.filter((root) => !types.has(root.typeId));
  if (unknown.length) rows.push({ id: '', kind: null, members: [], label: other, icon: 'file-text', roots: unknown, groups: [] });
  return gathered(rows).filter((group) => group.roots.length || group.groups.length || group.members.some((type) => type.id === includeType));
}

/**
 * The types whose kit names the same navigator heading stand under it as one row, in the kit's order, each root keeping its
 * own type's icon («Hilos y arcos»); the other types stand alone.
 */
function gathered(rows: readonly RootTypeRows[]): RootTypeRows[] {
  const out: RootTypeRows[] = [];
  const at = new Map<string, number>();
  for (const row of rows) {
    const name = row.kind?.navigatorGroup?.trim();
    const index = name ? at.get(name) : undefined;
    const first = index === undefined ? undefined : out[index];
    if (name && index !== undefined && first) {
      out[index] = { ...first, members: [...first.members, ...row.members], roots: [...first.roots, ...row.roots], groups: [...first.groups, ...row.groups] };
    } else if (name) {
      at.set(name, out.length);
      out.push({ ...row, id: `navigator:${name}`, kind: null, label: name });
    } else out.push(row);
  }
  return out;
}

/**
 * The types of roots the lateral shows open the first time (PropLateral): the people of the work and the ties between them,
 * as the kit marks them; the rest start folded, so every type fits the first screen. A kit that marks none opens its first.
 */
export function openByDefault(rows: readonly RootTypeRows[]): ReadonlySet<string> {
  const marked = rows.filter((row) => row.kind?.relationMember === true || row.kind?.relation === true);
  return new Set((marked.length ? marked : rows.slice(0, 1)).map((row) => row.id));
}

export interface RootLink {
  readonly id: string;
  readonly name: string;
}

/** The path a root's file writes to reach another root's file: `../places/house.md` from a character to a place. */
export function relativeLink(fromId: string, toId: string): string {
  const from = fromId.split('/').slice(0, -1);
  const to = toId.split('/');
  let shared = 0;
  while (shared < from.length && shared < to.length - 1 && from[shared] === to[shared]) shared += 1;
  const up = from.length - shared;
  return [...Array<string>(up).fill('..'), ...to.slice(shared)].join('/') || toId;
}
