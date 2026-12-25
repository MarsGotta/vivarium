import type { KnowsMoment, KnowsPerson } from '../engine/bindings';

/** The most columns the table shows before «N personajes más». */
export const COLUMNS = 6;

/** An episode in the bar above the table. */
export interface Episode {
  readonly id: string;
  readonly label: string;
  /** The last of its parts: the moment a press on it stands at. */
  readonly last: string;
  /** Past the chosen moment, at it or still to come. */
  readonly tense: 0 | 1 | 2;
}

export function episodes(moments: readonly KnowsMoment[], chosen: string | null): Episode[] {
  const at = moments.findIndex((moment) => moment.id === chosen);
  const current = moments[at];
  const groups = [...new Set(moments.map((moment) => moment.groupId))];
  return groups.map((id) => {
    const inside = moments.filter((moment) => moment.groupId === id);
    const here = current?.groupId === id;
    const before = moments.indexOf(inside.at(-1) as KnowsMoment) < at;
    const number = inside[0]?.group ?? '';
    return {
      id,
      label: here ? `${number} · ${current.label}` : number,
      last: inside.at(-1)?.id ?? '',
      tense: here ? 1 : before ? 2 : 0,
    };
  });
}

export function initials(name: string): string {
  const words = name.split(/\s+/u).filter(Boolean);
  const letters = words.length > 1 ? words.slice(0, 2).map((word) => word.charAt(0)) : [name.slice(0, 2)];
  return letters.join('').toLocaleUpperCase('es');
}

/** The first name alone, unless two people share it. */
export function shortName(person: KnowsPerson, people: readonly KnowsPerson[]): string {
  const first = person.name.split(' ')[0] ?? person.name;
  return people.filter((one) => one.name.split(' ')[0] === first).length > 1 ? person.name : first;
}
