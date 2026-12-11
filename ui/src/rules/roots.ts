import type { RootCatalogue, RootGroup, RootSummary, RootType } from '../engine/bindings';

export interface RootTypeRows {
  readonly id: string;
  readonly label: string;
  readonly kind: RootType | null;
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
      label: type.plural,
      icon: type.icon,
      roots: roots.filter((root) => root.groupId === null || !groupIds.has(root.groupId)),
      groups: groups.map((group) => ({ ...group, roots: roots.filter((root) => root.groupId === group.id) }))
        .filter((group) => !needle || group.roots.length > 0),
    };
  });
  const unknown = matching.filter((root) => !types.has(root.typeId));
  if (unknown.length) rows.push({ id: '', kind: null, label: other, icon: 'file-text', roots: unknown, groups: [] });
  return rows.filter((group) => group.roots.length || group.groups.length || group.id === includeType);
}
