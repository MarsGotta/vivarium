// Plain TypeScript, no framework: what the page of a root shows of its file and its template (P6). The Mac, the iPhone and the
// iPad draw it from here.
import { agree, es, fill } from '../../copy/es';
import { say } from '../../copy/words';
import type { BranchNode, IncomingKnowledge, LabelView, PropertyValueView, PropertyView, RootSummary, RootType, TemplatePropertyView, UsedProperty } from '../../engine/bindings';
import { relationLabel } from './connections';
import { type Since, emptyValue, filled, inOrder, joinedBy, kindOf, latest, plainName, referenceTo, resolvePath, sameName, sinceOf, words } from './properties';
import { lowerFirst } from '../phrases';
import type { RootWrite } from './root-writes';

/** A row of the page: a property of the root, or one its template marks, not written yet. */
export interface RootRow {
  readonly property: PropertyView;
  readonly written: boolean;
  /** Whether the template of the root proposes it; otherwise it is only this root's. */
  readonly template: TemplatePropertyView | null;
}

type Named = Pick<RootSummary, 'id' | 'name'>;

/**
 * The properties that show: those written that say something (or that `shown` keeps in sight), and those of the template that
 * are awaited, in the template's order, which is the order of every root of it (E144).
 */
export function rowsOf(
  written: readonly PropertyView[],
  template: readonly TemplatePropertyView[],
  shown: (property: PropertyView) => boolean,
  awaited: readonly string[] = [],
): RootRow[] {
  const of = (name: string): TemplatePropertyView | null => template.find((one) => sameName(one.name, name)) ?? null;
  const own = written.filter((property) => shown(property)).map((property) => ({ property, written: true, template: of(property.name) }));
  const extra = template.filter((one) => awaited.some((name) => sameName(name, one.name)) && !written.some((property) => sameName(property.name, one.name)))
    .map((one) => ({ property: { name: one.name, holds: one.holds, values: [], options: [] }, written: false, template: one }));
  return inTemplateOrder([...own, ...extra], template);
}

/** What is only this root's follows the template's, as the file has it. */
export function inTemplateOrder(rows: readonly RootRow[], template: readonly TemplatePropertyView[]): RootRow[] {
  const at = (row: RootRow): number => (row.template ? template.indexOf(row.template) : template.length);
  return [...rows].sort((left, right) => at(left) - at(right));
}

/** The icon a kind marks its roots with; none for people, who show their initials. */
export function kindIcon(kind: RootType | null | undefined): string | null {
  if (!kind) return null;
  return kind.avatar ?? (kind.relationMember ? null : kind.icon);
}

/** A property shows when it says something, when she just added it, or on a root just made. */
export function shownProperty(property: PropertyView, opened: ReadonlySet<string>, fresh: boolean): boolean {
  return filled(property) || opened.has(plainName(property.name)) || fresh;
}

/** What the template proposes that the root does not say yet. */
export function missingOf(template: readonly TemplatePropertyView[], rows: readonly RootRow[]): TemplatePropertyView[] {
  return template.filter((one) => !rows.some((row) => sameName(row.property.name, one.name)));
}

/** The properties other roots use that this one does not have and its template does not propose. */
export function othersOf(used: readonly UsedProperty[], rows: readonly RootRow[], template: readonly TemplatePropertyView[]): UsedProperty[] {
  return used.filter((one) => !rows.some((row) => sameName(row.property.name, one.name)) && !template.some((own) => sameName(own.name, one.name)));
}

/** A new property's name as it is written: its first letter capital. */
export function propertyName(typed: string): string {
  const name = typed.trim();
  return name.charAt(0).toLocaleUpperCase('es') + name.slice(1);
}

/** What one written value of a property that holds roots is: a root, a name left in words, or a link to a root that is gone. */
export interface Linked {
  readonly written: string;
  readonly id: string | null;
  readonly name: string;
  readonly gone: boolean;
}

/** The name a lost link keeps: its file's name, as words. */
function nameOfPath(path: string): string {
  const stem = path.split('/').at(-1)?.replace(/\.md$/, '') ?? path;
  const read = stem.replaceAll('-', ' ');
  return read.charAt(0).toLocaleUpperCase('es') + read.slice(1);
}

export function linksOf(from: string, written: readonly string[], roots: readonly Named[]): Linked[] {
  return written.filter((word) => word !== '').map((one) => {
    if (!one.endsWith('.md')) return { written: one, id: null, name: one, gone: false };
    const id = resolvePath(from, one);
    const found = roots.find((root) => root.id === id);
    return found ? { written: one, id: found.id, name: found.name, gone: false } : { written: one, id: null, name: nameOfPath(one), gone: true };
  });
}

/** The name of the root a file names by its path, or «Quien lee», or the path when there is no such root. */
export function namedIn(from: string, reference: string, roots: readonly Named[]): string {
  if (reference === 'reader') return es.rootPage.properties.reader;
  const id = resolvePath(from, reference);
  return roots.find((root) => root.id === id)?.name ?? reference;
}

/**
 * The words that name one text of the work, with their article: the name its species gives its last level, never the type
 * of the node that happens to come first.
 */
export function wordsOfPart(): { article: string; other: string; noun: string } {
  return { article: say('[=unit:un|una]'), other: say('[=unit:otro|otra]'), noun: say('{=unit}') };
}

/** «Dos propiedades no se entienden», counted in words while they are few. */
export function unreadHeading(count: number): string {
  const copy = es.roots.unread;
  if (count === 1) return copy.one;
  return count === 2 ? copy.two : fill(copy.many, { count: String(count) });
}

/**
 * What a page calls its root in a sentence: the alias its name begins with, as whole words, and otherwise the whole name,
 * so that the page and its buttons say the same one.
 */
export function shortNameOf(name: string, aliases: readonly string[]): string {
  return aliases.find((alias) => name === alias || name.startsWith(`${alias} `)) ?? name;
}

export function lastPart(nodes: readonly BranchNode[]): BranchNode | null {
  return nodes.filter((node) => !node.container && !node.level.holdsPlan).at(-1) ?? null;
}

/** «Desde desde siempre», «Desde 8 (III)» or «Desde una parte que ya no está»: what the control of «Desde cuándo» says. */
export function sinceLabel(since: Since): string {
  if (since.kind === 'always') return es.rootPage.since.always;
  if (since.kind === 'branch') return fill(es.rootPage.since.from, { where: since.node.code });
  return fill(es.rootPage.since.gone, wordsOfPart());
}

/** The values as the detail lists them: the latest first. */
export function latestFirst(root: string, property: PropertyView, nodes: readonly BranchNode[]): { value: PropertyValueView; index: number }[] {
  return inOrder(root, property.values, nodes).reverse().map(({ value, index }) => ({ value, index }));
}

/** One value on the detail of a property: where it is in the file, none while it is not written yet, and what it says. */
export interface ValueCard {
  readonly index: number | null;
  readonly value: PropertyValueView;
}

/** The values, the latest first; a new one she is writing, and one to write on when there is none, stand above them. */
export function valueCards(root: string, property: PropertyView, nodes: readonly BranchNode[], draft: { readonly since: string | null } | null): ValueCard[] {
  const ordered: ValueCard[] = latestFirst(root, property, nodes);
  const waiting = draft ?? (ordered.length ? null : { since: null });
  const said = waiting && ordered.some((card) => card.value.since === waiting.since);
  return waiting && !said ? [{ index: null, value: emptyValue({ since: waiting.since }) }, ...ordered] : ordered;
}

/** What is said under a property's name of where it lives: the template that proposes it, or this root alone. */
export function livesIn(template: string | null, root: string): string {
  return template === null ? fill(es.rootPage.properties.onlyOfRoot, { name: root }) : fill(es.rootPage.properties.ofTemplate, { template });
}

/** «Desde 8 (III) · antes, una ranchera azul»: only for a property that says one thing at a time. */
export function sinceLine(root: string, property: PropertyView, nodes: readonly BranchNode[], roots: readonly Named[]): { text: string; draft: boolean } | null {
  const [top] = latest(root, property, nodes);
  const kind = kindOf(property.holds);
  if (!top || kind === 'who-knows' || kind === 'text-per-root' || top.now.since.kind === 'always') return null;
  const said = (text: string): string => (kind === 'root' ? linksOf(root, text.split(', '), roots).map((link) => link.name).join(', ') : text);
  const before = top.before ? ` · ${fill(es.rootPage.since.before, { value: lowerFirst(said(words(top.before.value))) })}` : '';
  return { text: `${sinceLabel(top.now.since)}${before}`, draft: top.now.since.kind === 'branch' && top.now.since.draft };
}

/** «Desde 7 (II) · antes, «…»»: since when the words of a relation hold, and what they were before. */
export function relationSince(root: string, labels: readonly LabelView[], nodes: readonly BranchNode[]): string | null {
  const values = labels.map((one) => emptyValue({ words: [one.value], since: one.since, branch: one.branch }));
  const found = latest(root, { name: '', holds: 'text', values, options: [] }, nodes)[0];
  if (!found || found.now.since.kind !== 'branch') return null;
  const from = fill(es.rootPage.since.from, { where: found.now.since.node.code });
  return found.before ? `${from} · ${fill(es.rootPage.since.before, { value: `«${lowerFirst(words(found.before.value))}»` })}` : from;
}

/** The line under the detail that says what the earlier parts keep using, when the last change comes from a part. */
export function earlierNote(root: string, property: PropertyView, nodes: readonly BranchNode[]): string | null {
  const top = latest(root, property, nodes)[0];
  const before = top?.before;
  if (!top || !before || top.now.since.kind !== 'branch') return null;
  const node = top.now.since.node;
  const the = agree({ masculine: 'los', feminine: 'las' }, node.level.gender);
  return fill(es.rootPage.since.earlier, { the, plural: node.level.plural, where: node.code, value: words(before.value) });
}

/** What «Quién lo sabe» says of one, now. */
export interface Knower {
  readonly who: string;
  readonly id: string | null;
  readonly name: string;
  readonly state: string;
  readonly since: string | null;
  /** Its place in the file's list. */
  readonly index: number;
  readonly dot: 'si' | 'medio' | 'no';
  /** «desde 2 (I)», «lo sospecha desde 8 (III)», «todavía no», with «se entera en …» when something is planned. */
  readonly said: string;
}

const DOTS: Readonly<Record<string, Knower['dot']>> = { knows: 'si', suspects: 'medio', 'not-yet': 'no' };
/** Those who know first, then who suspects, then who does not yet. */
const ORDER: readonly string[] = ['si', 'medio', 'no'];

/** «se entera en 10 (I)», or that where is not decided yet. */
function toCome(root: string, value: PropertyValueView, nodes: readonly BranchNode[]): string {
  const planned = value.planned;
  if (!planned) return '';
  if (!planned.within) return es.rootPage.properties.undecided;
  const at = sinceOf(root, planned.within, nodes);
  return planned.value === 'knows' && at.kind === 'branch' ? fill(es.rootPage.properties.learnsAt, { where: at.node.code }) : '';
}

/** «desde 2 (I)» of who knows it, «lo sospecha desde 8 (III)», «todavía no». */
function knownLine(state: string, from: string): string {
  const { notYetLine, suspectsLine } = es.rootPage.properties;
  if (state === 'not-yet') return notYetLine;
  return state === 'suspects' ? [suspectsLine, from].filter((part) => part !== '').join(' ') : from;
}

export function knowersOf(root: string, property: PropertyView, nodes: readonly BranchNode[], roots: readonly Named[]): Knower[] {
  return latest(root, property, nodes).map((one) => {
    const value = one.now.value;
    const who = value.who ?? '';
    const state = value.words[0] ?? 'not-yet';
    const since = one.now.since;
    const from = since.kind === 'branch' ? lowerFirst(fill(es.rootPage.since.from, { where: since.node.code })) : '';
    const id = resolvePath(root, who);
    return {
      who, id: roots.some((found) => found.id === id) ? id : null, name: namedIn(root, who, roots), state, since: value.since, index: one.now.index,
      dot: DOTS[state] ?? 'no', said: [knownLine(state, from), toCome(root, value, nodes)].filter((part) => part !== '').join(' · '),
    };
  }).sort((left, right) => ORDER.indexOf(left.dot) - ORDER.indexOf(right.dot));
}

/** One box of a text per root. */
export interface Box {
  readonly of: string;
  readonly name: string;
  readonly words: string;
  readonly since: string | null;
  /** Its place in the file's list; none while it is not written yet. */
  readonly index: number | null;
}

/** A box for each root spoken of, and, in a relationship, for each of the two it joins before she says anything. */
export function boxesOf(
  { root, nodes, roots }: { root: string; nodes: readonly BranchNode[]; roots: readonly Named[] },
  property: PropertyView,
  all: readonly PropertyView[],
): Box[] {
  const joined = joinedBy(all)?.values[0]?.words ?? [];
  const said = latest(root, property, nodes).map((one) => ({ of: one.now.value.of ?? '', words: one.now.value.words.join('\n'), since: one.now.value.since, index: one.now.index as number | null }));
  const waiting = joined.filter((of) => !said.some((box) => box.of === of)).map((of) => ({ of, words: '', since: null, index: null }));
  return [...said, ...waiting].map((box) => ({ ...box, name: namedIn(root, box.of, roots) }));
}

/** A value of the property that says one thing, from `since`, that is another than the one at `index`. */
export function takenSince(property: PropertyView, index: number | null, since: string | null): PropertyValueView | null {
  return property.values.find((value, at) => at !== index && value.since === since && !value.who && !value.of) ?? null;
}

/** What holds from there already, and where that is, when a value is moved there: she says which stays. */
export function sinceTaken(
  { root, nodes }: { readonly root: string; readonly nodes: readonly BranchNode[] },
  property: PropertyView,
  index: number | null,
  since: string | null,
): { readonly now: string; readonly where: string } | null {
  const other = takenSince(property, index, since);
  if (!other) return null;
  return { now: words(other), where: nodes.find((node) => node.id === resolvePath(root, since ?? ''))?.code ?? es.rootPage.since.always };
}

/**
 * The writes that move a value to another branch, in its place in the file; one already said from there of the same person or
 * root gives way.
 */
export function movedValue(property: PropertyView, index: number, since: string | null): RootWrite[] {
  const value = property.values[index];
  if (!value) return [];
  const subject = (one: PropertyValueView): string => `${one.who ?? ''}\n${one.of ?? ''}`;
  const taken = property.values.findIndex((other, at) => at !== index && other.since === since && subject(other) === subject(value));
  const name = property.name;
  const at = taken >= 0 && taken < index ? index - 1 : index;
  const replace: RootWrite = { kind: 'replace', name, index: at, value: { ...value, since, branch: undefined } };
  return taken >= 0 ? [{ kind: 'removeValue', name, index: taken }, replace] : [replace];
}

/** The path a new value is written from when it changes later: the latest part, unless one already says it from there. */
export function changesFrom(root: string, property: PropertyView, nodes: readonly BranchNode[]): string | null {
  const open = lastPart(nodes);
  const since = open ? referenceTo(root, open.id) : null;
  return since && !property.values.some((value) => value.since === since) ? since : null;
}

/** «Sabe»: what a root knows or suspects now of what other roots say, and since when. */
export function knownBy(root: string, knows: readonly IncomingKnowledge[], nodes: readonly BranchNode[], roots: readonly Named[]) {
  return knows.flatMap(({ from, values }) => {
    const secret = roots.find((one) => one.id === from);
    if (!secret) return [];
    const moved = values.map((value) => ({ ...value, since: value.since && referenceTo(root, resolvePath(secret.id, value.since) ?? '') }));
    const now = latest(root, { name: '', holds: 'who-knows', options: [], values: moved }, nodes)[0]?.now;
    const state = now?.value.words[0];
    if (!now || (state !== 'knows' && state !== 'suspects')) return [];
    const since = now.since.kind === 'branch' ? lowerFirst(fill(es.rootPage.since.from, { where: now.since.node.code })) : '';
    const said = state === 'suspects' ? [es.rootPage.side.suspects, since].filter((part) => part !== '').join(' ') : since;
    return [{ id: secret.id, name: secret.name, dot: state === 'knows' ? ('si' as const) : ('medio' as const), said }];
  });
}

/** One line of «Cómo cambia». */
export interface Change {
  readonly where: string;
  readonly text: string;
  readonly property: string | null;
  readonly rank: number;
}

/** A connection with the file that writes it and the name of the other root. */
export interface Connected {
  readonly file: string;
  readonly name: string;
  readonly labels: readonly { readonly value: string; readonly since: string | null; readonly branch?: PropertyValueView['branch'] }[];
}

interface Changing {
  readonly root: string;
  readonly properties: readonly PropertyView[];
  readonly connections: readonly Connected[];
  readonly knows: readonly IncomingKnowledge[];
  readonly nodes: readonly BranchNode[];
  readonly roots: readonly Named[];
}

/** «Cómo cambia»: everything that holds from a branch on, in the order of the work. */
export function changesOf({ root, properties, connections, knows, nodes, roots }: Changing): Change[] {
  const from = (file: string, said: Pick<PropertyValueView, 'since' | 'branch'>, text: string, property: string | null): Change[] => {
    const at = sinceOf(file, said.since, nodes, said.branch);
    return at.kind === 'branch' ? [{ where: at.node.code, text, property, rank: at.rank }] : [];
  };
  const side = es.rootPage.side;
  const said = properties.filter((property) => property.holds !== 'who-knows')
    .flatMap((property) => property.values.flatMap((value) => from(root, value, property.name, property.name)));
  const joined = connections.flatMap((one) => one.labels.flatMap((label) => from(one.file, label, fill(side.withName, { name: one.name, label: label.value }), null)));
  const learnt = knows.flatMap(({ from: secretId, values }) => {
    const secret = roots.find((one) => one.id === secretId);
    if (!secret) return [];
    return values.filter((value) => value.words[0] !== 'not-yet').flatMap((value) =>
      from(secret.id, value, fill(value.words[0] === 'suspects' ? side.suspectsChange : side.learns, { secret: secret.name }), null));
  });
  return [...said, ...joined, ...learnt].sort((left, right) => left.rank - right.rank);
}

/** The label of a connection that holds now, and since when. */
export function holding(file: string, labels: Connected['labels'], nodes: readonly BranchNode[]): { label: string | null; since: string } {
  const values = labels.map((label) => emptyValue({ words: [label.value], since: label.since, branch: label.branch }));
  const now = latest(file, { name: '', holds: 'text', options: [], values }, nodes)[0]?.now;
  return { label: now ? words(now.value) : null, since: now ? sinceLabel(now.since) : es.rootPage.since.always };
}

/** What each kind of change said, in words, shown beside the question when the file did not take it. */
export function heldLine(write: RootWrite, rootName: string, roots: readonly Named[]): string {
  const said = (what: string, text: string): string => `${what} · ${text}`;
  const unlink = (name: string): string => fill(es.rootPage.properties.unlink, { name });
  /** A file writes the other root as a path from its own: the root is named. */
  const named = (reference: string): string => {
    const end = reference.slice(reference.lastIndexOf('/') + 1);
    return roots.find((root) => root.id.endsWith(`/${end}`))?.name ?? reference;
  };
  const lines: { [K in RootWrite['kind']]: (write: Extract<RootWrite, { kind: K }>) => string } = {
    describe: (one) => one.words,
    put: (one) => said(one.name, one.value.words.join(', ')),
    replace: (one) => said(one.name, one.value.words.join(', ')),
    connect: (one) => said(named(one.with), one.label),
    label: (one) => one.label,
    add: (one) => one.name,
    rename: (one) => said(one.name, one.to),
    options: (one) => said(one.name, one.options.join(', ')),
    disconnect: (one) => unlink(named(one.with)),
    removeValue: (one) => unlink(one.name),
    remove: (one) => said(fill(es.rootPage.properties.removeFrom, { name: rootName }), one.name),
  };
  return (lines[write.kind] as (write: RootWrite) => string)(write);
}

/** A connection said on a root's file, with no root of its own. */
export interface PlainConnection {
  readonly id: string;
  readonly name: string;
  /** The root whose file writes it, and how that file names the other. */
  readonly file: string;
  readonly reference: string;
  /** The label that holds now, and since when. */
  readonly label: string | null;
  readonly since: string;
  /** Every label it has been given, each with since when, in words. */
  readonly labels: readonly { readonly label: string; readonly since: string }[];
}

/** A connection of the root, whichever of the two files writes it. */
export interface RootLink {
  readonly file: string;
  readonly with: string;
  readonly other: string;
  readonly labels: Connected['labels'];
}

export function plainConnections(links: readonly RootLink[], nodes: readonly BranchNode[], roots: readonly Named[]): PlainConnection[] {
  return links.flatMap((one) => {
    const found = roots.find((root) => root.id === one.other);
    if (!found) return [];
    const labels = one.labels.map((label) => ({ label: label.value, since: sinceLabel(sinceOf(one.file, label.since, nodes, label.branch ?? undefined)) }));
    return [{ id: one.other, name: found.name, file: one.file, reference: one.with, labels, ...holding(one.file, one.labels, nodes) }];
  });
}

/** The roots this one's properties name now. */
export function linkedNow(root: string, properties: readonly PropertyView[], nodes: readonly BranchNode[], roots: readonly Named[]): { from: string; property: string }[] {
  return properties.filter((property) => property.holds === 'root').flatMap((property) => {
    const now = latest(root, property, nodes)[0]?.now.value;
    return now ? linksOf(root, now.words, roots).flatMap((link) => (link.id ? [{ from: link.id, property: property.name }] : [])) : [];
  });
}

/** Everything that joins this root with one other: its relationship, what either file connects and what a property names. */
export interface Joined {
  readonly id: string;
  readonly name: string;
  relationId: string | null;
  label: string | null;
  readonly plain: PlainConnection[];
  readonly properties: string[];
}

interface Joining {
  readonly relations: readonly { readonly relationId: string; readonly otherId: string; readonly label: string | null }[];
  readonly plain: readonly PlainConnection[];
  /** The roots a property of either side names: the line shows on both pages (P6). */
  readonly linked: readonly { readonly from: string; readonly property: string }[];
  readonly roots: readonly Named[];
}

/** «Conexiones»: one line for each other root, in the order: related, connected, named by a property. */
export function joinedLines({ relations, plain, linked, roots }: Joining): Joined[] {
  const names = new Map(roots.map((root) => [root.id, root.name] as const));
  const found = new Map<string, Joined>();
  const line = (id: string, name = names.get(id) ?? id): Joined => {
    const kept = found.get(id) ?? { id, name, relationId: null, label: null, plain: [], properties: [] };
    found.set(id, kept);
    return kept;
  };
  for (const item of relations) Object.assign(line(item.otherId), { relationId: item.relationId, label: relationLabel(item.label, names.get(item.relationId)) });
  for (const one of plain) line(one.id, one.name).plain.push(one);
  const relationships = new Set(relations.map((item) => item.relationId));
  for (const link of linked) {
    if (names.has(link.from) && !relationships.has(link.from)) line(link.from).properties.push(link.property);
  }
  return [...found.values()];
}

/** What joins them: the labels, or with no label the properties that name the other. */
export function joinedSaid(line: Joined): string {
  const labels = [...new Set([line.label, ...line.plain.map((one) => one.label)].filter((one): one is string => Boolean(one)))];
  return (labels.length ? labels : line.properties).join(' · ') || es.roots.connections.noLabel;
}

/** «38 escenas», or nothing to say without any. */
export function scenesSaid(scenes: number | null): string | null {
  return scenes ? fill(scenes === 1 ? es.together.sceneOne : es.together.sceneMany, { count: String(scenes) }) : null;
}

/** «lo que no se dicen · 38 escenas»: what joins them and the scenes, on one line. */
export function joinedNote(line: Joined, scenes: number | null): string {
  const said = joinedSaid(line);
  const count = scenesSaid(scenes);
  return count ? fill(es.roots.connections.withScenes, { label: said, scenes: count }) : said;
}
