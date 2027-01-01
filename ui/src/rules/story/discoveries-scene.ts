// What «Preparar», open, says of what is found out around one part (P5): who keeps what quiet, what each one believes or
// suspects, what they all know and what happens here. In a work of who reads alone: what they know, learn and do not know yet.
import { discoveries as copy } from '../../copy/discoveries';
import type { Discoveries, DiscoveryClaim, DiscoverySecret, RootCatalogue } from '../../engine/bindings';
import { READER, happens, list, nameOf, names } from './discoveries';

/** A root she can open, or words of her own with no root behind. */
export interface SceneItem {
  readonly text: string;
  readonly root: string | null;
}

/** One line of the card: its heading («Nora calla») and what it is about. */
export interface SceneLine {
  readonly heading: string;
  readonly items: readonly SceneItem[];
}

export interface SceneSection {
  readonly title: string;
  readonly lines: readonly SceneLine[];
}

const put = (words: string, values: Readonly<Record<string, string>>): string =>
  words.replace(/\{(\w+)\}/g, (_, key: string) => values[key] ?? '');

/** What a person holds as the part begins: what happened before it. */
function before(secret: DiscoverySecret, who: string, at: number): DiscoveryClaim | undefined {
  const theirs = secret.claims.filter((claim) => claim.who === who && claim.know && (claim.always || (claim.since !== null && claim.since < at)));
  return theirs.find((claim) => claim.know === 'knows') ?? theirs[0];
}

function believed(secret: DiscoverySecret, who: string): string {
  return secret.claims.find((claim) => claim.who === who && claim.believes)?.believes ?? '';
}

interface Gathered {
  readonly keeps: Map<string, SceneItem[]>;
  readonly believes: Map<string, SceneItem[]>;
  readonly suspects: Map<string, SceneItem[]>;
  readonly shared: SceneItem[];
}

function add(to: Map<string, SceneItem[]>, who: string, what: SceneItem): void {
  to.set(who, [...(to.get(who) ?? []), what]);
}

const item = (secret: DiscoverySecret): SceneItem => ({ text: secret.name, root: secret.id });

/** One secret among those of the scene: it only says something when it changes what they would say. */
function gather(found: Gathered, secret: DiscoverySecret, cast: readonly string[], at: number): void {
  const knows = cast.filter((who) => before(secret, who, at)?.know === 'knows');
  const rest = cast.filter((who) => !knows.includes(who));
  if (knows.length === cast.length && cast.length > 1) {
    found.shared.push(item(secret));
    return;
  }
  for (const who of knows) if (rest.length) add(found.keeps, who, item(secret));
  for (const who of rest) {
    if (before(secret, who, at)?.know === 'suspects') add(found.suspects, who, item(secret));
    if (knows.length && believed(secret, who)) add(found.believes, who, { text: believed(secret, who), root: null });
  }
}

/** What is found out in the part, as each moment says it. */
export function foundIn(read: Discoveries, at: number): string[] {
  return read.moments
    .filter((moment) => moment.at === at)
    .map((moment) => `${happens(read, moment.know, moment.who).replace(/\.$/u, '')} · ${read.secrets[moment.secret]?.name ?? ''}`);
}

/** «Theo lo sospecha | Las cartas»: one line for each moment of the part. */
function hereLines(read: Discoveries, at: number): SceneLine[] {
  return read.moments
    .filter((moment) => moment.at === at)
    .map((moment) => {
      const words = moment.who.length > 1 ? copy.suspectMany : copy.suspectOne;
      const heading = moment.know === 'suspects'
        ? put(words, { names: names(read, moment.who) })
        : happens(read, moment.know, moment.who).replace(/\.$/u, '');
      return { heading, items: [item(read.secrets[moment.secret] as DiscoverySecret)] };
    });
}

/** What each one of the scene holds, person by person, and last what they all know. */
function peopleLines(read: Discoveries, at: number, cast: readonly string[]): SceneLine[] {
  const found: Gathered = { keeps: new Map(), believes: new Map(), suspects: new Map(), shared: [] };
  for (const secret of read.secrets) gather(found, secret, cast, at);
  const kinds = [[found.keeps, copy.scene.keeps], [found.believes, copy.scene.believes], [found.suspects, copy.scene.suspects]] as const;
  const each = cast.flatMap((who) =>
    kinds.map(([map, words]) => ({ heading: put(words, { name: nameOf(read, who) }), items: map.get(who) ?? [] })));
  return [...each, { heading: put(copy.scene.know, { names: names(read, cast) }), items: found.shared }]
    .filter((line) => line.items.length > 0);
}

function sceneTitle(read: Discoveries, cast: readonly string[]): string {
  const everyone = list(cast.map((who) => nameOf(read, who)));
  return cast.length === 2 ? put(copy.scene.between, { names: everyone }) : everyone;
}

/** Someone of the scene, whether or not any secret lists them. */
export interface SceneCast {
  readonly id: string;
  readonly name: string;
}

/** The roots of the scene, from the names the preparation gives. */
export function castNamed(catalogue: RootCatalogue | undefined, names: readonly string[]): SceneCast[] {
  const named = new Set(names);
  return (catalogue?.roots ?? []).filter((root) => named.has(root.name)).map(({ id, name }) => ({ id, name }));
}

/** The card for a scene with these people; empty when there is nothing to say. */
export function sceneOf(found: Discoveries, at: number, cast: readonly SceneCast[]): SceneSection[] {
  const listed = new Set(found.people.map((one) => one.id));
  const read = { ...found, people: [...found.people, ...cast.filter((one) => !listed.has(one.id))] };
  const ids = cast.map((one) => one.id);
  return [
    { title: sceneTitle(read, ids), lines: peopleLines(read, at, ids) },
    { title: copy.scene.here, lines: hereLines(read, at) },
  ].filter((section) => section.lines.length > 0);
}

/** The card of a work that speaks only of who reads. */
export function readerScene(read: Discoveries, at: number): SceneSection[] {
  const known = (secret: DiscoverySecret): boolean => before(secret, READER, at) !== undefined;
  const learns = new Set(read.moments.filter((moment) => moment.at === at).map((moment) => read.secrets[moment.secret]));
  const lines = [
    { heading: copy.scene.already, items: read.secrets.filter(known).map(item) },
    { heading: copy.scene.learns, items: read.secrets.filter((secret) => learns.has(secret)).map(item) },
    { heading: copy.scene.notYet, items: read.secrets.filter((secret) => !known(secret) && !learns.has(secret)).map(item) },
  ].filter((line) => line.items.length > 0);
  return lines.length ? [{ title: put(copy.scene.reader, { part: read.parts[at]?.label ?? '' }), lines }] : [];
}
