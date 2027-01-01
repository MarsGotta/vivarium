// What «Mencionar» offers: the work's roots by type, and the words a mention puts in the text.
import type { RootCatalogue, RootSummary } from '@engine/bindings';
import { shortName } from '@ui/rules/documents/preparation';

/** The roots the work has, grouped by their type in the kit's order, with the types that hold none left out. */
export function mentionGroups(catalogue: RootCatalogue): { title: string; roots: RootSummary[] }[] {
  return catalogue.types
    .map((type) => ({ title: type.plural, roots: catalogue.roots.filter((root) => root.typeId === type.id) }))
    .filter((group) => group.roots.length > 0);
}

/** The words a mention puts in the text: the root's short name, as the preparation names the cast. */
export function mentionText(root: RootSummary, catalogue: RootCatalogue): string {
  return shortName(root.name, catalogue);
}
