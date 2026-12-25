// The second reading before a part is approved, as the phone draws it (iPhoneSegundaLectura): the desktop's card (`ui/src/rules/
// second-reading.ts`) said in the sheet's words, and the comments it left as the sheet lists them. Pure, so Jest runs it.
import { agree, es, fill } from '@ui/copy/es';
import type { CommentCard, ReviewReading, SecondReadingRun, Model } from '@engine/bindings';

import { bySecondReading, readingCard, refusedCard, reopenedCard, type CardContext, type ReadingCard, type Refused } from '../../../ui/src/rules/second-reading';

const copy = es.secondReading;
const nameOf = (model: Model): string => es.settings.modelNames[model];

export interface PhoneLens {
  readonly label: string;
  /** «leída», «leyendo…», or nothing for the one still to come. */
  readonly state: string;
}

export interface SheetCard extends ReadingCard {
  readonly lenses: readonly PhoneLens[];
}

/** What the sheet shows: the card of the reading under way or ended, of one that could not start, or of a part changed after it was
 * approved; none when there is nothing to say. */
export function sheetCard(
  state: { readonly run: SecondReadingRun | null; readonly refused: Refused | null; readonly reopened: boolean; readonly changesShown: boolean },
  context: CardContext,
): SheetCard | null {
  const { run, refused, reopened, changesShown } = state;
  const gender = context.part.level.gender;
  const card = refused ? refusedCard(refused, context) : run ? readingCard(run, context) : null;
  if (!card) return reopened ? { ...reopenedCard(context.part, changesShown), lenses: [] } : null;
  const lenses = card.phases.map(({ label, state: at }) => ({ label, state: at === 'done' ? agree(copy.lensDone, gender) : at === 'now' ? copy.lensNow : '' }));
  if (card.kind === 'reading' && run) return { ...card, title: fill(agree(copy.readingIt, gender), { model: nameOf(run.reader) }), lenses };
  if (card.kind === 'read' && run && run.comments > 0) {
    const title = fill(run.comments === 1 ? copy.leavesOne : copy.leavesMany, { model: nameOf(run.reader), n: String(run.comments) });
    // The comments are listed under it: the card's sentence about the panel is the desktop's.
    return { ...card, title, body: '', lenses };
  }
  return { ...card, lenses };
}

export interface FoundRow {
  readonly id: string;
  /** «Historia · párrafo 4». */
  readonly where: string;
  readonly text: string;
}

/** The open comments the second reading of `run` left, in the order of the text. */
export function foundRows(
  cards: readonly CommentCard[],
  run: Pick<SecondReadingRun, 'reader'>,
  blockIds: readonly string[],
  readings: readonly Pick<ReviewReading, 'id' | 'label'>[],
  chip: (card: CommentCard) => string,
): FoundRow[] {
  const mine = cards.filter(({ comment }) => comment.status === 'open' && comment.secondReading && (comment.model ?? 'claude') === run.reader);
  const at = (card: CommentCard): number => {
    const block = card.ranges[0]?.blockId;
    const index = block === undefined ? -1 : blockIds.indexOf(block);
    return index < 0 ? Number.MAX_SAFE_INTEGER : index;
  };
  return [...mine]
    .sort((a, b) => at(a) - at(b))
    .map((card) => {
      const lens = chip(card) || (readings[0]?.label ?? '');
      const index = at(card);
      const where = index === Number.MAX_SAFE_INTEGER ? lens : fill(copy.paragraph, { lens, n: String(index + 1) });
      return { id: card.comment.id, where, text: card.comment.rationale };
    });
}

/** The open comments under the headings the desktop's panel gives them: what the second reading left first, by who read
 * («Segunda lectura · Codex · ahora»), and then the rest, which has no heading. */
export function underHeadings<Row extends { readonly id: string }>(rows: readonly Row[], cards: readonly CommentCard[], now: number): readonly { readonly heading: string | null; readonly rows: readonly Row[] }[] {
  const { groups } = bySecondReading(cards, now);
  const headed = groups.map((group) => {
    const ids = new Set(group.cards.map(({ comment }) => comment.id));
    return { heading: group.heading as string | null, rows: rows.filter((row) => ids.has(row.id)), ids };
  });
  const rest = rows.filter((row) => !headed.some((group) => group.ids.has(row.id)));
  return [...headed, { heading: null, rows: rest }].filter((group) => group.rows.length > 0);
}
