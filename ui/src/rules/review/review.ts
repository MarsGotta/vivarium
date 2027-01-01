// Plain TypeScript, no framework: what «Revisar» says of the readings the AI has made, and which reading a comment comes from.
import { agree, es, fill } from '../../copy/es';
import type { Comment, CommentLabel, CommentMessage, Gender, LastReading, ReviewReading } from '../../engine/bindings';
import { capitalize, dayWords, joinWith } from '../phrases';
import { clockOf } from '../time';

/** «sin comentarios», «1 comentario», «3 comentarios». */
export function commentsLine(count: number): string {
  const words = es.review.comments;
  return count === 0 ? words.none : count === 1 ? words.one : fill(words.many, { n: String(count) });
}

const secondsOf = (iso: string): number => Date.parse(iso) / 1000;

/** «hoy, 14:41», «ayer, 22:10». */
export function readWhen(at: string, now: number): string {
  const then = secondsOf(at);
  return fill(es.review.when, { day: dayWords(then, now), time: clockOf(then).time });
}

/** «leída hoy, 14:41», or «Leída hoy, 14:41» where it opens the line. */
export function readLine(last: LastReading, gender: Gender, now: number, opens = false): string {
  const line = fill(agree(es.review.readAt, gender), { when: readWhen(last.at, now) });
  return opens ? capitalize(line) : line;
}

const counted = (n: number, words: { one: string; many: string }): string => (n === 0 ? '' : n === 1 ? words.one : fill(words.many, { n: String(n) }));

/** «Has cambiado 2 párrafos desde la última lectura.»; nothing when it was never read or is the same. */
export function changedLine(last: LastReading | null): string {
  return counted(last?.changed ?? 0, { one: es.publish.changedOne, many: es.publish.changedMany });
}

/** «Última lectura: ayer, 22:10. Desde entonces has cambiado 2 párrafos.» */
export function lastReadLine(last: LastReading, now: number): string {
  const since = counted(last.changed, { one: es.review.changedOne, many: es.review.changedMany });
  return `${fill(es.review.lastRead, { when: readWhen(last.at, now) })}${since ? ` ${since}` : ''}`;
}

/** «Historia y Escritura»: the readings a text has had, by the names the kit gives them. */
export function readingNames(last: LastReading, offered: readonly ReviewReading[]): string {
  return joinWith(last.readings.flatMap(({ id }) => offered.find((reading) => reading.id === id)?.label ?? []), es.review.and);
}

/** A group of comments under one name: a reading of the kit, a label no reading has, or the author's own. */
export interface CommentGroup {
  readonly id: string;
  /** The name on a comment: «Historia», «Tuyo». */
  readonly label: string;
  /** The name in the menu that filters: «Tuyos». */
  readonly plural: string;
  readonly labels: readonly CommentLabel[];
  /** What a label says besides its group's name, when a group takes in several: «voz». */
  readonly info: boolean;
  readonly own: boolean;
}

const ORDER: readonly CommentLabel[] = ['continuidad', 'norma', 'oficio', 'voz', 'gusto'];
/** The author's own comments are of no reading. */
export const OWN = 'own';

/** The groups the comments of a work fall in, in the order the menu lists them: what was read, then hers. */
export function commentGroups(readings: readonly ReviewReading[]): readonly CommentGroup[] {
  const groups: CommentGroup[] = [];
  for (const label of ORDER) {
    if (groups.some(({ labels }) => labels.includes(label))) continue;
    const reading = readings.find(({ labels }) => labels.includes(label));
    const name = reading?.label ?? es.comments.labels[label];
    groups.push({ id: reading?.id ?? label, label: name, plural: name, labels: reading?.labels ?? [label], info: label === 'continuidad', own: false });
  }
  return [...groups, { id: OWN, label: es.comments.ownLabel, plural: es.comments.ownFilter, labels: [], info: false, own: true }];
}

/** «Tú:», «Codex:»: who wrote a message of a comment. The ones kept before it was noted were Claude's. */
export function speaker({ author, model }: Pick<CommentMessage, 'author' | 'model'>): string {
  return author === 'author' ? es.comments.you : fill(es.comments.replied, { model: es.settings.modelNames[model ?? 'claude'] });
}

/** The group of a comment. */
export function groupOf(comment: Pick<Comment, 'author' | 'label'>, groups: readonly CommentGroup[]): CommentGroup | null {
  if (comment.author === 'author') return groups.find(({ id }) => id === OWN) ?? null;
  const { label } = comment;
  return label ? groups.find(({ labels }) => labels.includes(label)) ?? null : null;
}

/** The open comments of a part counted by the group each falls in. */
export interface OpenComments {
  readonly label: string;
  /** Whether they are the author's own. */
  readonly own: boolean;
  readonly count: number;
}

/** The open comments of a part by group, in the order the groups go; a group with none is left out. */
export function openByGroup(comments: readonly Comment[], readings: readonly ReviewReading[]): readonly OpenComments[] {
  const groups = commentGroups(readings);
  const open = comments.filter(({ status }) => status === 'open');
  return groups.flatMap((group) => {
    const count = open.filter((comment) => groupOf(comment, groups) === group).length;
    return count ? [{ label: group.label, own: group.own, count }] : [];
  });
}

/** «voz», beside the group's name, when the group takes in more than one thing and this is not the one it is known by. */
export function finerLabel(comment: Pick<Comment, 'author' | 'label'>, group: CommentGroup | null): string | null {
  const { label } = comment;
  if (comment.author === 'author' || !label || !group || group.labels.length < 2 || label === ORDER.find((one) => group.labels.includes(one))) return null;
  return es.comments.labels[label].toLowerCase();
}

/** The characters a comment keeps of each side of its fragment (`crates/core/src/notebook/comments.rs`). */
const KEPT = 32;

/** The words around a cut, from what the comment kept of each side: whole ones, of the fragment's own paragraph. */
export function aroundCut({ prefix, suffix }: Pick<Comment, 'prefix' | 'suffix'>): { before: string; after: string } {
  const paragraphs = (side: string) => side.split(/\n[ \t\r]*\n/);
  const [before, after] = [paragraphs(prefix), paragraphs(suffix)];
  // A side kept to its full length may begin or end in the middle of a word, unless its paragraph does before that.
  const cut = (side: string, parts: string[]) => parts.length === 1 && [...side].length === KEPT;
  const oneLine = (words: string) => words.replace(/\s*\n\s*/g, ' ');
  return {
    before: oneLine(cut(prefix, before) ? before[0].replace(/^\S*\s*/, '') : before[before.length - 1]),
    after: oneLine(cut(suffix, after) ? after[0].replace(/\s*\S*$/, '') : after[0]),
  };
}

interface Listed {
  readonly comment: Pick<Comment, 'author' | 'status'>;
  readonly ranges: readonly unknown[];
}

/**
 * Whether the part has comments and none is open under any label: the panel then says so, where a filter that only hides
 * open ones says nothing. A warning of Vivarium's own with no fragment left is in no list.
 */
export function noneLeftOpen(cards: readonly Listed[]): boolean {
  return cards.length > 0 && !cards.some(({ comment, ranges }) => comment.status === 'open' && (ranges.length > 0 || comment.author !== 'vivarium'));
}
