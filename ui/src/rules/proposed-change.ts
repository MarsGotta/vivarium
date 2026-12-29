// What a change an assistant proposes says in plain words. The Mac, the iPhone and the iPad say it here,
// with the names the engine took from the work.
import { holdsSaid, templateDetails, templateLine, templateWords, treeLine, treeWords } from './proposed-settings';
import { dayNumber, longDayNoYear } from './timeline-days';
import { fill } from '../copy/es';
import { discoveries } from '../copy/discoveries';
import { proposedCopy as copy } from '../copy/proposed';
import { say } from '../copy/words';
import type { ChangeItem, DiscoveryChange, Moved, NoteEdit, OutlineChange, PartEdit, ProposedChange, PropertyChange, PropertyValueView, RootEdit, SceneEdit } from '../engine/bindings';

type Names = ChangeItem['names'];

const named = (names: Names, key: string): string => (Object.hasOwn(names, key) ? (names[key] ?? key) : key);

/** A word of a value: the name of the root it points at when the engine says it is one, else as written. */
const referred = (names: Names, word: string): string => (Object.hasOwn(names, `ref:${word}`) ? (names[`ref:${word}`] ?? word) : word);

/** «la parte 3», when the branch is named with its type's noun; its name as it is otherwise. */
function since(names: Names): string {
  const label = names['since'] ?? '';
  const noun = names['sinceNoun'] ?? '';
  if (!noun || !label.toLocaleLowerCase('es').startsWith(noun.toLocaleLowerCase('es'))) return label;
  return `${names['sinceGender'] === 'masculine' ? 'el' : 'la'} ${noun}${label.slice(noun.length)}`;
}

const from = (line: string, names: Names, at: string | null | undefined): string =>
  at ? fill(copy.from, { line, since: since(names) }) : line;

/** The words of a value: a root it names by its name. */
const words = (names: Names, value: PropertyValueView): string => value.words.map((word) => referred(names, word)).join(', ');

const knownStates: Readonly<Record<string, string>> = { knows: copy.knows, suspects: copy.suspects, 'not-yet': copy.notYet };

/** «Lo sabe» and the others are said only for the three states; any other word is shown as it is written. */
function knowing(root: string, name: string, names: Names, value: PropertyValueView): string {
  const who = value.who === 'reader' ? discoveries.reader.toLocaleLowerCase('es') : referred(names, value.who ?? '');
  const [state = '', ...rest] = value.words;
  const line = !rest.length && Object.hasOwn(knownStates, state) ? knownStates[state] : undefined;
  return line ? fill(line, { root, name, who }) : fill(copy.valueOf, { root, name, of: who, words: words(names, value) });
}

function valueLine(root: string, name: string, names: Names, value: PropertyValueView): string {
  const line = value.who
    ? knowing(root, name, names, value)
    : value.of
      ? fill(copy.valueOf, { root, name, of: referred(names, value.of), words: words(names, value) })
      : fill(copy.value, { root, name, words: words(names, value) });
  return from(line, names, value.since);
}

/** A new property with what it holds, in the words its page offers. */
const kinded = (name: string, holds: string): string => fill(copy.kinded, { name, kind: holdsSaid(holds) });

type ChangeOf<K extends PropertyChange['kind']> = Extract<PropertyChange, { kind: K }>;
type Say<K extends PropertyChange['kind']> = (root: string, change: ChangeOf<K>, item: ChangeItem) => string;

const linkLines: { readonly [K in 'connect' | 'disconnect' | 'label']: Say<K> } = {
  connect: (root, { label, since: at }, { names }) => from(fill(copy.connect, { root, with: named(names, 'with'), label }), names, at),
  disconnect: (root, _, { names }) => fill(copy.disconnect, { root, with: named(names, 'with') }),
  label: (root, { label, since: at }, { names }) => from(fill(copy.label, { root, label }), names, at),
};

const propertyLines: { readonly [K in PropertyChange['kind']]: Say<K> } = {
  ...linkLines,
  add: (root, { name, holds }) => fill(copy.addProperty, { root, name: kinded(name, holds) }),
  put: (root, { name, value }, item) => valueLine(root, name, item.names, value),
  replace: (root, { name, value }, item) => valueLine(root, name, item.names, value),
  removeValue: (root, { name }, item) => fill(copy.removeValue, { root, name, words: item.before ?? '' }),
  rename: (root, { name, to }) => fill(copy.renameProperty, { root, name, to }),
  options: (root, { name, options }) => fill(copy.options, { root, name, options: options.join(', ') }),
  remove: (root, { name }) => fill(copy.removeProperty, { root, name }),
};

const propertyLine = (root: string, change: PropertyChange, item: ChangeItem): string =>
  (propertyLines[change.kind] as Say<PropertyChange['kind']>)(root, change, item);

type SayRoot<K extends RootEdit['kind']> = (root: string, edit: Extract<RootEdit, { kind: K }>, names: Names) => string;

const rootLines: { readonly [K in RootEdit['kind']]: SayRoot<K> } = {
  rename: (root, { to }) => fill(copy.rename, { root, to }),
  addAlias: (root, { alias }) => fill(copy.addAlias, { root, alias }),
  removeAlias: (root, { alias }) => fill(copy.removeAlias, { root, alias }),
  line: (root, { words }) => fill(words ? copy.line : copy.lineOut, { root, words }),
  template: (root, _, names) => fill(copy.template, { root, template: named(names, 'template') }),
  move: (root, _, names) => fill(copy.move, { root, group: named(names, 'group') }),
  retire: (root, { replacement }, names) =>
    replacement ? fill(copy.retireFor, { root, replacement: named(names, 'replacement') }) : fill(copy.retire, { root }),
  bringBack: (root) => fill(copy.bringBack, { root }),
  order: (root, { before }, names) => fill(before ? copy.order : copy.orderLast, { root, target: names['target'] ?? '' }),
};

const rootLine = (root: string, edit: RootEdit, names: Names): string => (rootLines[edit.kind] as SayRoot<RootEdit['kind']>)(root, edit, names);

type Found<K extends DiscoveryChange['kind']> = Extract<DiscoveryChange, { kind: K }>;
type Tell<K extends DiscoveryChange['kind']> = (said: { root: string; who: string; part: string }, change: Found<K>) => string;

const discoveryLines: { readonly [K in DiscoveryChange['kind']]: Tell<K> } = {
  place: (said, { know, part }) => fill(part ? (know === 'knows' ? copy.place : copy.placeSuspects) : copy.placeLater, said),
  stage: (said, { to }) => fill(to === 'knows' ? copy.stageKnows : copy.stageSuspects, said),
  remove: (said) => fill(copy.leaveOut, said),
  believes: (said, { words: believed }) => fill(copy.believes, { ...said, words: believed }),
  add: (said) => fill(copy.addKnower, said),
  stand: (said, { state }) => fill(state ? (state === 'knows' ? copy.standKnows : copy.standSuspects) : copy.standNotYet, said),
  reached: (said, { know }) => fill(know === 'knows' ? copy.place : copy.placeSuspects, said),
};

function discoveryLine(root: string, change: DiscoveryChange, names: Names): string {
  const who = change.who === 'reader' ? discoveries.reader : named(names, 'who');
  const part = names['since'] ? since(names) : '';
  return (discoveryLines[change.kind] as Tell<DiscoveryChange['kind']>)({ root, who, part }, change);
}

const dayOf = (day: string): string => longDayNoYear(dayNumber(day));

type Edit<K extends PartEdit['kind']> = Extract<PartEdit, { kind: K }>;
type SayPart<K extends PartEdit['kind']> = (edit: Edit<K>, names: Names) => string;

function newPart({ name }: Edit<'new'>, names: Names): string {
  const type = names['level'];
  const feminine = names['levelGender'] === 'feminine';
  const made = type ? fill(feminine ? copy.partNew.feminine : copy.partNew.masculine, { type }) : copy.branchNew;
  const placed = names['parent'] ? fill(copy.inside, { line: made, parent: names['parent'] }) : made;
  return name ? fill(copy.titled, { line: placed, name }) : placed;
}

const moves = { up: copy.partUp, down: copy.partDown, before: copy.partBefore, after: copy.partAfter, into: copy.partInto };

const partLines: { readonly [K in PartEdit['kind']]: SayPart<K> } = {
  new: newPart,
  rename: ({ name }, names) => fill(name ? copy.partRename : copy.partUnnamed, { part: named(names, 'part'), name }),
  move: ({ to }, names) => fill(moves[to.kind], { part: named(names, 'part'), target: names['target'] ?? '' }),
  type: ({ level }, names) => fill(level ? copy.partType : copy.partUntyped, { part: named(names, 'part'), type: names['level'] ?? '' }),
  planned: ({ day }, names) => fill(day ? copy.partDate : copy.partUndated, { part: named(names, 'part'), day: day ? dayOf(day) : '' }),
  pointOfView: ({ root }, names) => fill(root ? copy.partView : copy.partViewOut, { part: named(names, 'part'), root: names['root'] ?? '' }),
};

const partLine = (edit: PartEdit, names: Names): string => (partLines[edit.kind] as SayPart<PartEdit['kind']>)(edit, names);

type Outline<K extends OutlineChange['kind']> = Extract<OutlineChange, { kind: K }>;
type SayOutline<K extends OutlineChange['kind']> = (change: Outline<K>, names: Names) => string;

/** The group's parts are named in the order the change gives them: «part», «part1», «part2»… */
const markedAt = (names: Names, index: number): string => names[index ? `part${index}` : 'part'] ?? '';

function threadLine({ name, marks }: Outline<'thread'>, names: Names): string {
  const said = marks.map(({ strength }, index) => fill(copy.mark, { part: markedAt(names, index), strength: copy.strengths[strength - 1] ?? String(strength) }));
  return fill(copy.thread, { name, marks: said.join(', ') });
}

function groupLine({ name, summary, day }: Outline<'station'>, names: Names): string {
  const part = named(names, 'part');
  const said = [
    name === null ? '' : fill(name ? copy.groupName : copy.groupNameOut, { part, name }),
    summary === null ? '' : fill(summary ? copy.groupTells : copy.groupTellsOut, { part, text: summary }),
    day ? fill(copy.groupDay, { part, day: dayOf(day) }) : '',
  ];
  return said.filter(Boolean).join('\n');
}

const outlineLines: { readonly [K in OutlineChange['kind']]: SayOutline<K> } = {
  summary: ({ text }, names) => fill(copy.summary, { part: named(names, 'part'), text }),
  narrator: ({ name }, names) => fill(copy.narrator, { part: named(names, 'part'), name }),
  move: ({ action }, names) => partLine({ kind: 'move', to: action }, names),
  day: ({ day }, names) => fill(copy.storyDay, { part: named(names, 'part'), day: dayOf(day) }),
  addUnit: ({ before }, names) => fill(before ? copy.lineBefore : copy.lineNew, { part: named(names, 'part'), before: names['part1'] ?? '' }),
  addStation: (_, names) => fill(names['groupGender'] === 'feminine' ? copy.groupNew.feminine : copy.groupNew.masculine, { group: named(names, 'group') }),
  station: groupLine,
  duplicate: (_, names) => fill(copy.duplicate, { part: named(names, 'part') }),
  remove: () => copy.unknown,
  thread: threadLine,
  scheme: ({ stations }) => fill(copy.scheme, { count: String(stations.length) }),
};

const outlineLine = (change: OutlineChange, names: Names): string => (outlineLines[change.kind] as SayOutline<OutlineChange['kind']>)(change, names);

type Scene<K extends SceneEdit['kind']> = Extract<SceneEdit, { kind: K }>;
type SayScene<K extends SceneEdit['kind']> = (edit: Scene<K>, names: Names) => string;

/** A line about one scene, with the work's word for it. */
const sceneSaid = (pattern: string, names: Names, values: Record<string, string> = {}): string =>
  fill(say(pattern), { part: named(names, 'part'), number: names['number'] ?? '', ...values });

function setLine({ when, place }: Scene<'set'>, names: Names): string {
  const said = [
    when == null ? '' : sceneSaid(copy.sceneWhen, names, { words: when }),
    place == null ? '' : sceneSaid(copy.sceneWhere, names, { words: place }),
    names['sort'] ? sceneSaid(copy.sceneSort, names, { words: names['sort'] }) : '',
  ];
  return said.filter(Boolean).join('\n');
}

function whoLine({ there }: Scene<'who'>, names: Names): string {
  const pattern = there == null ? copy.sceneNames : there ? copy.sceneIn : copy.sceneOut;
  return sceneSaid(pattern, names, { name: names['who'] ?? '' });
}

const sceneLines: { readonly [K in SceneEdit['kind']]: SayScene<K> } = {
  split: ({ after }, names) => sceneSaid(copy.split, names, { words: after }),
  join: (_, names) => sceneSaid(copy.join, names),
  set: setLine,
  who: whoLine,
};

const sceneLine = (edit: SceneEdit, names: Names): string => (sceneLines[edit.kind] as SayScene<SceneEdit['kind']>)(edit, names);

type Note<K extends NoteEdit['kind']> = Extract<NoteEdit, { kind: K }>;
type SayNote<K extends NoteEdit['kind']> = (edit: Note<K>, names: Names) => string;

const noteLines: { readonly [K in NoteEdit['kind']]: SayNote<K> } = {
  new: ({ title }) => (title ? fill(copy.noteNew, { title }) : copy.noteUntitled),
  entry: ({ title }, names) => fill(copy.entryNew, { sort: names['sort'] ?? '', title }),
  decide: ({ text }) => fill(copy.decide, { words: text }),
  change: ({ title }, names) => (title == null ? fill(copy.noteText, { note: named(names, 'note') }) : fill(copy.noteTitle, { note: named(names, 'note'), title })),
  mark: ({ mark }, names) => fill(copy[mark], { note: named(names, 'note') }),
};

const noteLine = (edit: NoteEdit, names: Names): string => (noteLines[edit.kind] as SayNote<NoteEdit['kind']>)(edit, names);

/** The text a note would be given, shown whole. */
function noteText(edit: NoteEdit): readonly string[] {
  if (edit.kind !== 'new' && edit.kind !== 'change') return [];
  return edit.text ? [edit.text] : [];
}

type Kind = ProposedChange['kind'];
type Change<K extends Kind> = Extract<ProposedChange, { kind: K }>;
type Saying<K extends Kind> = (change: Change<K>, item: ChangeItem) => string;

const changeLines: { readonly [K in Kind]: Saying<K> } = {
  newRoot: ({ name }, { names }) => fill(copy.newRoot, { name, template: named(names, 'template') }),
  root: ({ edit }, { names }) => rootLine(named(names, 'root'), edit, names),
  property: ({ change }, item) => propertyLine(named(item.names, 'root'), change, item),
  discovery: ({ change }, { names }) => discoveryLine(named(names, 'root'), change, names),
  part: ({ edit }, { names }) => partLine(edit, names),
  outline: ({ change }, { names }) => outlineLine(change, names),
  scene: ({ edit }, { names }) => sceneLine(edit, names),
  note: ({ edit }, { names }) => noteLine(edit, names),
  template: ({ change }, { names }) => templateLine(change, names),
  tree: ({ setting }, { names }) => treeLine(setting, names),
};

/** A change this version does not know says so, whatever its kind. */
function changeLine(change: ProposedChange, item: ChangeItem): string {
  if (!Object.hasOwn(changeLines, change.kind)) return copy.unknown;
  return (changeLines[change.kind] as Saying<Kind>)(change, item);
}

/** A pasted scheme shows each of its groups with what happens in them. */
function schemeLines(change: OutlineChange): readonly string[] {
  if (change.kind !== 'scheme') return [];
  return change.stations.flatMap(({ name, units }) => [name, ...units.map((unit) => `· ${unit}`)]);
}

/** What a change writes besides what its line says. */
function extraLines(change: ProposedChange, names: Names): readonly string[] {
  if (change.kind === 'outline') return schemeLines(change.change);
  if (change.kind === 'note') return noteText(change.edit);
  if (change.kind === 'template') return templateDetails(change.change, names);
  if (change.kind !== 'discovery') return newLines(change, names);
  const quote = change.change.kind === 'reached' ? change.change.quote : null;
  const property = names['property'];
  return [quote ? fill(copy.quote, { quote }) : '', property ? fill(copy.newProperty, { name: property }) : ''].filter(Boolean);
}

/** What a new root says from the start, one line each. */
function newLines(change: ProposedChange, names: Names): readonly string[] {
  if (change.kind !== 'newRoot') return [];
  const properties = change.properties.map(({ name, holds, value }) => `${kinded(name, holds)}: ${words(names, value)}`);
  return [change.line, ...properties, change.text].filter((line): line is string => Boolean(line));
}

export interface ChangeLine {
  readonly line: string;
  /** Under it: what a new root says. */
  readonly details: readonly string[];
  /** What it replaces, when the line does not already say it. */
  readonly was: string | null;
}

const holdsDays = (change: ProposedChange): boolean => (change.kind === 'part' && change.edit.kind === 'planned') || (change.kind === 'outline' && ['day', 'station'].includes(change.change.kind));

/** A date among what was there, said as the card says dates; other words stay as written. */
const daysSaid = (before: string): string =>
  before.split(' · ').map((said) => (/^\d{4}-\d{2}-\d{2}$/.test(said) ? dayOf(said) : said)).join(' · ');

export function changeWords(item: ChangeItem): ChangeLine {
  const change = item.change;
  const said = change.kind === 'property' && change.change.kind === 'removeValue';
  return {
    line: changeLine(change, item),
    details: extraLines(change, item.names),
    was: item.before && !said ? fill(copy.was, { before: holdsDays(change) ? daysSaid(item.before) : item.before }) : null,
  };
}

function rootWords(edit: RootEdit): string | null {
  if (edit.kind === 'rename') return edit.to;
  if (edit.kind === 'addAlias') return edit.alias;
  return edit.kind === 'line' ? edit.words : null;
}

/** One value of her own words: not who knows, and not another root. */
function oneWord({ words: [only, ...rest], who }: PropertyValueView): string | null {
  return only && !rest.length && !who && !only.endsWith('.md') ? only : null;
}

function propertyWords(change: PropertyChange): string | null {
  switch (change.kind) {
    case 'put':
    case 'replace':
      return oneWord(change.value);
    case 'add':
      return change.name;
    case 'rename':
      return change.to;
    case 'connect':
    case 'label':
      return change.label;
    default:
      return null;
  }
}

const partWords = (edit: PartEdit): string | null => (edit.kind === 'new' || edit.kind === 'rename' ? (edit.name ?? null) : null);

function outlineWords(change: OutlineChange): string | null {
  if (change.kind === 'summary') return change.text;
  return change.kind === 'narrator' || change.kind === 'thread' ? change.name : null;
}

function sceneWords(edit: SceneEdit): string | null {
  return edit.kind === 'set' ? (edit.when ?? edit.place ?? null) : null;
}

const noteEditors: { readonly [K in NoteEdit['kind']]: (edit: Note<K>) => string | null } = {
  new: ({ text }) => text,
  entry: ({ title }) => title,
  decide: ({ text }) => text,
  change: ({ title, text }) => text ?? title ?? null,
  mark: () => null,
};

const noteWords = (edit: NoteEdit): string | null => (noteEditors[edit.kind] as (edit: NoteEdit) => string | null)(edit);

const editors: { readonly [K in Kind]: (change: Change<K>) => string | null } = {
  newRoot: ({ name }) => name,
  root: ({ edit }) => rootWords(edit),
  property: ({ change }) => propertyWords(change),
  discovery: ({ change }) => (change.kind === 'believes' ? change.words : null),
  part: ({ edit }) => partWords(edit),
  outline: ({ change }) => outlineWords(change),
  scene: ({ edit }) => sceneWords(edit),
  note: ({ edit }) => noteWords(edit),
  template: ({ change }) => templateWords(change),
  tree: ({ setting }) => treeWords(setting),
};

/** The words of a change that «Editar» rewrites, when it has them; the engine writes them in the same place. */
export function editable(change: ProposedChange): string | null {
  if (!Object.hasOwn(editors, change.kind)) return null;
  return (editors[change.kind] as (change: ProposedChange) => string | null)(change);
}

/**
 * What a change writes besides what follows the roots on its own, so that it is read again once it is made. `tree` is the work
 * and the part or document that is open: the navigator, the outline, the calendar and the scenes follow them.
 */
export interface Rereads { readonly tree: boolean; readonly notebook: boolean }

const onlyRoots: Rereads = { tree: false, notebook: false };
const theTree: Rereads = { tree: true, notebook: false };

const reread: Readonly<Record<Kind, Rereads>> = {
  // The roots are read again for every card.
  newRoot: onlyRoots,
  root: onlyRoots,
  property: onlyRoots,
  discovery: onlyRoots,
  part: theTree,
  outline: theTree,
  scene: theTree,
  tree: theTree,
  note: { tree: false, notebook: true },
  // The templates are read again when the files change.
  template: onlyRoots,
};

export const rereads = (change: ProposedChange): Rereads => reread[change.kind] ?? onlyRoots;

/** Whether a change writes only roots, which is what «la raíz cambió» says. */
export const ofRoots = (change: ProposedChange): boolean => ['newRoot', 'root', 'property', 'discovery'].includes(change.kind);

/** The folder of a branch that is one, with its slash. */
const folderOf = (id: string): string | null => (id.endsWith('/branch.md') ? id.slice(0, -'branch.md'.length) : null);

function carried(id: string, { from, to }: Moved): string {
  if (id === from) return to;
  const [was, is] = [folderOf(from), folderOf(to)];
  return was && is && id.startsWith(was) ? is + id.slice(was.length) : id;
}

/**
 * Where what was open may be once a card is made, the likeliest first: where its moves took it, or in the folder its file
 * became when something went inside it.
 */
export function idsAfter(id: string, items: readonly ChangeItem[]): readonly string[] {
  const now = items.reduce((at, item) => (item.moved ? carried(at, item.moved) : at), id);
  return [now, now.replace(/(?<!\/branch)\.md$/, '/branch.md')];
}
