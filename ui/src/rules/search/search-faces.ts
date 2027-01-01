// Plain TypeScript, no framework: how a result of the search is named, in its row and at the right (P24).
import { es, fill } from '../../copy/es';
import { documentName } from '../documents/outline-views';
import { iconOf } from '../material/material';
import { needsSearch, placesTelling, standingOf } from '../notebook/notebook';
import { dayWords, statusWord } from '../phrases';
import { stateOf } from '../roots/roots-view';
import { listName } from '../tree/tree';
import type { Notebook, RetiredPlace, RootType, SearchArea, SearchContext, SearchPlace, SearchResult, SearchSpeaker, SearchSpot, SearchUnread, WorkView } from '../../engine/bindings';

/** What a face needs that the result does not say. */
export interface FaceWork {
  /** The icon of each type of root, by its id. */
  readonly rootIcons: ReadonlyMap<string, string>;
  /** How a list names each branch, by its id: «8 (III) · Nora». */
  readonly branchNames: ReadonlyMap<string, string>;
  /** The word each branch's row says for where it stands, by its id. */
  readonly statuses: ReadonlyMap<string, string>;
  /** The name of each document of the work, by its id. */
  readonly documentNames: ReadonlyMap<string, string>;
  /** Where each decision stands, by its id, once that is known. */
  readonly standings: ReadonlyMap<string, string>;
  /** What the work calls its material. */
  readonly materialName: string;
  /** «hoy», «ayer» or the day, for when a conversation was last written. */
  readonly when: (updatedAt: string) => string;
  /** The year it is, to leave it out of a date. */
  readonly year: number;
}

/** What a face is read from: the open work, the types of its roots and what reads where each decision stands. */
export interface FaceSources {
  readonly types: readonly RootType[];
  readonly work: Pick<WorkView, 'nodes' | 'documents'> | undefined;
  readonly materialName: string;
  readonly standings: ReadonlyMap<string, string>;
  /** Now, in seconds since 1970. */
  readonly now: number;
}

export function faceWorkOf({ types, work, materialName, standings, now }: FaceSources): FaceWork {
  const nodes = work?.nodes ?? [];
  return {
    rootIcons: new Map(types.map((type) => [type.id, type.icon])),
    branchNames: new Map(nodes.map((node) => [node.id, listName(node, nodes)])),
    statuses: new Map(nodes.map((node) => [node.id, statusWord(node)?.toLocaleLowerCase('es') ?? ''])),
    documentNames: new Map((work?.documents ?? []).map((one) => [one.id, one.kind === 'outline' ? documentName(work?.documents, 'outline') : es.documents[one.kind]])),
    materialName,
    standings,
    when: (updatedAt: string) => dayWords(Math.floor(Date.parse(updatedAt) / 1000), now),
    year: new Date(now * 1000).getFullYear(),
  };
}

/** Where each decision of the notebook stands, by its id, in the words of its row. */
export function decisionStandings(book: Notebook, places: readonly RetiredPlace[]): ReadonlyMap<string, string> {
  const entries = book.sections.filter((section) => section.kind === 'decision').flatMap((section) => section.entries);
  return new Map(entries.map((entry) => {
    const standing = standingOf(entry, needsSearch(entry) ? placesTelling(places, entry) : []);
    return [entry.id, es.notebook.standing[standing].toLocaleLowerCase('es')] as const;
  }));
}

export interface Face {
  readonly icon: string;
  readonly title: string;
  readonly small: string;
}

const TREE_ICONS = { zeed: 'sprout', tone: 'audio-lines', outline: 'list-ordered', whereWeAre: 'map-pin' } as const;
const NOTEBOOK_ICONS: Record<string, string> = { decision: 'flag', revision: 'history', note: 'sticky-note' };

type Place<A extends SearchPlace['area']> = Extract<SearchPlace, { area: A }>;

const joined = (...parts: readonly (string | null | undefined)[]): string => parts.filter(Boolean).join(' · ');

/** «13 de diciembre», with its year when it is not this one. */
export function dayOfEntry(date: string | null, year: number): string {
  const [, of, month, day] = /^(\d{4})-(\d{2})-(\d{2})/.exec(date ?? '') ?? [];
  if (!of) return date ?? '';
  const values = { day: String(Number(day)), month: es.when.months[Number(month) - 1] ?? '', year: of };
  return fill(Number(of) === year ? es.search.date : es.search.dateOfYear, values);
}

export function notebookKind(place: Place<'notebook'>): string {
  const known = es.search.notebookKinds as Record<string, string | undefined>;
  return known[place.entryKind] ?? place.kindLabel ?? place.entryKind;
}

/** What the branch sits in: the top level it belongs to, by its title when it has one; nothing for a top level itself. */
function inBranch(place: Place<'branches'>): string | null {
  return place.groupId === place.branchId ? null : place.groupTitle ?? place.groupLabel;
}

function conversationWhen(updatedAt: string, work: FaceWork): string {
  const when = work.when(updatedAt);
  return fill(when === es.when.today || when === es.when.yesterday ? es.search.conversationOf : es.search.conversation, { when });
}

/** A document as the work names it, or as the app does. */
function documentTitle(place: Place<'tree'>, work: FaceWork): string {
  return work.documentNames.get(place.documentId) ?? place.name ?? es.documents[place.document];
}

/** A place of the search as it is headed: the material by the name the work gives it. */
export function areaName(area: SearchArea, materialName: string): string {
  return area === 'material' ? materialName || es.material.viewName : es.search.areas[area];
}

/** What the page says it looks at, before a search; `material` is its name in a work that has some. */
export function introWords(material: string | null): string {
  return material === null ? es.search.intro : fill(es.search.introMaterial, { name: material || es.material.viewName });
}

/** What a thing of the material is, and where in it the sentence is said. */
function thingSmall(place: Place<'material'>, at: SearchSpot): string {
  const kinds = es.material.kinds as Record<string, string | undefined>;
  const line = at.kind === 'line' ? at : null;
  const page = line?.page ? fill(es.material.page, { page: String(line.page) }) : null;
  return joined(kinds[place.thing ?? ''], line?.time, page);
}

/** A branch as a list names it, or as a sentence does when the work no longer has it. */
function branchTitle(place: Place<'branches'>, work: FaceWork): string {
  return work.branchNames.get(place.branchId) ?? place.short;
}

/** How a row is listed: `grouped` under a line of its group, which already says where its branch is. */
interface Listed {
  readonly grouped?: boolean;
}

function branchFace(place: Place<'branches'>, work: FaceWork, { grouped }: Listed): Face {
  return { icon: 'file-text', title: branchTitle(place, work), small: joined(grouped ? null : inBranch(place), work.statuses.get(place.branchId)) };
}

function rootFace(place: Place<'roots'>, work: FaceWork): Face {
  return { icon: work.rootIcons.get(place.typeId) ?? 'file-text', title: place.name, small: joined(place.typeLabel, stateOf(place.status)) };
}

/** The row of a result: what it is in, and the little said beside it. */
export function faceOf(result: SearchResult, work: FaceWork, listed: Listed = {}): Face {
  const place = result.place;
  switch (place.area) {
    case 'branches':
      return branchFace(place, work, listed);
    case 'roots':
      return rootFace(place, work);
    case 'tree':
      return { icon: TREE_ICONS[place.document], title: documentTitle(place, work), small: result.section ?? '' };
    case 'notebook':
      return { icon: NOTEBOOK_ICONS[place.entryKind] ?? 'notebook', title: notebookKind(place), small: joined(dayOfEntry(place.date, work.year), work.standings.get(place.entryId)) };
    case 'material':
      return { icon: iconOf(place.thing), title: place.title, small: thingSmall(place, result.at) };
    case 'conversations':
      return { icon: 'messages-square', title: place.title, small: conversationWhen(place.updatedAt, work) };
  }
}

export interface Head {
  readonly over: string;
  readonly title: string;
}

/** The two lines over a result's sentences at the right. */
export function headOf(result: SearchResult, work: FaceWork): Head {
  const place = result.place;
  switch (place.area) {
    case 'branches':
    case 'roots':
    case 'material':
      return { over: faceOf(result, work).small, title: faceOf(result, work).title };
    case 'tree':
      return { over: joined(documentTitle(place, work), result.section), title: documentTitle(place, work) };
    case 'notebook':
      return { over: joined(notebookKind(place), dayOfEntry(place.date, work.year)), title: place.title };
    case 'conversations':
      return { over: conversationWhen(place.updatedAt, work), title: place.title };
  }
}

/** The name a sentence about the file uses: «8 (III)», a root's name, an entry's title. */
export function shortName(place: SearchPlace, work: FaceWork): string {
  switch (place.area) {
    case 'branches':
      return place.short;
    case 'roots':
      return place.name;
    case 'tree':
      return documentTitle(place, work);
    case 'notebook':
    case 'material':
    case 'conversations':
      return place.title;
  }
}

function speaker(who: SearchSpeaker): string {
  if (who.kind === 'author') return es.search.you;
  const names = es.settings.modelNames as Record<string, string | undefined>;
  return names[who.model ?? ''] ?? es.chat.ai;
}

/** A sentence with what it is in its file: a field's label, who speaks. */
export function saidAs(text: string, at: SearchSpot): string {
  if (at.kind === 'message') return fill(es.search.said, { who: speaker(at.speaker), text });
  if (at.kind === 'line') return at.speaker ? fill(es.search.said, { who: at.speaker, text }) : text;
  if (at.kind !== 'field') return text;
  const own = es.search.fields as Record<string, string | undefined>;
  const label = at.label ?? own[at.key];
  return label ? fill(es.search.field, { label, text }) : text;
}

/** The sentence before or after a result, as it is read at the right. */
export function contextLine(context: SearchContext | null): string | null {
  return context ? saidAs(context.text, context.at) : null;
}

/** «5 (II)», «5 (II) y 6 (I)»: what could not be looked at. */
export function unreadNames(unread: readonly SearchUnread[]): string {
  const names = unread.map((one) => one.label || areaName(one.area, ''));
  const last = names.pop() ?? '';
  return names.length ? `${names.join(', ')}${es.search.and}${last}` : last;
}
