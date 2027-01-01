// What the Raíces screens read of the bridge: the desktop's payloads as JSON text, parsed with the desktop's own types.
import type {
  CanonDocument,
  CanonDocumentView,
  CanonSearch,
  CanonSearchQuery,
  FirstMention,
  MapEdgeDetail,
  MapView,
  RelationScenes,
  RootCatalogue,
  RootMentions,
  RootRelation,
  RootView,
  Timeline,
} from '@engine/bindings';

/** The reads of the bridge's `Space` that this wave uses. */
export interface RootsReads {
  roots(workId: string): string;
  root(workId: string, rootId: string): string;
  rootRelations(workId: string, rootId: string): string;
  relationScenes(workId: string, rootId: string): string;
  rootMentions(workId: string, rootId: string): string;
  firstMentions(workId: string): string;
  workMap(workId: string, group: string | undefined, current: string | undefined): string;
  mapEdge(workId: string, first: string, second: string): string;
  workTimeline(workId: string, group: string | undefined, current: string | undefined): string;
  canonDocuments(workId: string): string;
  canonDocument(workId: string, documentId: string): string;
  canonSearch(workId: string, queryJson: string): string;
  workViews(workId: string): string;
  rememberViews(workId: string, open: boolean | undefined, told: boolean): void;
}

const parse = <T>(json: string): T => JSON.parse(json) as T;

export const readCatalogue = (space: RootsReads, work: string): RootCatalogue => parse(space.roots(work));
export const readRoot = (space: RootsReads, work: string, root: string): RootView => parse(space.root(work, root));
export const readRelations = (space: RootsReads, work: string, root: string): RootRelation[] => parse(space.rootRelations(work, root));
export const readTogether = (space: RootsReads, work: string, root: string): RelationScenes => parse(space.relationScenes(work, root));
export const readMentions = (space: RootsReads, work: string, root: string): RootMentions => parse(space.rootMentions(work, root));
export const readFirstMentions = (space: RootsReads, work: string): FirstMention[] => parse(space.firstMentions(work));
export const readMap = (space: RootsReads, work: string, group?: string | null, current?: string | null): MapView =>
  parse(space.workMap(work, group ?? undefined, current ?? undefined));
export const readEdge = (space: RootsReads, work: string, first: string, second: string): MapEdgeDetail => parse(space.mapEdge(work, first, second));
export const readTimeline = (space: RootsReads, work: string): Timeline => parse(space.workTimeline(work, undefined, undefined));
export const readCanonDocuments = (space: RootsReads, work: string): CanonDocument[] => parse(space.canonDocuments(work));
export const readCanonDocument = (space: RootsReads, work: string, document: string): CanonDocumentView => parse(space.canonDocument(work, document));
export const readCanonSearch = (space: RootsReads, work: string, query: CanonSearchQuery): CanonSearch =>
  parse(space.canonSearch(work, JSON.stringify(query)));

/** A read that may fail: the screen says so quietly, and the author keeps where she is. */
export function attempt<T>(read: () => T): T | null {
  try {
    return read();
  } catch {
    return null;
  }
}
