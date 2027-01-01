// Plain TypeScript, no framework: what other programs did to the texts of the open work, as the notice says it (E16, CambiosFuera).
import { agree, es, fill } from '../../copy/es';
import type { BranchNode, DocumentKind, Gender, OutsideFile, OutsideKind, OutsideNotice, OutsidePassage, PlaceKind, RevealTarget, RootType, WorkDocument } from '../../engine/bindings';
import { dayAndTimeWords } from '../phrases';
import { listName } from '../tree/tree';

const copy = es.outsideFiles;

/** The most files the notice lists; past them it shows two and offers the list, so that it never covers the text. */
export const LISTED = 3;
const FIRST = 2;

/** What the open work knows that names its texts. */
export interface OutsideNames {
  readonly nodes: readonly BranchNode[];
  readonly documents: readonly WorkDocument[];
  readonly types: readonly RootType[];
}

/** One file, as the notice names it. */
export interface OutsideRow {
  readonly id: string;
  readonly place: PlaceKind;
  readonly change: OutsideKind;
  /** «8 (II)», «Theo», «la Escaleta»: as a sentence names it. */
  readonly name: string;
  /** «8 (II) · Nora»: as a list names it. */
  readonly full: string;
  readonly icon: string;
  readonly noun: string;
  readonly gender: Gender;
  /** The gender of `noun`, where the name has its own: «la Semilla» is «este documento». */
  readonly nounGender?: Gender;
}

/** What the card says of one file: its title, the line under it and what can be done. */
export interface OutsideWords {
  readonly title: string;
  readonly body: string;
}

const capital = (text: string): string => text.charAt(0).toUpperCase() + text.slice(1);

/** A document of the work as a sentence names it: by its own name when the kit or the author gave it one. */
export function documentPhrase(name: string | null, kind: DocumentKind): string {
  return name === null || name === es.documents[kind] ? copy.documents[kind] : fill(copy.ownName, { name });
}

/** «de la Escaleta», «del Tono», «de 8 (III)». */
export function ofPhrase(sentence: string): string {
  return sentence.replace(/\bde el /, 'del ');
}

function branchRow(node: BranchNode, nodes: readonly BranchNode[]): Omit<OutsideRow, 'id' | 'place' | 'change'> {
  const { noun, gender } = node.level;
  return { name: node.code, full: listName(node, nodes), icon: 'file-text', noun, gender };
}

function documentRow(document: WorkDocument): Omit<OutsideRow, 'id' | 'place' | 'change'> {
  const usual = es.documents[document.kind];
  const gender: Gender = (document.name ?? usual) === usual ? copy.documentGenders[document.kind] : 'masculine';
  const name = documentPhrase(document.name, document.kind);
  return { name, full: document.name ?? usual, icon: 'file-text', noun: copy.nouns.document, gender, nounGender: 'masculine' };
}

function otherRow(file: OutsideFile, types: readonly RootType[]): Omit<OutsideRow, 'id' | 'place' | 'change'> {
  const named = { name: file.name, full: file.name };
  if (file.place === 'root') {
    return { ...named, icon: types.find((kind) => kind.id === file.typeId)?.icon ?? 'file-text', noun: copy.nouns.root, gender: 'feminine' };
  }
  if (file.place === 'entry') return { ...named, icon: 'file-text', noun: copy.nouns.entry, gender: 'feminine' };
  return { ...named, icon: 'file-text', noun: copy.nouns.file, gender: 'masculine' };
}

export function outsideRow(file: OutsideFile, { nodes, documents, types }: OutsideNames): OutsideRow {
  const node = nodes.find((one) => one.id === file.id);
  const document = documents.find((one) => one.id === file.id);
  const named = node ? branchRow(node, nodes) : document ? documentRow(document) : otherRow(file, types);
  return { ...named, id: file.id, place: file.place, change: file.change };
}

/** The files of a notice with those of the one she has not looked at yet: one line for each, as it is now. */
export function joinedFiles(before: readonly OutsideFile[], news: readonly OutsideFile[]): OutsideFile[] {
  const joined = new Map(before.map((file) => [file.id, file]));
  for (const file of news) {
    const known = joined.get(file.was ?? file.id);
    if (file.was) joined.delete(file.was);
    // A text she was told is new goes on being new while other programs write in it.
    joined.set(file.id, known?.change === 'new' && file.change !== 'missing' ? { ...file, change: 'new' } : file);
  }
  return [...joined.values()];
}

/** Whether every file is here as the other program left it: then the notice may say so. */
const upToDate = (rows: readonly OutsideRow[]): boolean => rows.every((row) => row.change !== 'missing' && row.change !== 'unreadable');

function when(notice: Pick<OutsideNotice, 'at'>, now: number): string {
  return `${capital(dayAndTimeWords(notice.at, now))}.`;
}

/** What the notice says of one file. `marked` is for the part she has open, whose new words are marked in its text. */
export function oneWords(row: OutsideRow, notice: Pick<OutsideNotice, 'at'>, now: number, marked: boolean): OutsideWords {
  const { name, noun, gender, nounGender = gender } = row;
  switch (row.change) {
    case 'missing':
      return { title: capital(fill(copy.missing, { name })), body: agree(copy.missingWhy, gender) };
    case 'renamed':
      return { title: capital(fill(copy.renamed, { name })), body: fill(agree(copy.renamedWhy, nounGender), { noun }) };
    case 'unreadable':
      return { title: capital(fill(copy.unreadable, { name })), body: agree(copy.unreadableWhy, gender) };
    case 'new':
      return { title: copy.changedOther, body: `${when(notice, now)} ${copy.upToDateOne}` };
    default:
      if (marked) return { title: fill(agree(copy.openOne, nounGender), { noun }), body: copy.marked };
      return { title: capital(fill(copy.changedOne, { name })), body: `${when(notice, now)} ${copy.upToDateOne}` };
  }
}

/** What the notice says of several files at once. */
export function manyWords(rows: readonly OutsideRow[], notice: Pick<OutsideNotice, 'at' | 'kept'>, now: number): OutsideWords {
  const said = rows.length <= LISTED && notice.kept ? copy.upToDateKept : copy.upToDateMany;
  return { title: fill(copy.changedMany, { count: String(rows.length) }), body: upToDate(rows) ? `${when(notice, now)} ${said}` : when(notice, now) };
}

/** The files the notice lists: all of a few, the first two of many. */
export function listedRows(rows: readonly OutsideRow[]): readonly OutsideRow[] {
  return rows.length <= LISTED ? rows : rows.slice(0, FIRST);
}

/** What stays at the foot once the notice is closed without looking: «3 cambios de fuera». */
export function lineWords(count: number): string {
  return count === 1 ? copy.lineOne : fill(copy.lineMany, { count: String(count) });
}

/** What becomes of a file, beside its name in the list. */
export function stateWord(row: OutsideRow): string {
  return agree(copy.states[row.change], row.gender);
}

/** What the button of a line says: a new text opens, any other shows what became of it under its line. */
export function rowButton(row: OutsideRow, shown: boolean, few: boolean): string {
  if (row.change === 'new') return copy.open;
  if (shown) return copy.hide;
  return few && row.change === 'changed' ? copy.seeChanges : copy.see;
}

/** What a changed field is called: its name in the kit, or a word for what Vivarium keeps in a part's header. */
export function fieldLabel(passage: OutsidePassage): string | null {
  if (passage.label === null) return null;
  const known = (copy.fields as Readonly<Record<string, string>>)[passage.label];
  const ofTheKit = !/^[a-z][a-z0-9_]*(-[a-z0-9_]+)*$/.test(passage.label);
  return known ?? (ofTheKit ? passage.label : copy.otherField);
}

export function outsideTarget(row: Pick<OutsideRow, 'id' | 'place'>, workId: string): RevealTarget {
  if (row.place === 'root') return { kind: 'root', workId, rootId: row.id };
  return row.place === 'branch' || row.place === 'document' ? { kind: 'branch', workId, branchId: row.id } : { kind: 'work', workId };
}

/** The tree with the parts another program gave another place found at the one they have now. */
export function movedNodes(nodes: readonly BranchNode[], moved: ReadonlyMap<string, string>): BranchNode[] {
  const at = (id: string): string => moved.get(id) ?? id;
  return nodes.map((node) => ({ ...node, id: at(node.id), parentId: node.parentId === null ? null : at(node.parentId) }));
}
