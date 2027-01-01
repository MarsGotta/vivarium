// Plain TypeScript, no framework: where a decision of the Cuaderno stands, from what the engine found in the work.
import { es, fill } from '../../copy/es';
import type { BranchNode, NotebookEntry, RetiredPlace, WorkDocument } from '../../engine/bindings';
import { partName } from './notebook-lines';

/** Where a decision stands: held in the text, still told in the old way somewhere, or no longer watched. */
export type Standing = 'decided' | 'pending' | 'retired';

/** What the list of decisions can be narrowed to. */
export type DecisionFilter = 'all' | Standing;

/** The page of its own an entry is on, by the folder of its file; none for the kinds a kit adds. */
export function pageOfEntry(id: string): 'note' | 'decision' | 'revision' | null {
  return (['note', 'decision', 'revision'] as const).find((kind) => id.startsWith(`notebook/${kind}s/`)) ?? null;
}

/** The standing of a decision: Vivarium searched the work for its retired phrases and `places` is what it found. */
export function standingOf(entry: Pick<NotebookEntry, 'retired'>, places: readonly RetiredPlace[]): Standing {
  if (entry.retired) return 'retired';
  return places.length > 0 ? 'pending' : 'decided';
}

/** Whether Vivarium has to look for the retired phrases of an entry: it is watched and has some. */
export function needsSearch(entry: Pick<NotebookEntry, 'retired' | 'phrases'>): boolean {
  return !entry.retired && entry.phrases.length > 0;
}

/** The places of the work's search that tell one of an entry's own phrases, with only those sentences; never the entry's own file. */
export function placesTelling(places: readonly RetiredPlace[], entry: Pick<NotebookEntry, 'id' | 'phrases' | 'kept'>): readonly RetiredPlace[] {
  const own = new Set(entry.phrases.map((phrase) => phrase.toLocaleLowerCase('es')));
  // What the author said already tells it right («Ya está en el texto») is not asked about again.
  const kept = new Set(entry.kept);
  return places
    .filter((place) => place.id !== entry.id)
    .map((place) => ({ ...place, hits: place.hits.filter((hit) => own.has(hit.phrase.toLocaleLowerCase('es')) && !kept.has(`${place.id}#${hit.phrase}`)) }))
    .filter((place) => place.hits.length > 0);
}

/** How many decisions each state holds, for the filters. */
export function countStandings(standings: readonly Standing[]): Record<DecisionFilter, number> {
  const count = (state: Standing): number => standings.filter((standing) => standing === state).length;
  return { all: standings.length, pending: count('pending'), decided: count('decided'), retired: count('retired') };
}

/** What a line needs to name the places of the work: its branches and its documents. */
export interface WorkPlaces {
  readonly nodes: readonly BranchNode[];
  readonly documents: readonly WorkDocument[];
}

/** How a line names a place: a part in short («8 (I)»), a document of the work by its name («Tono»), anything else by its own name. */
export function placeName(place: Pick<RetiredPlace, 'id' | 'kind' | 'name' | 'short'>, work: WorkPlaces): string {
  if (place.kind === 'branch') {
    const node = work.nodes.find((found) => found.id === place.id);
    return node ? partName(node, work.nodes) : notesName(place, work.nodes);
  }
  if (place.kind !== 'document') return place.short;
  const document = work.documents.find((found) => found.id === place.id);
  return document ? (document.name ?? es.documents[document.kind]) : place.name;
}

/**
 * Whether the main window can show a place: a branch of the tree, one of the work's documents, a root or an entry of
 * the notebook. A file of another kind is shown in the Finder instead.
 */
export function opensInWindow(place: Pick<RetiredPlace, 'id' | 'kind'>, work: WorkPlaces): boolean {
  if (place.kind === 'root' || place.kind === 'entry') return true;
  if (place.kind === 'document') return work.documents.some((document) => document.id === place.id);
  // A part, or the notes beside it: the engine opens any Markdown file of `branches/` by its id.
  return place.kind === 'branch';
}

/** A note kept beside the branches, by the branch whose folder holds it: «las notas de 6 · Tercera Marea». */
function notesName(place: Pick<RetiredPlace, 'id' | 'short'>, nodes: readonly BranchNode[]): string {
  const folder = place.id.slice(0, place.id.lastIndexOf('/'));
  const holder = nodes.find((node) => node.id === `${folder}/branch.md`);
  if (!holder) return place.short;
  const label = holder.title && holder.numberText ? `${holder.title} (${holder.numberText})` : holder.label;
  return fill(es.notebook.standing.notesOf, { label });
}

/** Where the old version is still told, in a line: the first place with its paragraph, and how many more. */
export function pendingWhere(places: readonly RetiredPlace[], work: WorkPlaces): string {
  const [first] = places;
  if (!first) return '';
  const hit = first.hits[0];
  const name = placeName(first, work);
  const where = hit ? fill(es.notebook.standing.paragraph, { name, n: String(hit.block + 1) }) : name;
  return places.length > 1 ? fill(es.notebook.standing.pendingMore, { first: where, count: String(places.length - 1) }) : where;
}

/** Every place that still tells what a decision replaced, named as a line names it: parts, notes, documents, roots, entries. */
export function placesAffected(places: readonly RetiredPlace[], work: WorkPlaces): string[] {
  return places.map((place) => placeName(place, work));
}

/** The entries with the ones about the same part together, in the order each part first appears. */
export function byPart<T extends Pick<NotebookEntry, 'about'>>(entries: readonly T[]): T[] {
  const first = new Map<string | null, number>();
  entries.forEach((entry, at) => first.has(entry.about) || first.set(entry.about, at));
  return [...entries].sort((a, b) => (first.get(a.about) ?? 0) - (first.get(b.about) ?? 0));
}
