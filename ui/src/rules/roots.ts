import type { RootCatalogue, RootSummary } from '../engine/bindings';

interface RootGroup {
  readonly id: string;
  readonly label: string;
  readonly icon: string;
  readonly roots: RootSummary[];
}

const nameOrder = new Intl.Collator('es', { sensitivity: 'base' });

function searchable(value: string): string {
  return value.toLocaleLowerCase('es').normalize('NFC');
}

export function rootGroups(catalogue: RootCatalogue | undefined, query: string, other: string): RootGroup[] {
  if (!catalogue) return [];
  const needle = searchable(query.trim());
  const matching = catalogue.roots
    .filter((root) => [root.name, ...root.aliases].some((value) => searchable(value).includes(needle)))
    .sort((a, b) => nameOrder.compare(a.name, b.name));
  const types = new Set(catalogue.types.map((type) => type.id));
  const groups = catalogue.types.map((type) => ({
    id: type.id,
    label: type.plural,
    icon: type.icon,
    roots: matching.filter((root) => root.typeId === type.id),
  }));
  const unknown = matching.filter((root) => !types.has(root.typeId));
  if (unknown.length) groups.push({ id: '', label: other, icon: 'file-text', roots: unknown });
  return groups.filter((group) => group.roots.length);
}
