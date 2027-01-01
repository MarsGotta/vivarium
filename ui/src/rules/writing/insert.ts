// Plain TypeScript, no framework: the blocks that can be inserted (P20), in their groups, and which of them the menu shows for
// what the author has typed after «/», «@» or «[[».
import { agree, es, fill } from '../../copy/es';
import type { TypeInfo } from '../../engine/bindings';

export type InsertId = keyof typeof es.insert.blocks;
export type InsertGroup = 'work' | 'text' | 'files' | 'data' | 'help';

export interface InsertItem {
  readonly id: InsertId;
  readonly group: InsertGroup;
  readonly icon: string;
  /** What is typed, or pressed, to insert it without the menu. */
  readonly key?: string;
  /** Whether «Copiar para publicar» takes it along. */
  readonly published: boolean;
}

type Entry = readonly [id: InsertId, icon: string, key?: string];

const group = (name: InsertGroup, published: ReadonlySet<InsertId>, entries: readonly Entry[]): InsertItem[] =>
  entries.map(([id, icon, key]) => ({ id, group: name, icon, published: published.has(id), ...(key ? { key } : {}) }));

const PUBLISHED: ReadonlySet<InsertId> = new Set(['scene', 'mention', 'text', 'h1', 'h2', 'h3', 'h4', 'bullet', 'ordered', 'quote', 'verse', 'rule', 'date', 'draft', 'dictate']);

/** Every block, in the order the menu offers them. */
export const INSERT_ITEMS: readonly InsertItem[] = [
  ...group('work', PUBLISHED, [
    ['scene', 'asterisk', '***'],
    ['mention', 'at-sign', '@'],
    ['root', 'network'],
    ['part', 'git-branch', '[['],
    ['comment', 'message-square-plus', '⇧⌘M'],
  ]),
  ...group('text', PUBLISHED, [
    ['text', 'pilcrow'],
    ['h1', 'heading-1', '#'],
    ['h2', 'heading-2', '##'],
    ['h3', 'heading-3', '###'],
    ['h4', 'heading-4', '####'],
    ['bullet', 'list', '*'],
    ['ordered', 'list-ordered', '1.'],
    ['task', 'list-todo', '[]'],
    ['details', 'list-collapse'],
    ['quote', 'text-quote', '>'],
    ['verse', 'feather'],
    ['notice', 'info', '!'],
    ['table', 'table', '|'],
    ['rule', 'minus', '---'],
  ]),
  ...group('files', PUBLISHED, [
    ['image', 'image'],
    ['gallery', 'gallery-horizontal'],
    ['video', 'video'],
    ['audio', 'volume-2'],
    ['file', 'paperclip'],
    ['link', 'bookmark'],
    ['code', 'code', '```'],
  ]),
  ...group('data', PUBLISHED, [
    ['view', 'database'],
    ['bars', 'chart-column'],
    ['hbars', 'chart-bar'],
    ['lines', 'chart-line'],
    ['ring', 'chart-pie'],
    ['figure', 'hash'],
    ['diagram', 'workflow'],
    ['form', 'clipboard-list'],
    ['date', 'calendar'],
  ]),
  ...group('help', PUBLISHED, [
    ['draft', 'pen-line', '⌥⌘B'],
    ['ask', 'sparkles'],
    ['dictate', 'mic', '⌥ Espacio'],
  ]),
];

/** The blocks that ask something of an AI. */
const NEEDS_AI: ReadonlySet<InsertId> = new Set(['draft', 'ask']);

/** What the text in the editor offers in its menu, as the screen that holds it says. */
export interface InsertContext {
  /** Whether the text is a part of the tree: the work's own blocks come first. In a document or a root, the ones used last do. */
  readonly part: boolean;
  /** The kit's own title for the first group, when it has one. */
  readonly group: string | null;
  /** What the kit calls what is written; none where nothing is written yet. */
  readonly leaf: Pick<TypeInfo, 'noun' | 'gender'> | null;
  /** The blocks this text cannot take, because its screen has nothing to insert them with. */
  readonly without: ReadonlySet<InsertId>;
  /** Whether an AI is connected. */
  readonly connected: boolean;
  /** The blocks inserted last, the newest first. */
  readonly recent: readonly InsertId[];
}

/** A text whose screen offers nothing more: the blocks that need only the editor. */
export const DOCUMENT: InsertContext = {
  part: false,
  group: null,
  leaf: null,
  without: new Set(['scene', 'mention', 'root', 'part', 'comment', 'image', 'gallery', 'video', 'audio', 'file', 'link', 'date', 'view', 'draft', 'ask', 'dictate']),
  connected: false,
  recent: [],
};

/** What a line of words can hold: a cell of a table takes nothing else. */
const IN_A_LINE: ReadonlySet<InsertId> = new Set(['mention', 'root', 'part', 'comment', 'date', 'ask', 'dictate']);

/** What is offered in a text that is one line. */
export function inOneLine(context: InsertContext): InsertContext {
  const blocks = INSERT_ITEMS.map((item) => item.id).filter((id) => !IN_A_LINE.has(id));
  return { ...context, without: new Set([...context.without, ...blocks]) };
}

/** One row of the menu. */
export interface InsertRow {
  /** What choosing it does: a block, or one of the two ways out when there is none. */
  readonly id: InsertId | 'createRoot' | 'leave' | `pick:${string}`;
  readonly label: string;
  readonly icon: string;
  readonly key?: string;
  /** What the block is for, said beside the menu while the keys are on it. */
  readonly about: string | null;
  /** Where what the author typed is in the label, for it to stand out. */
  readonly hit: readonly [number, number] | null;
  /** Shown but not possible now. */
  readonly off: boolean;
}

export interface InsertSection {
  readonly title: string | null;
  readonly rows: readonly InsertRow[];
}

export interface InsertMenu {
  readonly sections: readonly InsertSection[];
  /** What the menu says when no block has that name. */
  readonly none: string | null;
  /** What it says when the blocks that need an AI are off. */
  readonly needsAi: string | null;
}

/** The text without accents or case, letter by letter, so that a place in it is the same place in the text. */
export function folded(text: string): string {
  return [...text].map((letter) => letter.normalize('NFD').replace(/\p{M}/gu, '').toLowerCase() || letter).join('');
}

function hitIn(label: string, query: string): readonly [number, number] | null {
  const at = query ? folded(label).indexOf(folded(query)) : -1;
  return at < 0 ? null : [at, at + query.length];
}

/** A sentence with what is written called as the kit calls it. */
function named(sentence: string, { leaf }: InsertContext): string {
  const { one, other, same, branch } = es.insert;
  const { noun, gender } = leaf ?? { noun: branch, gender: 'feminine' };
  return fill(fill(sentence, { one: agree(one, gender), other: agree(other, gender), same: agree(same, gender) }), { noun });
}

function rowOf(item: InsertItem, query: string, context: InsertContext): InsertRow {
  const words = es.insert.blocks[item.id];
  const label = named(words.label, context);
  const about = `${named(words.what, context)} ${item.published ? es.insert.published : es.insert.unpublished}`;
  return { id: item.id, label, about, icon: item.icon, key: item.key, hit: hitIn(label, query), off: NEEDS_AI.has(item.id) && !context.connected };
}

/** The blocks this text offers. */
function offered(context: InsertContext): InsertItem[] {
  return INSERT_ITEMS.filter((item) => !context.without.has(item.id));
}

/** The blocks whose name starts with what the author typed, then the ones whose name holds it and, after them, the ones found by a similar word. */
function found(query: string, context: InsertContext): InsertRow[] {
  const wanted = folded(query);
  const rows = offered(context).map((item) => rowOf(item, query, context));
  const like = (row: InsertRow): boolean => {
    const words = es.insert.blocks[row.id as InsertId].like ?? '';
    return folded(words).split(' ').some((_, at, all) => all.slice(at).join(' ').startsWith(wanted));
  };
  const starts = rows.filter((row) => row.hit?.[0] === 0);
  return [...starts, ...rows.filter((row) => row.hit && row.hit[0] > 0), ...rows.filter((row) => !row.hit && like(row))];
}

/** The groups in their order for this text. */
function groups(context: InsertContext): InsertSection[] {
  const { groups: titles } = es.insert;
  const items = offered(context);
  const section = (name: InsertGroup): InsertSection => ({
    title: name === 'work' ? (context.group ?? titles.work) : titles[name],
    rows: items.filter((item) => item.group === name).map((item) => rowOf(item, '', context)),
  });
  const recent = context.recent.flatMap((id) => items.filter((item) => item.id === id)).map((item) => rowOf(item, '', context));
  const order = context.part
    ? [section('work'), section('text'), section('files'), section('data'), section('help')]
    : [{ title: titles.recent, rows: recent }, section('text'), section('files'), section('data'), section('work'), section('help')];
  return order.filter(({ rows }) => rows.length > 0);
}

/** What the menu says about the blocks that need an AI, when none is connected. */
function aiLine(rows: readonly InsertRow[]): string | null {
  const off = rows.filter((row) => row.off).length;
  if (off === 0) return null;
  return off > 1 ? es.insert.needsAi : es.insert.needsAiOne;
}

/**
 * The menu for what the author typed after «/»; null when it has nothing to say. A name of more than one word that is no
 * block's is a sentence going on, not a search: the menu goes away.
 */
export function insertMenu(query: string, context: InsertContext): InsertMenu | null {
  if (!query) {
    const sections = groups(context);
    return { sections, none: null, needsAi: aiLine(sections.flatMap(({ rows }) => rows)) };
  }
  const rows = found(query, context);
  if (rows.length > 0) return { sections: [{ title: null, rows }], none: null, needsAi: aiLine(rows) };
  if (/\s/.test(query)) return null;
  const { none, leave } = es.insert;
  const ways = [...(context.without.has('root') ? [] : [createRow(query)]), { id: 'leave', label: leave, about: null, icon: 'pilcrow', hit: null, off: false } as const];
  return { sections: [{ title: null, rows: ways }], none: fill(none, { name: query }), needsAi: null };
}

function createRow(name: string): InsertRow {
  return { id: 'createRoot', label: fill(es.insert.createRoot, { name }), about: null, icon: 'network', hit: null, off: false };
}

/** Something that can be named after «@» or «[[»: a root or a branch. */
export interface Named {
  readonly id: string;
  readonly label: string;
  /** Other names it is found by. */
  readonly also: readonly string[];
  readonly icon: string;
}

/** How many names a list shows: the author types on to find the others. */
const NAMES_SHOWN = 8;

/** The menu for what the author typed after «@» or «[[»; null when nothing is called that and nothing can be made of it. */
export function namesMenu(query: string, names: readonly Named[], canCreate: boolean): InsertMenu | null {
  const wanted = folded(query);
  const starts = ({ label, also }: Named): boolean => [label, ...also].some((name) => folded(name).startsWith(wanted));
  const holds = ({ label, also }: Named): boolean => [label, ...also].some((name) => folded(name).includes(wanted));
  const fits = [...names.filter(starts), ...names.filter((name) => !starts(name) && holds(name))].slice(0, NAMES_SHOWN);
  const rows = fits.map(({ id, label, icon }): InsertRow => ({ id: `pick:${id}`, label, about: null, icon, hit: hitIn(label, query), off: false }));
  if (rows.length === 0 && (!canCreate || !query)) return null;
  return { sections: [{ title: null, rows: rows.length ? rows : [createRow(query)] }], none: null, needsAi: null };
}

/** Every row of a menu, in the order the arrow keys go through them. */
export function rowsOf(menu: InsertMenu): InsertRow[] {
  return menu.sections.flatMap(({ rows }) => [...rows]);
}
