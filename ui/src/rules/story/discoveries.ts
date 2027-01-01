import { fill } from '../../copy/es';
import { discoveries as copy } from '../../copy/discoveries';
import type { Discoveries, DiscoveryClaim, DiscoveryLook, DiscoveryMoment, DiscoverySecret, Stands } from '../../engine/bindings';

export const READER = 'reader';

/** Whom she looks at: everybody, or one person (the reader is one). */
export type Whose = string | null;

/** A round mark: initials, or the book of who reads; hollow when it has not happened. */
export interface Circle {
  readonly id: string;
  readonly text: string;
  readonly reader: boolean;
  readonly tone: 'done' | 'planned' | 'open';
}

export function initials(name: string): string {
  const words = name.split(/\s+/u).filter(Boolean);
  const letters = words.length > 1 ? words.slice(0, 2).map((word) => word.charAt(0)) : [name.slice(0, 2)];
  return letters.join('').toLocaleUpperCase('es');
}

/** The first name alone, unless two people share it. */
export function nameOf(read: Discoveries, who: string): string {
  if (who === READER) return copy.reader;
  const name = read.people.find((one) => one.id === who)?.name ?? who;
  const first = name.split(' ')[0] ?? name;
  return read.people.filter((one) => one.name.split(' ')[0] === first).length > 1 ? name : first;
}

export function list(words: readonly string[]): string {
  return words.length < 2 ? words.join('') : `${words.slice(0, -1).join(', ')}${copy.and}${words.at(-1) ?? ''}`;
}

/** Several people in one sentence: who reads comes last, and in lower case unless alone. */
export function names(read: Discoveries, who: readonly string[]): string {
  const ordered = [...who.filter((one) => one !== READER), ...who.filter((one) => one === READER)];
  return list(ordered.map((one, at) => (one === READER && at > 0 ? copy.readerInside : nameOf(read, one))));
}

export function circle(read: Discoveries, who: string, tone: Circle['tone']): Circle {
  const person = read.people.find((one) => one.id === who);
  return { id: who, text: who === READER ? '' : initials(person?.name ?? who), reader: who === READER, tone };
}

/** The reader's circle goes first. */
export function circles(read: Discoveries, who: readonly string[], tone: Circle['tone']): Circle[] {
  return [...who].sort((a, b) => Number(b === READER) - Number(a === READER)).map((one) => circle(read, one, tone));
}

export function partLabel(read: Discoveries, at: number | null): string {
  return at === null ? '' : (read.parts[at]?.label ?? '');
}

/** «6 · La marea baja»: the first level a part is in. */
export function groupLine(read: Discoveries, at: number): string {
  const group = read.groups[read.parts[at]?.group ?? -1];
  if (!group) return '';
  return group.title ? `${group.label} · ${group.title}` : group.name;
}

/** «Theo se entera.», as a sentence says what happens. */
export function happens(read: Discoveries, know: Stands, who: readonly string[]): string {
  if (read.readerOnly && know === 'knows') return copy.explained;
  if (who.length > 1) return fill(know === 'knows' ? copy.learnsMany : copy.suspectsMany, { names: names(read, who) });
  if (who[0] === READER && know === 'knows') return copy.readerLearns;
  return fill(know === 'knows' ? copy.learns : copy.suspects, { name: nameOf(read, who[0] ?? '') });
}

/** What the person holds today, knowing before suspecting. */
export function held(secret: DiscoverySecret, who: string): DiscoveryClaim | undefined {
  const theirs = secret.claims.filter((claim) => claim.who === who && claim.know && (claim.since !== null || claim.always));
  return theirs.find((claim) => claim.know === 'knows') ?? theirs[0];
}

function knowing(secret: DiscoverySecret, know: Stands): string[] {
  return [...new Set(secret.claims.map((claim) => claim.who))].filter((who) => who !== READER && held(secret, who)?.know === know);
}

function sinceLabel(read: Discoveries, claim: DiscoveryClaim | undefined): string {
  return claim?.since === null || claim === undefined ? '' : partLabel(read, claim.since);
}

/** Why a moment to come matters: the distance to who reads. */
export function why(read: Discoveries, secret: DiscoverySecret, who: string): string {
  if (read.readerOnly) {
    return secret.unnamed === null ? '' : fill(copy.unnamedLine, { part: partLabel(read, secret.unnamed) });
  }
  if (who === READER) return readerWhy(read, secret);
  const own = held(secret, who);
  if (own?.since != null) return fill(copy.suspectedSince, { part: sinceLabel(read, own) });
  const reader = held(secret, READER);
  if (!reader) return copy.neither;
  return reader.since === null ? '' : fill(copy.awaits, { part: sinceLabel(read, reader) });
}

function readerWhy(read: Discoveries, secret: DiscoverySecret): string {
  const knows = knowing(secret, 'knows');
  const said = knows.length
    ? fill(knows.length > 1 ? copy.knowsMany : copy.knowsOne, { names: names(read, knows) })
    : copy.nobody;
  return secret.unnamed === null ? `${said}.` : `${said}; ${fill(copy.unnamed, { part: partLabel(read, secret.unnamed) })}`;
}

export interface Row {
  readonly key: string;
  readonly secret: string;
  readonly who: readonly string[];
  readonly know: Stands;
  readonly at: number | null;
  readonly pending: boolean;
  readonly part: string;
  readonly draft: boolean;
  readonly circles: readonly Circle[];
  readonly title: string;
  readonly bold: string;
  readonly text: string;
  readonly group: string;
  readonly ask: boolean;
  /** «Ir a 5 (II)»: where a name was last said, on the row of what who reads is about to find out. */
  readonly gone: { readonly part: number; readonly go: string } | null;
}

/** In a guide, what has no place yet is what still has to be explained. */
function unexplained(read: Discoveries, moment: DiscoveryMoment): boolean {
  return read.readerOnly && moment.pending && moment.at === null && moment.know === 'knows';
}

function rowText(read: Discoveries, secret: DiscoverySecret, moment: DiscoveryMoment): string {
  const who = moment.who[0] ?? '';
  if (unexplained(read, moment) && secret.named !== null) return fill(copy.namedIn, { part: partLabel(read, secret.named) });
  if (moment.was) return fill(copy.was, { part: moment.was });
  if (moment.pending) return why(read, secret, who);
  if (moment.when !== 'now') return '';
  return secret.claims.find((claim) => claim.since === moment.at && moment.who.includes(claim.who))?.sentence ?? '';
}

export function row(read: Discoveries, moment: DiscoveryMoment): Row {
  const secret = read.secrets[moment.secret] as DiscoverySecret;
  const tone = moment.pending ? (moment.at === null ? 'open' : 'planned') : 'done';
  return {
    key: `${secret.id}|${moment.who.join(',')}|${moment.know}|${moment.at ?? ''}|${moment.pending}`,
    secret: secret.id,
    who: moment.who,
    know: moment.know,
    at: moment.at,
    pending: moment.pending,
    part: partLabel(read, moment.at),
    draft: moment.at !== null && moment.at === read.here,
    circles: circles(read, moment.who, tone),
    title: secret.name,
    bold: unexplained(read, moment) ? copy.notExplained : happens(read, moment.know, moment.who),
    text: rowText(read, secret, moment),
    group: moment.at === null ? '' : groupLine(read, moment.at),
    ask: moment.at === null,
    gone: secret.unnamed !== null && moment.pending && moment.who.includes(READER)
      ? { part: secret.unnamed, go: fill(copy.goTo, { part: partLabel(read, secret.unnamed) }) }
      : null,
  };
}

export interface Group {
  readonly id: 'past' | 'now' | 'coming' | 'undecided';
  readonly title: string;
  readonly rows: readonly Row[];
}

function shows(who: readonly string[], whose: Whose): boolean {
  return whose === null || who.includes(whose);
}

export function groups(read: Discoveries, whose: Whose): Group[] {
  const rows = (when: DiscoveryMoment['when']): Row[] =>
    read.moments.filter((moment) => moment.when === when && shows(moment.who, whose)).map((moment) => row(read, moment));
  const past = rows('past');
  const all: Group[] = [
    { id: 'past', title: fill(read.readerOnly ? copy.pastReader : copy.past, { count: String(past.length) }), rows: past },
    { id: 'now', title: copy.now, rows: rows('now') },
    { id: 'coming', title: copy.coming, rows: rows('coming') },
    { id: 'undecided', title: copy.undecided, rows: rows('undecided') },
  ];
  return all.filter((group) => group.rows.length > 0);
}

/** One thing «Para mirar» says, and where it takes her. */
export interface Glance {
  readonly key: string;
  readonly fact: string;
  readonly kind: DiscoveryLook['kind'];
  readonly secret: string;
  readonly who: string;
  readonly know: Stands;
  readonly at: number;
  readonly part: string;
  /** The branch of that part. */
  readonly partId: string;
  readonly circles: readonly Circle[];
  readonly title: string;
  readonly bold: string;
  readonly text: string;
  /** In a work of who reads alone, a name that comes early offers to go there, and the rest is in the panel. */
  readonly go: boolean;
  readonly published: boolean;
}

function glanceWords(read: Discoveries, look: DiscoveryLook): Pick<Glance, 'bold' | 'text'> {
  const who = nameOf(read, look.who ?? READER);
  if (look.kind === 'published') {
    return { bold: fill(copy.publishedAsk, { name: who }), text: copy.publishedDetail };
  }
  if (look.kind === 'namedFirst') {
    return { bold: copy.namedEarly, text: fill(copy.explainedIn, { part: partLabel(read, look.other) }) };
  }
  return { bold: fill(copy.knowsFirst, { name: who }), text: fill(copy.learnsIn, { part: partLabel(read, look.at) }) };
}

export function glances(read: Discoveries, whose: Whose): Glance[] {
  return read.looks
    .filter((look) => whose === null || (look.who ?? READER) === whose)
    .map((look) => {
      const secret = read.secrets[look.secret] as DiscoverySecret;
      const who = look.who ?? READER;
      return {
        key: look.key,
        fact: look.fact,
        kind: look.kind,
        secret: secret.id,
        who,
        know: look.know,
        at: look.at,
        part: partLabel(read, look.at),
        partId: read.parts[look.at]?.id ?? '',
        circles: circles(read, [who], 'planned'),
        title: secret.name,
        ...glanceWords(read, look),
        go: read.readerOnly && look.kind === 'namedFirst',
        published: look.kind === 'published',
      };
    });
}

/** «… sale en 1.2 y no se explica hasta 2.2.», wherever it is said; with `part`, only what is named in that one. */
export interface EarlyName {
  readonly look: DiscoveryLook;
  readonly name: string;
  /** What follows the name: « sale en 1.2 y no se explica hasta 2.2.» */
  readonly rest: string;
  /** «El compost sale en 1.2 y se explica en 2.2.» */
  readonly whole: string;
  readonly part: string;
}

/** «1.2» of «1.2 · Agua y sal»: the number says it; a part with none is called by its title. */
export function numberOf(read: Discoveries, at: number | null): string {
  const label = read.parts[at ?? -1]?.label ?? '';
  const [first = ''] = label.split(' · ');
  return /^(\d|[IVXLC]+\b)/.test(first) ? first : label;
}

export function namedEarly(read: Discoveries, part: string | null): EarlyName[] {
  return read.looks
    .filter((look) => look.kind === 'namedFirst' && (part === null || read.parts[look.at]?.id === part))
    .map((look) => {
      const name = read.secrets[look.secret]?.name ?? '';
      const where = { name, from: numberOf(read, look.at), to: numberOf(read, look.other) };
      return { look, name, rest: fill(copy.namedUntil, where), whole: fill(copy.namedAndExplained, where), part: read.parts[look.at]?.id ?? '' };
    });
}
