import { fill } from '../../copy/es';
import { discoveries as copy } from '../../copy/discoveries';
import type { Discoveries, DiscoveryMoment, DiscoverySecret } from '../../engine/bindings';
import { type Circle, READER, type Whose, circle, held, list, nameOf, partLabel } from './discoveries';

/** The most circles one column of a line shows. */
const CIRCLES = 3;

/** What happens with one secret inside one first-level group, or still without a place. */
export interface Mark {
  /** The column, counted from 0; the one past the groups is «Sin decidir». */
  readonly column: number;
  readonly circles: readonly Circle[];
  readonly more: string;
  readonly label: string;
  /** The person and the moment a press opens. */
  readonly who: string;
  readonly pending: boolean;
  readonly at: number | null;
  /** In a work of who reads alone, a dot in place of circles. */
  readonly dot?: 'named' | 'explained' | 'used' | 'planned' | 'ask';
}

export interface Line {
  readonly secret: string;
  readonly name: string;
  readonly said: string;
  readonly unnamed: string;
  readonly marks: readonly Mark[];
  /** The stretch already told, and the dashed one still to tell, in columns. */
  readonly told: readonly [number, number] | null;
  readonly coming: readonly [number, number] | null;
}

export interface Band {
  readonly id: 'ahead' | 'behind' | 'open' | 'early' | 'missing';
  readonly title: string;
  readonly detail: string;
  readonly lines: readonly Line[];
}

function columnOf(read: Discoveries, at: number | null): number {
  return at === null ? read.groups.length : (read.parts[at]?.group ?? 0);
}

/** «5 (I)» when all happen in one part; in several, their chapters, «9 y 10»; one who only suspects, «sospecha». */
function markLabel(read: Discoveries, column: number, moments: readonly DiscoveryMoment[]): string {
  if (column === read.groups.length) return copy.pickCircle;
  const [first, ...rest] = [...new Set(moments.map((moment) => partLabel(read, moment.at)))];
  if (!rest.length) return moments.every((moment) => moment.know === 'suspects') ? copy.suspectCircle : (first ?? '');
  return list([...new Set([first ?? '', ...rest].map((label) => label.split(' ')[0] ?? ''))]);
}

function mark(read: Discoveries, column: number, moments: readonly DiscoveryMoment[]): Mark {
  const all = moments.flatMap((moment) =>
    moment.who.map((who) => circle(read, who, moment.pending ? (moment.at === null ? 'open' : 'planned') : 'done')),
  );
  all.sort((a, b) => Number(b.reader) - Number(a.reader));
  const shown = all.length > CIRCLES ? all.slice(0, CIRCLES - 1) : all;
  const opened = moments.find((moment) => moment.pending) ?? (moments[0] as DiscoveryMoment);
  return {
    column,
    circles: shown,
    more: all.length > shown.length ? fill(copy.more, { count: String(all.length - shown.length) }) : '',
    label: markLabel(read, column, moments),
    who: opened.who[0] ?? '',
    pending: opened.pending,
    at: opened.at,
  };
}

/** «Nora y Lena lo saben. Theo lo sospecha. Iris todavía no.» */
function said(read: Discoveries, secret: DiscoverySecret): string {
  if (read.readerOnly) return '';
  const people = [...new Set(secret.claims.map((claim) => claim.who))].filter((who) => who !== READER);
  const holding = (know: string | undefined): string[] =>
    people.filter((who) => held(secret, who)?.know === know).map((who) => nameOf(read, who));
  const sentence = (who: string[], one: string, many: string): string =>
    who.length ? `${fill(who.length > 1 ? many : one, { names: list(who) })}.` : '';
  const not = holding(undefined);
  return [
    sentence(holding('knows'), copy.knowsOne, copy.knowsMany),
    sentence(holding('suspects'), copy.suspectOne, copy.suspectMany),
    not.length ? fill(copy.notYet, { names: list(not) }) : '',
  ].filter(Boolean).join(' ');
}

function stretches(read: Discoveries, marks: readonly Mark[]): Pick<Line, 'told' | 'coming'> {
  const past = marks.filter((one) => !one.pending).map((one) => one.column);
  const future = marks.filter((one) => one.pending).map((one) => one.column);
  const first = Math.min(...past);
  if (!future.length) {
    const last = Math.max(...past);
    return { told: first < last ? [first, last] : null, coming: null };
  }
  const here = columnOf(read, read.here);
  return { told: first < here ? [first, here] : null, coming: [here, Math.max(...future)] };
}

export function line(read: Discoveries, index: number): Line {
  const secret = read.secrets[index] as DiscoverySecret;
  const columns = new Map<number, DiscoveryMoment[]>();
  for (const moment of read.moments.filter((one) => one.secret === index)) {
    const column = columnOf(read, moment.at);
    columns.set(column, [...(columns.get(column) ?? []), moment]);
  }
  const marks = [...columns].sort(([a], [b]) => a - b).map(([column, moments]) => mark(read, column, moments));
  return {
    secret: secret.id,
    name: secret.name,
    said: said(read, secret),
    unnamed: secret.unnamed === null ? '' : fill(copy.unnamedLine, { part: partLabel(read, secret.unnamed) }),
    marks,
    ...stretches(read, marks),
  };
}

function seen(secret: DiscoverySecret, whose: Whose): boolean {
  return whose === null || secret.claims.some((claim) => claim.who === whose);
}

/** The open secrets by where who reads stands, and those no longer hidden. */
export function bands(read: Discoveries, whose: Whose): { open: Band[]; closed: Line[] } {
  const shown = read.secrets.map((secret, index) => ({ secret, index })).filter(({ secret }) => seen(secret, whose));
  const lines = (keep: (secret: DiscoverySecret) => boolean): Line[] =>
    shown.filter(({ secret }) => keep(secret)).map(({ index }) => line(read, index));
  if (read.readerOnly) return guideBands(read, shown.map(({ index }) => index));
  const open: Band[] = [
        { id: 'ahead', title: copy.ahead, detail: copy.aheadDetail, lines: lines((one) => one.open && held(one, READER) !== undefined) },
        { id: 'behind', title: copy.behind, detail: copy.behindDetail, lines: lines((one) => one.open && held(one, READER) === undefined) },
      ];
  return { open: open.filter((band) => band.lines.length > 0), closed: lines((secret) => !secret.open) };
}

const DOTS = { named: copy.dotNamed, explained: copy.dotExplained, used: copy.dotUsed } as const;

/** One dot of a guide's line: where a part names, explains or uses it, or what is left to place. */
function dot(read: Discoveries, kind: NonNullable<Mark['dot']>, at: number | null, label: string): Mark {
  const pending = kind === 'planned' || kind === 'ask';
  return { column: columnOf(read, at), circles: [], more: '', label, who: READER, pending, at, dot: kind };
}

/** A column shows one dot: the one still to place or, else, where it is explained; what happens there is said under it. */
function stacked(marks: readonly Mark[]): Mark[] {
  const rank = (mark: Mark): number => (mark.pending ? 0 : mark.dot === 'explained' ? 1 : mark.dot === 'named' ? 2 : 3);
  return [...new Set(marks.map((mark) => mark.column))].map((column) => {
    const there = marks.filter((mark) => mark.column === column);
    const first = [...there].sort((one, other) => rank(one) - rank(other))[0] as Mark;
    return { ...first, label: [...new Set(there.map((mark) => mark.label))].join('\n') };
  });
}

function guideLine(read: Discoveries, index: number, said: string): Line {
  const secret = read.secrets[index] as DiscoverySecret;
  const marks = secret.trail.map((one) => dot(read, one.kind, one.at, DOTS[one.kind]));
  const waits = read.moments.find((moment) => moment.secret === index && moment.pending);
  if (waits && waits.at === null) marks.push(dot(read, 'ask', null, copy.pickCircle));
  else if (waits) marks.push(dot(read, 'planned', waits.at, DOTS.explained));
  const columns = marks.map((one) => one.column);
  const [first, last] = [Math.min(...columns), Math.max(...columns)];
  const waiting = secret.open && marks.length > 1;
  return {
    secret: secret.id,
    name: secret.name,
    said,
    unnamed: '',
    marks: stacked(marks),
    told: !waiting && first < last ? [first, last] : null,
    coming: waiting ? [first, last] : null,
  };
}

/** A guide's bands: what is met before it is explained, what nothing explains, what is left and what is in order. */
function guideBands(read: Discoveries, seen: readonly number[]): { open: Band[]; closed: Line[] } {
  const bandOf = (index: number): Band['id'] | 'closed' => {
    const secret = read.secrets[index] as DiscoverySecret;
    const explained = secret.trail.some((one) => one.kind === 'explained');
    if (read.looks.some((look) => look.kind === 'namedFirst' && look.secret === index)) return 'early';
    if (!explained && secret.named !== null) return 'missing';
    return secret.open ? 'open' : 'closed';
  };
  const said = (index: number): string => {
    const secret = read.secrets[index] as DiscoverySecret;
    const from = partLabel(read, secret.named);
    const explained = secret.trail.find((one) => one.kind === 'explained');
    if (bandOf(index) === 'early') return fill(copy.earlyLine, { from, to: partLabel(read, explained?.at ?? null) });
    return bandOf(index) === 'missing' ? fill(copy.namedIn, { part: from }) : '';
  };
  const lines = (id: Band['id'] | 'closed'): Line[] =>
    seen.filter((index) => bandOf(index) === id).map((index) => guideLine(read, index, said(index)));
  const missing = read.unit.feminine ? copy.missingDetailFeminine : copy.missingDetail;
  const open: Band[] = [
    { id: 'early', title: copy.early, detail: copy.earlyDetail, lines: lines('early') },
    { id: 'missing', title: copy.missing, detail: fill(missing, { noun: read.unit.noun }), lines: lines('missing') },
    { id: 'open', title: copy.open, detail: '', lines: lines('open') },
  ];
  return { open: open.filter((band) => band.lines.length > 0), closed: lines('closed') };
}
