import type { KnowsPerson, KnowsState, MapNode, WhoKnows } from '../engine/bindings';
import { initials } from './connections';

/** What someone knows, suspects or does not know of one secret when the chapter ends. */
export interface ChapterFact {
  readonly secret: string;
  readonly state: KnowsState;
  /** The part since when; none from the start. */
  readonly since: string | null;
  readonly draft: boolean;
}

export interface ChapterPerson {
  readonly id: string;
  readonly name: string;
  readonly initials: string;
  readonly facts: readonly ChapterFact[];
}

/** What is known goes first and what is not goes last, as the notes under the map's nodes. */
const ORDER = { knows: 0, suspects: 1, unaware: 2 } as const;

/**
 * Who of the people drawn in a chapter knows what at its end. Of all they know, only what has to do with it: a secret the
 * chapter names, or one they learn inside it.
 */
export function chapterKnowledge(nodes: readonly MapNode[], table: WhoKnows, inside: (part: string) => boolean): ChapterPerson[] {
  const named = new Set(nodes.map(({ root }) => root.id));
  return nodes.flatMap((node) => {
    const person = table.people.find((one) => one.id === node.root.id);
    if (!person) return [];
    const facts = node.facts.flatMap((fact) => {
      const secret = table.secrets.find((one) => one.id === fact.rootId);
      const cell = secret?.cells.find((one) => one.who === person.id);
      if (!secret || !cell) return [];
      const here = named.has(secret.id) || (cell.sinceId !== null && inside(cell.sinceId));
      return here ? [{ secret: secret.name, state: cell.state, since: cell.since, draft: cell.draft }] : [];
    }).sort((a, b) => ORDER[a.state] - ORDER[b.state]);
    return [{ id: person.id, name: shortName(person, table.people), initials: initials(person.name), facts }];
  });
}

/** The first name alone, unless two people share it. */
function shortName(person: KnowsPerson, people: readonly KnowsPerson[]): string {
  const first = person.name.split(' ')[0] ?? person.name;
  return people.filter((one) => one.name.split(' ')[0] === first).length > 1 ? person.name : first;
}
