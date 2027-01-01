// Plain TypeScript, no framework: the list of the material as both apps draw it: the material under its kinds, then the canon's
// documents under their seasons, apart.
import { es } from '../../copy/es';
import type { CanonDocument } from '../../engine/bindings';
import { canonGroups } from './canon';
import { isMaterial, materialGroups } from './material';

export interface Shelf {
  readonly label: string;
  /** Whether these are the canon's documents, which are named and counted apart from the rest. */
  readonly transcripts: boolean;
  readonly items: readonly { readonly document: CanonDocument; readonly row: string }[];
}

/** `name` is what the work calls the view. */
export function shelvesOf(documents: readonly CanonDocument[], name: string): Shelf[] {
  const things = materialGroups(documents.filter((item) => isMaterial(item.id))).map((group) => ({
    label: group.label, transcripts: false, items: group.items.map((document) => ({ document, row: document.title })),
  }));
  const canon = canonGroups(documents.filter((item) => !isMaterial(item.id)), es.canon).map((group) => ({
    label: group.label, transcripts: true, items: group.items.map(({ document, name }) => ({ document, row: name.row })),
  }));
  // Transcripts with no season would fall under the material's own heading: they go under the view's name.
  const taken = new Set(things.map((group) => group.label));
  return [...things, ...canon.map((group) => (taken.has(group.label) ? { ...group, label: name || es.canon.title } : group))];
}
