// What the comments panel shows, from the review cards the engine sends (`CommentCard[]`): the rows of the open or the resolved list,
// the label that tints each one, who wrote it, its quote and what it proposes, and which actions it offers. The rules are the
// desktop's (`ui/src/state/comments.store.ts`, `comment-card.html`); the words are the desktop's `es.comments`.
import { es, fill } from '@ui/copy/es';
import type { Comment, CommentAction, CommentCard, CommentLabel, CommentRange, CommentReason, ReviewReading } from '@engine/bindings';
import { commentGroups, groupOf, speaker } from '@ui/rules/review';

const LABELS: readonly CommentLabel[] = ['continuidad', 'norma', 'voz', 'oficio', 'gusto'];

/** The label of a comment: an author's own note is «gusto» when it has none. */
export function labelOf(comment: Comment): CommentLabel | null {
  return comment.label ?? (comment.author === 'author' ? 'gusto' : null);
}

/** Which of the four tones (`--vv-hilo-N`) tints the chip of a comment, as the board draws them. */
export function toneOfComment(comment: Comment): number {
  if (comment.author === 'author') return 0;
  switch (labelOf(comment)) {
    case 'continuidad':
      return 1;
    case 'oficio':
    case 'norma':
      return 2;
    case 'voz':
      return 3;
    default:
      return 2;
  }
}

/** The chip's word: «Tuyo» for the author's own notes, and for the rest the reading of the kit it comes from: «Historia». */
export function chipWord(comment: Comment, readings: readonly ReviewReading[] = []): string {
  const label = labelOf(comment);
  return groupOf(comment, commentGroups(readings))?.label ?? (label ? es.comments.labels[label] : '');
}

export type CommentState = 'open' | 'accepted' | 'rejected' | 'resolved';

export interface CommentRow {
  readonly id: string;
  readonly chip: string;
  readonly tone: number;
  readonly state: CommentState;
  /** «Aceptado», «Rechazado» or «Propuesta actualizada»: what the line under the chip says, if anything. */
  readonly byline: string;
  readonly quote: string;
  /** What the author's words would become, when the comment proposes it. */
  readonly proposal: string | null;
  readonly rationale: string;
  readonly thread: readonly { readonly who: string; readonly text: string }[];
  /** The root a continuity comment is about: «Ir a Clara». */
  readonly root: string | null;
  readonly ranges: readonly CommentRange[];
  readonly detached: boolean;
  readonly own: boolean;
  readonly acceptable: boolean;
  readonly rejectable: boolean;
  /** A reply or «Mandar a la IA» needs the AI through the Mac: it is drawn and does nothing yet. */
  readonly askable: 'reply' | 'send' | null;
  /** The exact text that would be written in the author's words when she accepts: before and after. */
  readonly raw: { readonly before: string; readonly after: string } | null;
}

function rowOf(card: CommentCard, readings: readonly ReviewReading[]): CommentRow {
  const { comment, ranges } = card;
  const own = comment.author === 'author';
  const state: CommentState = comment.status === 'open' ? 'open' : comment.status;
  const open = state === 'open';
  const privateNote = own && comment.thread.length === 0;
  return {
    id: comment.id,
    chip: chipWord(comment, readings),
    tone: toneOfComment(comment),
    state,
    byline: state === 'accepted' ? es.comments.accepted : state === 'rejected' ? es.comments.rejected : comment.proposalUpdated ? es.comments.updated : '',
    quote: comment.quote,
    proposal: comment.proposal,
    rationale: comment.author === 'vivarium' ? fill(es.roots.formerRationale, { name: comment.quote }) : comment.rationale,
    thread: comment.thread.map((message) => ({ who: speaker(message), text: message.text })),
    root: comment.root,
    ranges,
    detached: open && ranges.length === 0,
    own,
    acceptable: open && comment.proposal !== null,
    rejectable: open && (comment.author === 'ai' || comment.proposal !== null),
    askable: !open || comment.author === 'vivarium' ? null : privateNote ? 'send' : 'reply',
    raw: comment.proposal === null ? null : { before: comment.quote, after: comment.proposal },
  };
}

export interface CommentList {
  /** The rows the list shows now: the open ones with a place in the text, or the decided ones. */
  readonly rows: readonly CommentRow[];
  /** The open ones whose words are no longer there. */
  readonly detached: readonly CommentRow[];
  /** How many open comments have a place in the text: «Comentarios · 3». */
  readonly open: number;
  /** Whether any comment is decided: only then is there a second list to switch to. */
  readonly hasResolved: boolean;
  /** The labels there are, in the desktop's order, for the filter. */
  readonly labels: readonly CommentLabel[];
  /** No comment of any kind. */
  readonly nothing: boolean;
}

/** The list for a state and, optionally, a label filter, as the desktop's `CommentsStore` computes it. */
export function commentList(cards: readonly CommentCard[] | null, options: { resolved?: boolean; label?: CommentLabel | null; readings?: readonly ReviewReading[] } = {}): CommentList {
  const all = cards ?? [];
  const label = options.label ?? null;
  const filtered = all.filter((card) => label === null || labelOf(card.comment) === label);
  const resolved = options.resolved ?? false;
  const rows = filtered
    .filter(({ comment, ranges }) => (resolved ? comment.status !== 'open' : comment.status === 'open' && ranges.length > 0))
    .map((card) => rowOf(card, options.readings ?? []));
  const detached = resolved
    ? []
    : filtered.filter(({ comment, ranges }) => comment.author !== 'vivarium' && comment.status === 'open' && ranges.length === 0).map((card) => rowOf(card, options.readings ?? []));
  const labels = LABELS.filter((known) => all.some(({ comment }) => labelOf(comment) === known));
  return {
    rows,
    detached,
    open: all.filter(({ comment, ranges }) => comment.status === 'open' && ranges.length > 0).length,
    hasResolved: filtered.some(({ comment }) => comment.status !== 'open'),
    labels,
    nothing: rows.length === 0 && detached.length === 0 && !resolved && !filtered.some(({ comment }) => comment.status !== 'open') && labels.length === 0,
  };
}

/** The title of the sheet's segment: «Comentarios · 3», or «Comentarios» when none is open. */
export function commentsTitle(open: number): string {
  return open > 0 ? `Comentarios · ${open}` : 'Comentarios';
}

/** The action the engine takes for a button, with the ids and ranges the card holds. */
export function actionFor(row: CommentRow, kind: 'accept' | 'resolve' | 'delete' | 'reject', reason: CommentReason | null = null): CommentAction | null {
  switch (kind) {
    case 'accept':
      return row.proposal === null ? null : { kind: 'accept', id: row.id, ranges: [...row.ranges], quote: row.quote, proposal: row.proposal };
    case 'reject':
      return { kind: 'reject', id: row.id, proposal: row.proposal, reason };
    case 'resolve':
      return { kind: 'resolve', id: row.id };
    case 'delete':
      return { kind: 'delete', id: row.id };
  }
}

/** The note an author leaves on what she selected. */
export function noteAction(id: string, ranges: readonly CommentRange[], text: string): CommentAction | null {
  const trimmed = text.trim();
  return trimmed === '' || ranges.length === 0 ? null : { kind: 'note', id, ranges: [...ranges], text: trimmed };
}

/** «Texto exacto: «antes» → «después»», the raw words a proposal writes, as JSON strings so that spaces and line ends show. */
export function exactLine(raw: { before: string; after: string }): string {
  return `${JSON.stringify(raw.before)} → ${JSON.stringify(raw.after)}`;
}
