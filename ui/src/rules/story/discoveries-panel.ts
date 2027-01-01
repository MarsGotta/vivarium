import { fill } from '../../copy/es';
import { discoveries as copy } from '../../copy/discoveries';
import type { Discoveries, DiscoveryClaim, DiscoverySecret, Stands } from '../../engine/bindings';
import { READER, happens, held, list, nameOf, names, partLabel } from './discoveries';

/** How many of the parts to come the panel offers before «Ver más partes». */
export const NEXT = 4;

/** One place the moment can go. */
export interface Choice {
  readonly part: number;
  readonly id: string;
  readonly label: string;
  readonly text: string;
  readonly on: boolean;
}

export function planned(secret: DiscoverySecret, who: string): DiscoveryClaim | undefined {
  return secret.claims.find((claim) => claim.who === who && claim.planned !== null);
}

/** What else is found out in a part, besides this secret's own moment. */
function also(read: Discoveries, secret: DiscoverySecret, who: string, at: number): string {
  return read.moments
    .filter((moment) => moment.pending && moment.at === at)
    .filter((moment) => !(read.secrets[moment.secret] === secret && moment.who.includes(who)))
    .map((moment) => {
      const other = read.secrets[moment.secret] as DiscoverySecret;
      if (other !== secret) return fill(copy.hereSecret, { secret: other.name });
      return moment.who[0] === READER ? copy.hereReader : fill(copy.hereLearns, { name: names(read, moment.who) });
    })
    .join(' ');
}

/** The parts not yet published from where she writes on, and the one chosen wherever it is. */
export function choices(
  read: Discoveries,
  { secret, who, all }: { secret: DiscoverySecret; who: string; all: boolean },
  summaries: ReadonlyMap<string, string>,
): { choices: Choice[]; more: boolean } {
  const chosen = planned(secret, who)?.planned?.at ?? null;
  const from = read.here ?? 0;
  const ahead = read.parts.map((part, at) => ({ part, at })).filter(({ part, at }) => at >= from && !part.published);
  const shown = all ? read.parts.map((part, at) => ({ part, at })) : ahead.filter(({ at }, index) => index < NEXT || at === chosen);
  return {
    more: !all && shown.length < read.parts.length,
    choices: shown.map(({ part, at }) => ({
      part: at,
      id: part.id,
      label: part.label,
      text: [summaries.get(part.id) ?? '', also(read, secret, who, at)].filter(Boolean).join(' '),
      on: at === chosen,
    })),
  };
}

export interface Heading {
  readonly title: string;
  readonly says: string;
  readonly ask: string;
}

export function heading(read: Discoveries, secret: DiscoverySecret, who: string, know: Stands): Heading {
  const suspects = know === 'suspects';
  const says = who === READER
    ? suspects ? copy.stageReaderSuspects : copy.stageReader
    : fill(suspects ? copy.stageSuspects : copy.stageLearns, { name: nameOf(read, who) });
  let ask: string = suspects ? copy.askSuspects : copy.askLearns;
  if (who === READER && !suspects) ask = read.readerOnly ? copy.askExplain : copy.askReader;
  return { title: secret.name, says, ask };
}

export interface Told {
  readonly part: string;
  readonly at: number | null;
  readonly who: readonly string[];
  readonly know: Stands;
  readonly says: string;
  readonly draft: boolean;
  readonly sentence: string;
}

/** What has already happened with a secret, the oldest first; who had it before the work, at the top. */
export function soFar(read: Discoveries, secret: DiscoverySecret): Told[] {
  const found = new Map<string, DiscoveryClaim[]>();
  for (const claim of secret.claims.filter((one) => one.know && (one.always || one.since !== null))) {
    const key = `${claim.since ?? -1}|${claim.know}`;
    found.set(key, [...(found.get(key) ?? []), claim]);
  }
  return [...found.values()]
    .sort((a, b) => (a[0]?.since ?? -1) - (b[0]?.since ?? -1))
    .map((claims) => {
      const first = claims[0] as DiscoveryClaim;
      const who = claims.map((claim) => claim.who);
      const say = first.know === 'knows' ? copy.knowsMany : copy.suspectMany;
      const one = first.know === 'knows' ? copy.knowsOne : copy.suspectOne;
      return {
        part: partLabel(read, first.since),
        at: first.since,
        who,
        know: first.know as Stands,
        says: fill(who.length > 1 ? say : one, { names: names(read, who) }),
        draft: first.since !== null && first.since === read.here,
        sentence: first.always ? copy.always : (claims.find((claim) => claim.sentence)?.sentence ?? ''),
      };
    });
}

export interface Coming {
  readonly who: string;
  readonly part: string;
  readonly says: string;
  readonly action: string;
}

export function toCome(read: Discoveries, secret: DiscoverySecret): Coming[] {
  return secret.claims
    .filter((claim) => claim.planned !== null)
    .sort((a, b) => (a.planned?.at ?? Number.MAX_SAFE_INTEGER) - (b.planned?.at ?? Number.MAX_SAFE_INTEGER))
    .map((claim) => {
      const at = claim.planned?.at ?? null;
      return {
        who: claim.who,
        part: partLabel(read, at),
        says: happens(read, claim.planned?.know ?? 'knows', [claim.who]).replace(/\.$/u, ''),
        action: at === null ? copy.choose : copy.change,
      };
    });
}

/** Those a new moment can be about: everyone the work has, but who already knows it or waits for it. */
export function candidates(secret: DiscoverySecret | undefined, people: readonly { id: string; name: string }[]): string[] {
  const everyone = [READER, ...people.map((one) => one.id)];
  if (!secret) return everyone;
  return everyone.filter((who) => held(secret, who)?.know !== 'knows' && !planned(secret, who));
}

export { list };
