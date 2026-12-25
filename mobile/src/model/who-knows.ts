// «Quién sabe qué» (P22) on the phone: the desktop's table (`WhoKnows`) told as cards, one for each secret or for each person,
// with the desktop's words. Those who do not know are told together, as the board does.
import type { KnowsCell, KnowsPerson, WhoKnows } from '@engine/bindings';
import { es } from '@ui/copy/es';
import { shortName } from '../../../ui/src/rules/who-knows';

export type KnowsBy = 'secret' | 'person';

export interface KnowsRow {
  /** The cross the row opens; none for the row that tells several who do not know. */
  readonly cross: { secret: string; who: string } | null;
  readonly name: string;
  readonly mark: KnowsCell['state'];
  readonly says: string;
  /** The row of those who do not know: pressing it shows each. */
  readonly more?: boolean;
}

export interface KnowsCard {
  readonly id: string;
  readonly title: string;
  readonly rows: readonly KnowsRow[];
}

const words = es.whoKnows;
/** The board's words for several at once, which the desktop's table never needs. */
export const many = { andMore: '{name} y {count} más', unaware: 'no lo saben' } as const;

function says(cell: KnowsCell): string {
  const draft = cell.draft ? ` · ${words.draft}` : '';
  if (cell.state === 'unaware') return words.unaware.toLocaleLowerCase('es');
  if (cell.state === 'suspects') return `${words.suspects.toLocaleLowerCase('es')}${cell.since ? ` · ${cell.since}` : ''}${draft}`;
  return `${cell.since ? `desde ${cell.since}` : words.always}${draft}`;
}

/** One row for each that knows or suspects, and one for the rest, unless the card is open. */
function rows(entries: readonly { cell: KnowsCell; name: string; secret: string }[], open: boolean): KnowsRow[] {
  const row = ({ cell, name, secret }: (typeof entries)[number]): KnowsRow => ({ cross: { secret, who: cell.who }, name, mark: cell.state, says: says(cell) });
  const told = entries.filter((entry) => entry.cell.state !== 'unaware');
  const rest = entries.filter((entry) => entry.cell.state === 'unaware');
  if (open || rest.length < 2) return [...told, ...rest].map(row);
  const first = rest[0]!;
  return [...told.map(row), { cross: null, more: true, mark: 'unaware', says: many.unaware, name: many.andMore.replace('{name}', first.name).replace('{count}', String(rest.length - 1)) }];
}

export function knowsCards(table: WhoKnows, by: KnowsBy, open: ReadonlySet<string>): KnowsCard[] {
  const name = (person: KnowsPerson) => shortName(person, table.people);
  if (by === 'secret') {
    const people = new Map(table.people.map((person) => [person.id, name(person)]));
    return table.secrets.map((secret) => ({
      id: secret.id,
      title: secret.name,
      rows: rows(secret.cells.map((cell) => ({ cell, secret: secret.id, name: people.get(cell.who) ?? '' })), open.has(secret.id)),
    }));
  }
  return table.people.map((person) => ({
    id: person.id,
    title: person.name,
    rows: rows(
      table.secrets.flatMap((secret) => {
        const cell = secret.cells.find((one) => one.who === person.id);
        return cell ? [{ cell, secret: secret.id, name: secret.name }] : [];
      }),
      open.has(person.id),
    ).map((row) => (row.more ? { ...row, says: words.unaware.toLocaleLowerCase('es') } : row)),
  }));
}
