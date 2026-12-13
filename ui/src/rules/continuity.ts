import { es, fill } from '../copy/es';
import type { LinkFile, PlaceKind, RetiredPlace } from '../engine/bindings';

const copy = es.health;
const documents = es.decisions.view.document as Readonly<Record<string, string>>;

/** One line of a document's group: what is told or pointed at, and where it is. */
export interface Finding {
  key: string;
  text: string;
  detail: string;
}

/** A document with what the check found in it, and where it opens. */
export interface Group {
  key: string;
  title: string;
  workId: string | null;
  kind: PlaceKind;
  id: string;
  items: Finding[];
}

/** The sentences of each text that still tells a version the author replaced, by document. */
export function retiredGroups(workId: string, workTitle: string, places: readonly RetiredPlace[], several: boolean): Group[] {
  return places.map((place) => ({
    key: `${workId}:${place.id}`,
    title: several ? `${workTitle} · ${nameOf(place)}` : nameOf(place),
    workId,
    kind: place.kind,
    id: place.id,
    items: place.hits.map((hit, at) => ({
      key: `${at}:${hit.block}`,
      text: `«${hit.quote}»`,
      detail: fill(copy.retiredHit, { phrase: hit.phrase, paragraph: fill(copy.paragraph, { n: String(hit.block + 1) }) }),
    })),
  }));
}

/** The links of each file that lead nowhere, by file. */
export function linkGroups(files: readonly LinkFile[]): Group[] {
  return files.map((file) => ({
    key: file.name,
    title: file.name,
    workId: file.workId,
    kind: file.kind,
    id: file.id,
    items: file.problems.map((problem, at) => ({
      key: `${at}:${problem.target}`,
      text: fill(problem.kind === 'missingHeading' ? copy.linkMissingHeading : copy.linkMissingFile, { text: problem.text, target: problem.target }),
      detail: '',
    })),
  }));
}

function nameOf(place: RetiredPlace): string {
  return place.kind === 'document' ? documents[place.id] ?? place.name : place.name;
}
