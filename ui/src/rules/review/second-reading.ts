// Plain TypeScript, no framework: what the card under a part's title says while another model reads the part before it is
// approved, and what can be done about it (P23). The phone can say the same.
import { agree, es, fill } from '../../copy/es';
import type { BranchView, Comment, CommentCard, Model, ReviewReading, SecondReadingRun, SecondReadingState, SecondReadingTrigger } from '../../engine/bindings';
import { capitalize, dateWords, lowerFirst } from '../phrases';
import { readWhen } from './review';
import { calendarOf, clockOf } from '../time';

const copy = es.secondReading;
const secondsOf = (iso: string): number => Date.parse(iso) / 1000;
const nameOf = (model: Model): string => es.settings.modelNames[model];

/** What the author can do from the card. `approve` never reads again: it approves the text as it is. */
export type CardAct = 'stop' | 'approve' | 'draft' | 'again' | 'other' | 'changes';

export interface CardAction {
  readonly act: CardAct;
  readonly label: string;
  /** The one the card proposes. */
  readonly main?: boolean;
}

/** One of the readings it is made of: «● Historia», «○ Escritura», «Corrección». */
export interface Phase {
  readonly label: string;
  readonly state: 'done' | 'now' | 'next';
}

export interface ReadingCard {
  readonly kind: 'reading' | 'read' | 'failed' | 'reopened';
  readonly title: string;
  readonly body: string;
  readonly phases: readonly Phase[];
  readonly actions: readonly CardAction[];
}

export type NamedPart = Pick<BranchView, 'label' | 'level'>;

/** A reading that could not even start: the model that was to read, and whether the AI was with something else. */
export interface Refused {
  readonly trigger: SecondReadingTrigger;
  readonly reader: Model;
  readonly busy: boolean;
}

/** What the card needs beside the reading itself. */
export interface CardContext {
  readonly part: NamedPart;
  readonly readings: readonly Pick<ReviewReading, 'id' | 'label'>[];
  readonly connected: readonly Model[];
  /** Now, in seconds. */
  readonly now: number;
}

/** «la parte (III)», or «la parte «La carta»» for one with a title of its own. */
export function partInSentence({ label, level }: NamedPart): string {
  const article = agree(copy.article, level.gender);
  const plain = label.toLocaleLowerCase('es').startsWith(level.noun.toLocaleLowerCase('es'));
  return plain ? `${article} ${lowerFirst(label)}` : fill(copy.titled, { article, noun: level.noun, label });
}

/** «La parte», «El capítulo»: the kind of thing it is, with no name. */
function kindInSentence({ level }: NamedPart): string {
  return `${agree(copy.article, level.gender)} ${level.noun}`;
}

const counted = (n: number, one: string, many: string): string => (n === 0 ? '' : fill(n === 1 ? one : many, { n: String(n) }));
const sentences = (...words: readonly string[]): string => words.filter(Boolean).join(' ');

/** Whether another model is to read the part before it is approved: that is on, a model is there and none has read this very text. */
export function wantsReading(offer: SecondReadingState | null): boolean {
  if (!offer?.enabled || !offer.reader) return false;
  const { record } = offer;
  return !(record?.outcome === 'ran' && record.trigger === 'approve');
}

/** The line of the reading under way: «Codex está leyendo la parte (III)». */
export function readingTitle({ reader, passage }: Pick<SecondReadingRun, 'reader' | 'passage'>, part: NamedPart): string {
  return fill(passage ? copy.readingPassage : copy.reading, { model: nameOf(reader), part: partInSentence(part) });
}

function readingBody(run: SecondReadingRun, part: NamedPart): string {
  if (run.changed > 0) {
    const { time, hour } = clockOf(secondsOf(run.at));
    return sentences(fill(hour === 1 ? copy.versionOne : copy.versionMany, { time }), counted(run.changed, copy.changedAfterOne, copy.changedAfterMany));
  }
  if (run.alone) return fill(run.passage ? copy.alone.masculine : agree(copy.alone, part.level.gender), { model: nameOf(run.reader) });
  return run.trigger === 'draftAccepted' && run.writer && run.writer !== run.reader ? fill(copy.writtenBy, { model: nameOf(run.writer) }) : copy.blind;
}

function phasesOf({ readings, done }: SecondReadingRun, offered: CardContext['readings']): Phase[] {
  return readings.map((id, index) => ({
    label: offered.find((reading) => reading.id === id)?.label ?? id,
    state: index < done ? 'done' : index === done ? 'now' : 'next',
  }));
}

function underWay(run: SecondReadingRun, { part, readings }: CardContext): ReadingCard {
  const actions: CardAction[] = [{ act: 'stop', label: copy.stop }];
  if (run.trigger === 'approve') actions.push({ act: 'approve', label: copy.approveWithout });
  return { kind: 'reading', title: readingTitle(run, part), body: readingBody(run, part), phases: phasesOf(run, readings), actions };
}

const DECIDE: readonly CardAction[] = [{ act: 'approve', label: copy.approve, main: true }, { act: 'draft', label: copy.draft }];

function whole({ reader, comments, changed }: SecondReadingRun, part: NamedPart): ReadingCard {
  const gender = part.level.gender;
  const title = agree(comments === 0 ? copy.foundNone : comments === 1 ? copy.foundOne : copy.foundMany, gender);
  return {
    kind: 'read',
    title: fill(title, { model: nameOf(reader), n: String(comments) }),
    body: sentences(
      comments === 0 ? '' : comments === 1 ? copy.inPanelOne : copy.inPanelMany,
      fill(copy.stays, { Part: capitalize(kindInSentence(part)) }),
      counted(changed, copy.changedSinceOne, copy.changedSinceMany),
    ),
    phases: [],
    actions: DECIDE,
  };
}

/** «hoy a las 18:00»; the day itself when it is another. */
function renewal(at: number, now: number): string {
  const { time, hour } = clockOf(at);
  const [then, today] = [calendarOf(at), calendarOf(now)];
  const day = then.day === today.day && then.month === today.month && then.year === today.year ? es.when.today : dateWords(at, now);
  return fill(hour === 1 ? es.when.atOne : es.when.atMany, { day, time });
}

/** Why it stopped, in the words the readings of «Revisar» use for the same. */
function why({ ended, reader, resetAt }: SecondReadingRun, now: number): string {
  const words = { model: nameOf(reader), agent: es.settings.agentNames[reader] };
  switch (ended) {
    case 'usageLimit': return resetAt === null ? '' : fill(copy.renews, { when: renewal(resetAt, now) });
    case 'missing': case 'outdated': case 'signedOut': case 'integrityError': case 'mcpUnavailable': case 'unreadable': return fill(es.review[ended], words);
    default: return copy.cut;
  }
}

/** What can be done about a reading that did not end: again, the other model, or on without it. */
function waysOn(reader: Model, limited: boolean, trigger: SecondReadingTrigger, { part, connected }: CardContext): CardAction[] {
  const other = connected.find((model) => model !== reader);
  const ways: CardAction[] = [];
  if (!limited || !other) ways.push({ act: 'again', label: copy.again });
  if (other) ways.push({ act: 'other', label: fill(agree(copy.other, part.level.gender), { model: nameOf(other) }) });
  ways.push(trigger === 'approve' ? { act: 'approve', label: copy.unread } : { act: 'draft', label: copy.draft });
  return ways.map((way, index) => ({ ...way, main: index === 0 }));
}

function halted(run: SecondReadingRun, context: CardContext): ReadingCard {
  const limited = run.ended === 'usageLimit';
  const model = nameOf(run.reader);
  const kept = run.comments > 0 ? copy.kept : limited && run.resetAt !== null ? '' : copy.nothingHalf;
  return {
    kind: 'failed',
    title: fill(limited ? copy.limit : agree(copy.failed, context.part.level.gender), { model }),
    body: sentences(why(run, context.now), fill(kept, { part: kindInSentence(context.part) })),
    phases: [],
    actions: waysOn(run.reader, limited, run.trigger, context),
  };
}

/** The card of a reading; none for one she stopped, and none for one of an accepted draft that ended: its comments are in the panel. */
export function readingCard(run: SecondReadingRun, context: CardContext): ReadingCard | null {
  if (run.ended === null) return underWay(run, context);
  if (run.ended === 'cancelled') return null;
  if (run.ended !== 'done') return halted(run, context);
  return run.trigger === 'approve' ? whole(run, context.part) : null;
}

/** The card of a reading that could not start. */
export function refusedCard({ reader, busy, trigger }: Refused, context: CardContext): ReadingCard {
  return {
    kind: 'failed',
    title: fill(agree(copy.failed, context.part.level.gender), { model: nameOf(reader) }),
    body: sentences(busy ? copy.busy : copy.cut, fill(copy.nothingHalf, { part: kindInSentence(context.part) })),
    phases: [],
    actions: waysOn(reader, false, trigger, context),
  };
}

/** The part changed after it was approved: it is a draft again until she says. */
export function reopenedCard(part: NamedPart, changesShown: boolean): ReadingCard {
  const gender = part.level.gender;
  return {
    kind: 'reopened',
    title: fill(agree(copy.reopened, gender), { part: kindInSentence(part) }),
    body: agree(copy.reopenedBody, gender),
    phases: [],
    actions: [
      { act: 'changes', label: changesShown ? copy.hideChanges : copy.seeChanges },
      { act: 'approve', label: agree(copy.keep, gender) },
      { act: 'draft', label: copy.draft },
    ],
  };
}

/** The comments of one model's second reading, under one heading. */
export interface ReadingGroup {
  readonly model: Model;
  readonly heading: string;
  readonly cards: readonly CommentCard[];
}

const JUST_NOW = 60;

function groupHeading(model: Model, cards: readonly CommentCard[], now: number): string {
  const newest = cards.map(({ comment }) => comment.createdAt).reduce((last, at) => (at > last ? at : last), '');
  const when = now - secondsOf(newest) < JUST_NOW ? copy.now : readWhen(newest, now);
  return fill(copy.group, { model: nameOf(model), when });
}

/** The list of comments as the panel shows it: what the second reading left first, by who read, and then the rest in their order. */
export function bySecondReading(cards: readonly CommentCard[], now: number): { groups: readonly ReadingGroup[]; rest: readonly CommentCard[] } {
  const mine = (card: CommentCard): Model | null => (card.comment.secondReading ? card.comment.model ?? 'claude' : null);
  const groups = (['claude', 'codex'] as const).flatMap((model) => {
    const left = cards.filter((card) => mine(card) === model);
    return left.length ? [{ model, heading: groupHeading(model, left, now), cards: left }] : [];
  });
  return { groups, rest: cards.filter((card) => mine(card) === null) };
}

/** A remark of the second reading that proposes no change and that nobody has answered: its boards draw it quiet, in ink, with three ways to answer it. */
export function quietRemark({ secondReading, proposal, thread }: Comment): boolean {
  return secondReading === true && proposal === null && thread.length === 0;
}
