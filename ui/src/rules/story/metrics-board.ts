// Plain TypeScript, no framework: what Métricas says of the board the engine counted. The Mac draws it and the phone can.
import { es, fill } from '../../copy/es';
import type { BoardColumn, BoardRow, BranchStatus, Gender, MetricsBoard, Question, TypeInfo } from '../../engine/bindings';
import { publishedType } from '../phrases';
import { pairName } from './metrics';

/** The words of the kit for what is written: «parte», «partes», and its gender. */
export interface PartWords {
  readonly noun: string;
  readonly plural: string;
  readonly gender: Gender;
}

/** The words of the level the work publishes; a kit that names none says «parte». */
export function partWords(types: readonly TypeInfo[]): PartWords {
  const part = publishedType(types);
  return { noun: part?.noun ?? es.metrics.noun, plural: part?.plural ?? es.board.parts, gender: part?.gender ?? 'feminine' };
}

const feminine = (words: PartWords): boolean => words.gender === 'feminine';
export const nounFor = (words: PartWords, count: number): string => (count === 1 ? words.noun : words.plural);
/** «una parte», «un capítulo». */
export const oneOf = (words: PartWords): string => `${feminine(words) ? 'una' : 'un'} ${words.noun}`;
/** «esa parte», «ese capítulo». */
export const thatOf = (words: PartWords): string => `${feminine(words) ? 'esa' : 'ese'} ${words.noun}`;
/** «la primera parte», «el primer capítulo». */
export const firstOf = (words: PartWords): string => `${feminine(words) ? 'la primera' : 'el primer'} ${words.noun}`;
/** «de la quinta», «del quinto». */
export const fromFifth = (words: PartWords): string => (feminine(words) ? 'de la quinta' : 'del quinto');
export const latestWord = (words: PartWords): string => (feminine(words) ? 'Últimas' : 'Últimos');
export const everyWord = (words: PartWords): string => (feminine(words) ? 'todas' : 'todos');

/** The written parts it takes before anything is asked (the engine holds the same number). */
export const QUESTIONS_FROM = 5;

/** How dark a square is: nothing, then little, some and much. */
export function cellLevel(count: number): 0 | 1 | 2 | 3 {
  if (count === 0) return 0;
  return count < 3 ? 1 : count < 5 ? 2 : 3;
}

export function fewNote(written: number, words: PartWords): string | null {
  if (written === 0 || written >= QUESTIONS_FROM) return null;
  return fill(es.board.few, { count: String(written), noun: nounFor(words, written), fromNth: fromFifth(words) });
}

/** A question as a sentence: its subject, which the page makes bold, and the rest. */
export interface Asked {
  readonly subject: string;
  readonly rest: string;
}

/** A numbered part is told by its number alone (LibreMetricas): «1.2», not «1.2 · Agua y sal». */
function shortPlace(board: MetricsBoard, column: number | null): string {
  const whole = column === null ? '' : board.columns[column]?.part.place ?? '';
  return /^\d+(\.\d+)+(?= · )/.exec(whole)?.[0] ?? whole;
}

export function questionText(question: Question, board: MetricsBoard, words: PartWords): Asked {
  const names = question.roots.map((root) => root.name);
  if (question.kind === 'apart') {
    return { subject: pairName(names[0] ?? '', names[1] ?? ''), rest: es.board.apart };
  }
  const place = shortPlace(board, question.column);
  const rest = question.kind === 'gone' ? es.board.gone : es.board.once;
  return { subject: names[0] ?? '', rest: fill(rest, { place, count: String(question.missed), plural: nounFor(words, question.missed) }) };
}

export const asideLabel = (count: number): string => (count === 1 ? es.board.asideOne : fill(es.board.asideMany, { count: String(count) }));

/** How someone is called in a line about who is there: their first name; anything else, its whole name. */
export function calledName(row: Pick<BoardRow, 'name' | 'person'>): string {
  return row.person ? row.name.split(/\s+/u)[0] ?? row.name : row.name;
}

/** Who is named in a part: the people, or everything. */
export function namesIn(board: MetricsBoard, at: number, peopleOnly: boolean): string[] {
  return board.rows.filter((row) => (row.counts[at] ?? 0) > 0 && (!peopleOnly || row.person)).map(calledName);
}

export function presentLine(board: MetricsBoard, at: number): string {
  const names = namesIn(board, at, true);
  if (names.length === 0) return '';
  return fill(names.length === 1 ? es.board.presentOne : es.board.present, { names: names.join(', ') });
}

export function timesLine(name: string, count: number): string {
  if (count === 0) return fill(es.board.notHere, { name });
  return count === 1 ? fill(es.board.oneTime, { name }) : fill(es.board.times, { name, count: String(count) });
}

export const timesShort = (count: number): string =>
  count === 0 ? es.board.nothing : count === 1 ? es.board.once1 : fill(es.board.many, { count: String(count) });

/** The columns a root is named in. */
export function seenIn(row: Pick<BoardRow, 'counts'>): number[] {
  return row.counts.flatMap((count, at) => (count > 0 ? [at] : []));
}

export interface Route {
  readonly lead: string;
  readonly appears: string;
  readonly first: string;
  readonly last: string;
  readonly longest: string;
  /** How many written parts have gone by since it last appeared. */
  readonly since: number;
}

/** The longest stretch without it between two appearances, and after which column. */
function widestGap(seen: readonly number[]): { gap: number; after: number } {
  return seen.slice(1).reduce((found, at, index) => {
    const gap = at - (seen[index] ?? 0) - 1;
    return gap > found.gap ? { gap, after: seen[index] ?? 0 } : found;
  }, { gap: 0, after: 0 });
}

function longestLine(board: MetricsBoard, seen: readonly number[], since: number, words: PartWords): string {
  const { gap, after } = widestGap(seen);
  if (since >= gap && since > 1) return fill(es.board.untilNow, { count: String(since), plural: nounFor(words, since) });
  if (!gap) return es.board.noGap;
  return fill(es.board.gapAfter, { count: String(gap), noun: nounFor(words, gap), place: board.columns[after]?.part.place ?? '' });
}

/** A root's way through the written parts. */
export function routeOf(board: MetricsBoard, row: BoardRow, words: PartWords): Route {
  const seen = seenIn(row);
  const since = board.columns.length - 1 - (seen.at(-1) ?? 0);
  const name = (at: number | undefined): string => (at === undefined ? '' : board.columns[at]?.part.name ?? '');
  return {
    lead: since > 3 ? fill(es.board.routeGone, { count: String(since), plural: nounFor(words, since) }) : es.board.routePresent,
    appears: fill(es.board.ofParts, { count: String(seen.length), total: String(board.columns.length), plural: words.plural }),
    first: name(seen[0]),
    last: name(seen.at(-1)),
    longest: longestLine(board, seen, since, words),
    since,
  };
}

/** Where a root appears before and after one column, in words. */
export function around(board: MetricsBoard, row: BoardRow, at: number): { before: string; after: string } {
  const seen = seenIn(row);
  const before = seen.filter((found) => found < at).at(-1);
  const after = seen.find((found) => found > at);
  return {
    before: before === undefined ? es.board.firstTime : board.columns[before]?.part.name ?? '',
    after: after === undefined ? es.board.notBack : board.columns[after]?.part.name ?? '',
  };
}

/** A paragraph's pace: short sentences run, long ones stop the scene. */
export function paceWord(words: number): string {
  if (words < 10) return es.board.shortSentences;
  return words < 17 ? es.board.mediumSentences : es.board.longSentences;
}

export const aboutPace = (words: number): string =>
  fill(words === 1 ? es.board.aboutOne : es.board.about, { kind: paceWord(words), count: String(words) });

/** The height of a paragraph's bar in pixels, out of the drawing's 124 for sentences of 26 words or more. */
export const barHeight = (words: number): number => Math.round(Math.min(words, 26) / 26 * 124) + 4;

/** The height of a bar of the small drawing in the list, in percent. */
export const smallBar = (words: number): number => Math.round(Math.min(words, 26) / 26 * 100);

/** The share of paragraphs with dialogue that the author's parts usually stay within: all but the tenth at each end. */
export function usualShare(columns: readonly Pick<BoardColumn, 'spokenShare'>[]): { low: number; high: number } | null {
  if (columns.length < QUESTIONS_FROM) return null;
  const shares = columns.map((column) => column.spokenShare).sort((a, b) => a - b);
  const edge = Math.floor(shares.length / 10);
  return { low: shares[edge] ?? 0, high: shares[shares.length - 1 - edge] ?? 0 };
}

/** The sentence after the share: the longest silence and what is usual. */
export function talkLine(column: Pick<BoardColumn, 'silence'>, usual: { low: number; high: number } | null): string {
  const silence = column.silence === 1 ? es.board.silenceOne : fill(es.board.silence, { count: String(column.silence) });
  return usual ? `${silence}${fill(es.board.usual, { low: String(usual.low), high: String(usual.high) })}` : silence;
}

/** The names of a root inside a sentence, to mark them: the sentence cut into stretches. */
export function marked(sentence: string, names: readonly string[]): { text: string; mark: boolean }[] {
  const wanted = names.filter((name) => name.trim()).sort((a, b) => b.length - a.length).map((name) => name.replace(/[.*+?^${}()|[\]\\]/g, '\\$&'));
  if (wanted.length === 0) return [{ text: sentence, mark: false }];
  const pattern = new RegExp(`(?<![\\p{L}\\p{N}])(${wanted.join('|')})(?![\\p{L}\\p{N}])`, 'giu');
  return sentence.split(pattern).map((text, at) => ({ text, mark: at % 2 === 1 })).filter((piece) => piece.text);
}

/** Where a part stands, in words: «publicada», «borrador». */
export function partStatus(status: BranchStatus | null, gender: Gender): string {
  if (status === 'published') return es.status.published[gender];
  if (status === 'approved') return es.state.approved[gender];
  if (status === 'scheduled') return es.state.scheduled[gender];
  return status === 'draft' ? es.status.draft : '';
}

/** What the author chose on «La historia», shown at the right. */
export type Picked =
  | { readonly kind: 'column'; readonly part: string }
  | { readonly kind: 'cell'; readonly root: string; readonly part: string }
  | { readonly kind: 'phrases'; readonly root: string; readonly part: string }
  | { readonly kind: 'route' | 'decide'; readonly root: string }
  | { readonly kind: 'shared'; readonly name: string };

/** Where «Abrir» or «Ir a» takes the author: a part, and when it says one, a paragraph of it. */
export interface PartTarget {
  readonly id: string;
  readonly block: number | null;
  readonly sentence: string;
}
