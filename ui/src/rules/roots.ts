import { fill } from '../copy/es';
import type { MapView, RootCatalogue, RootGroup, RootSummary, RootType } from '../engine/bindings';

export interface RootTypeRows {
  readonly id: string;
  readonly label: string;
  /** The type the row lists; none for the row that gathers several types under one heading, and for the unknown ones. */
  readonly kind: RootType | null;
  /** The types the row lists, each keeping its own icon on its roots. */
  readonly members: readonly RootType[];
  readonly icon: string;
  readonly roots: RootSummary[];
  readonly groups: (RootGroup & { readonly roots: RootSummary[] })[];
}

const nameOrder = new Intl.Collator('es', { sensitivity: 'base' });

function compareRoots(a: RootSummary, b: RootSummary): number {
  return ((a.order ?? Infinity) - (b.order ?? Infinity)) || nameOrder.compare(a.name, b.name);
}

export function reorderSiblings(roots: readonly RootSummary[], id: string, targetId: string, before: boolean): RootSummary[] {
  const root = roots.find((item) => item.id === id);
  if (!root || root.malformed || id === targetId) return [];
  const siblings = roots.filter((item) => !item.malformed && item.typeId === root.typeId && item.groupId === root.groupId)
    .sort(compareRoots);
  const remaining = siblings.filter((item) => item.id !== id);
  const destination = remaining.findIndex((item) => item.id === targetId);
  if (destination < 0) return [];
  remaining.splice(destination + (before ? 0 : 1), 0, root);
  return remaining.every((item, index) => item === siblings[index]) ? [] : remaining;
}

function searchable(value: string): string {
  return value.toLocaleLowerCase('es').normalize('NFC');
}

export function rootGroups(catalogue: RootCatalogue | undefined, query: string, other: string, includeType: string | null): RootTypeRows[] {
  if (!catalogue) return [];
  const needle = searchable(query.trim());
  const matching = catalogue.roots
    .filter((root) => [root.name, ...root.aliases, ...root.formerNames].some((value) => searchable(value).includes(needle)))
    .sort(compareRoots);
  const types = new Set(catalogue.types.map((type) => type.id));
  const rows: RootTypeRows[] = catalogue.types.map((type) => {
    const groups = catalogue.groups.filter((group) => group.typeId === type.id);
    const groupIds = new Set(groups.map((group) => group.id));
    const roots = matching.filter((root) => root.typeId === type.id);
    return {
      id: type.id,
      kind: type,
      members: [type],
      label: type.plural,
      icon: type.icon,
      roots: roots.filter((root) => root.groupId === null || !groupIds.has(root.groupId)),
      groups: groups.map((group) => ({ ...group, roots: roots.filter((root) => root.groupId === group.id) }))
        .filter((group) => !needle || group.roots.length > 0),
    };
  });
  const unknown = matching.filter((root) => !types.has(root.typeId));
  if (unknown.length) rows.push({ id: '', kind: null, members: [], label: other, icon: 'file-text', roots: unknown, groups: [] });
  return gathered(rows).filter((group) => group.roots.length || group.groups.length || group.members.some((type) => type.id === includeType));
}

/**
 * The types whose kit names the same navigator heading stand under it as one row, in the kit's order, each root keeping its
 * own type's icon («Hilos y arcos»); the other types stand alone.
 */
function gathered(rows: readonly RootTypeRows[]): RootTypeRows[] {
  const out: RootTypeRows[] = [];
  const at = new Map<string, number>();
  for (const row of rows) {
    const name = row.kind?.navigatorGroup?.trim();
    const index = name ? at.get(name) : undefined;
    const first = index === undefined ? undefined : out[index];
    if (name && index !== undefined && first) {
      out[index] = { ...first, members: [...first.members, ...row.members], roots: [...first.roots, ...row.roots], groups: [...first.groups, ...row.groups] };
    } else if (name) {
      at.set(name, out.length);
      out.push({ ...row, id: `navigator:${name}`, kind: null, label: name });
    } else out.push(row);
  }
  return out;
}

/**
 * The types of roots the lateral shows open the first time (PropLateral): the people of the work and the ties between them,
 * as the kit marks them; the rest start folded, so every type fits the first screen. A kit that marks none opens its first.
 */
export function openByDefault(rows: readonly RootTypeRows[]): ReadonlySet<string> {
  const marked = rows.filter((row) => row.kind?.relationMember === true || row.kind?.relation === true);
  return new Set((marked.length ? marked : rows.slice(0, 1)).map((row) => row.id));
}

export interface RootLink {
  readonly id: string;
  readonly name: string;
}

/** The roots the map draws a line from (`from`) and to (`to`) the given root, once each and by name. */
export function rootLinks(view: MapView, rootId: string): { readonly from: RootLink[]; readonly to: RootLink[] } {
  const names = new Map(view.nodes.map(({ root }) => [root.id, root.name]));
  const pick = (own: 'from' | 'to', other: 'from' | 'to'): RootLink[] => {
    const seen = new Set<string>();
    for (const edge of view.edges) {
      if (edge[own] === rootId && edge[other] !== rootId && names.has(edge[other])) seen.add(edge[other]);
    }
    return [...seen].map((id) => ({ id, name: names.get(id) ?? id }));
  };
  return { from: pick('to', 'from'), to: pick('from', 'to') };
}

/** The first and the latest version of a root file, as dates: when it was made and when it last changed. */
export function rootHistory(versions: readonly { readonly at: number }[]): { readonly created: number; readonly changed: number | null } | null {
  const newest = versions[0];
  const oldest = versions.at(-1);
  if (!newest || !oldest) return null;
  return { created: oldest.at, changed: versions.length > 1 ? newest.at : null };
}

/** A piece of a field's value: its words, and the root a Markdown link in it names when the work has that root. */
export interface ValuePiece {
  readonly text: string;
  readonly rootId: string | null;
  /** Which Markdown link of the value it is, from 0; none for plain words. */
  readonly link: number | null;
}

const VALUE_LINK = /\[([^\]\n]*)\]\(\s*<?([^)\s>]*)>?\s*\)/g;

/** The file part of a link's target, decoded: none for a web address, an absolute path or an anchor of the same file. */
function relativeTarget(target: string): string | null {
  const bare = target.split(/[#?]/, 1)[0] ?? '';
  if (!bare || /^[a-z]+:/i.test(bare) || bare.startsWith('/')) return null;
  try {
    return decodeURIComponent(bare);
  } catch {
    return bare;
  }
}

/** The root id a link of a root's file points at: its target read from the file's folder, kept only when it is a root the work has. */
function linkedRoot(fromId: string, target: string, known: ReadonlySet<string>): string | null {
  const relative = relativeTarget(target);
  if (relative === null) return null;
  const parts = fromId.split('/').slice(0, -1);
  for (const part of relative.split('/')) {
    if (part === '..') parts.pop();
    else if (part && part !== '.') parts.push(part);
  }
  const id = parts.join('/');
  return known.has(id) ? id : null;
}

/** Whether a value holds a Markdown link: it is shown with the link's words, never with its marks. */
export function hasLink(value: string): boolean {
  return new RegExp(VALUE_LINK.source).test(value);
}

/** A field's value as its pieces: every Markdown link shows its words, and opens a root when it names one the work has. */
export function valuePieces(value: string, fromId: string, known: ReadonlySet<string>): ValuePiece[] {
  const pieces: ValuePiece[] = [];
  let from = 0;
  for (const match of value.matchAll(VALUE_LINK)) {
    const at = match.index;
    if (at > from) pieces.push({ text: value.slice(from, at), rootId: null, link: null });
    pieces.push({ text: match[1] ?? '', rootId: linkedRoot(fromId, match[2] ?? '', known), link: pieces.filter((piece) => piece.link !== null).length });
    from = at + match[0].length;
  }
  if (from < value.length) pieces.push({ text: value.slice(from), rootId: null, link: null });
  return pieces;
}

/** The path a root's file writes to reach another root's file: `../places/house.md` from a character to a place. */
export function relativeLink(fromId: string, toId: string): string {
  const from = fromId.split('/').slice(0, -1);
  const to = toId.split('/');
  let shared = 0;
  while (shared < from.length && shared < to.length - 1 && from[shared] === to[shared]) shared += 1;
  const up = from.length - shared;
  return [...Array<string>(up).fill('..'), ...to.slice(shared)].join('/') || toId;
}

/** A value with its `n`th Markdown link naming another root, in the file's own way of linking; the rest of the value is as it was. */
export function withLinkTo(value: string, n: number, name: string, path: string): string {
  let at = 0;
  return value.replace(VALUE_LINK, (match) => {
    const here = at;
    at += 1;
    return here === n ? `[${name}](${path})` : match;
  });
}

/** The words that say what a root replaced: a numbered file of a folder, a note further down, and «de la» / «del» before a folder. */
export interface OriginalWords {
  readonly numbered: string;
  readonly note: string;
  readonly then: string;
  readonly last: string;
  readonly of: { readonly la: string; readonly el: string; readonly las: string; readonly los: string };
}

/** «de la biblia», «del grafo», «de las notas»: the folder's name with the article its ending asks for in Spanish. */
function ofFolder(folder: string, of: OriginalWords['of']): string {
  const word = folder.toLocaleLowerCase('es');
  const article = word.endsWith('as') ? of.las : word.endsWith('os') ? of.los : word.endsWith('a') ? of.la : of.el;
  return fill(article, { w: folder });
}

/** One original a root replaces, in words and never as a path: «la ficha 04 de la biblia», «su nota del grafo». */
function originalWords(path: string, words: OriginalWords): string {
  const parts = path.split('/').filter(Boolean);
  const [folder] = parts;
  const file = parts.at(-1) ?? path;
  if (!folder || parts.length < 2) return file.replace(/\.md$/, '');
  const number = parts.length === 2 ? /^(\d+)[-_ ]/.exec(file)?.[1] : undefined;
  return number ? fill(words.numbered, { n: number, of: ofFolder(folder, words.of) }) : fill(words.note, { of: ofFolder(folder, words.of) });
}

/** What a root replaces, in one plain sentence: «Sustituye a la ficha 04 de la biblia y a su nota del grafo.»; nothing when it replaced none. */
export function replacedLine(originals: readonly string[], words: OriginalWords & { readonly replaces: string }): string | null {
  const said = [...new Set(originals.map((path) => originalWords(path, words)))];
  const last = said.at(-1);
  if (!last) return null;
  const list = said.length > 1 ? `${said.slice(0, -1).join(words.then)}${words.last}${last}` : last;
  return fill(words.replaces, { originals: list });
}
