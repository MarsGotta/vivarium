// Plain TypeScript, no framework: the two versions of a passage as the Mac, the iPhone and the iPad tell them (P25, E124): what
// differs between the two, what each box says and what is said once she has answered.
import { agree, es, fill } from '../../copy/es';
import type { Block, BranchNode, CloudAnswer, CloudQuestion } from '../../engine/bindings';
import { changeWhen, deviceIcon, kindName } from '../cloud/cloud';

/** A stretch of a text, in its own characters. */
export interface Span {
  readonly from: number;
  readonly to: number;
}

/** A word with the space before it, or one sign with its own: a mark never cuts a word or an accent. */
const TOKEN = /\s*(?:[\p{L}\p{M}\p{N}_]+(?:['’][\p{L}\p{M}\p{N}_]+)*|[^\s\p{L}\p{M}\p{N}_])/gu;
/** The most the two middles are compared word by word; past it, each is marked whole. */
const MOST_CELLS = 4_000_000;

interface Token {
  readonly from: number;
  readonly word: number;
  readonly to: number;
  readonly core: string;
}

/** A stretch of tokens of each side that the other does not say. */
interface Change {
  a: [number, number];
  b: [number, number];
}

const tokens = (text: string): Token[] => [...text.matchAll(TOKEN)].map((found) => {
  const core = found[0].trimStart();
  const to = found.index + found[0].length;
  return { from: found.index, word: to - core.length, to, core };
});

/** How long the run of the same words that starts at each pair of places can be, at most. */
function longest(a: readonly string[], b: readonly string[]): Int32Array {
  const width = b.length + 1;
  const table = new Int32Array((a.length + 1) * width);
  for (let i = a.length - 1; i >= 0; i -= 1) {
    for (let j = b.length - 1; j >= 0; j -= 1) {
      const at = i * width + j;
      table[at] = a[i] === b[j] ? table[at + width + 1]! + 1 : Math.max(table[at + width]!, table[at + 1]!);
    }
  }
  return table;
}

/** The pairs of places that hold the same words, in order. */
function same(a: readonly string[], b: readonly string[]): [number, number][] {
  if (a.length * b.length > MOST_CELLS) return [];
  const table = longest(a, b);
  const width = b.length + 1;
  const pairs: [number, number][] = [];
  for (let i = 0, j = 0; i < a.length && j < b.length;) {
    if (a[i] === b[j]) pairs.push([i++, j++]);
    else if (table[(i + 1) * width + j]! >= table[i * width + j + 1]!) i += 1;
    else j += 1;
  }
  return pairs;
}

/** The changes between two lists of words, leaving what both start and end with. */
function changes(a: readonly string[], b: readonly string[]): Change[] {
  let head = 0;
  while (head < a.length && head < b.length && a[head] === b[head]) head += 1;
  let tail = 0;
  while (tail < a.length - head && tail < b.length - head && a[a.length - 1 - tail] === b[b.length - 1 - tail]) tail += 1;
  const found: Change[] = [];
  let [i, j] = [head, head];
  const middle = same(a.slice(head, a.length - tail), b.slice(head, b.length - tail));
  for (const [x, y] of [...middle.map(([x, y]) => [x + head, y + head] as const), [a.length - tail, b.length - tail] as const]) {
    if (x > i || y > j) found.push({ a: [i, x], b: [j, y] });
    [i, j] = [x + 1, y + 1];
  }
  return found;
}

const long = (words: readonly string[], [from, to]: readonly [number, number]): number => words.slice(from, to).join(' ').length;

/** Whether what stays between two changes is too little to read as the same: shorter than what changed on each of its sides. */
function lost(words: readonly string[], before: Change, after: Change): boolean {
  const kept = long(words, [before.a[1], after.a[0]]);
  const most = (change: Change): number => Math.max(long(words, change.a), change.b[1] - change.b[0]);
  return kept <= most(before) && kept <= most(after);
}

const SIGNS = /^[^\p{L}\p{N}]+$/u;

/** One change for those with little between them, and with the signs that end a text rewritten up to its end. */
function joined(a: readonly string[], found: readonly Change[]): Change[] {
  const out: Change[] = [];
  for (const change of found) {
    const last = out.at(-1);
    if (last && lost(a, last, change)) {
      last.a[1] = change.a[1];
      last.b[1] = change.b[1];
    } else out.push({ a: [...change.a], b: [...change.b] });
  }
  const last = out.at(-1);
  const rewritten = last && last.a[1] > last.a[0] && last.b[1] > last.b[0];
  const rest = last ? a.slice(last.a[1]) : [];
  if (rewritten && rest.length > 0 && rest.every((word) => SIGNS.test(word))) {
    last.a[1] += rest.length;
    last.b[1] += rest.length;
  }
  return out;
}

const ENDS = /^[.!?…]+$/u;

/** The characters of a change on one side. What closes the sentence before it stays out; inside a sentence the space before the
 * first word is part of what differs. */
function span(side: readonly Token[], [from, to]: readonly [number, number]): Span | null {
  let first = from;
  while (first < to && ENDS.test(side[first]!.core)) first += 1;
  const start = side[first];
  if (first >= to || !start) return null;
  const opens = first > 0 && ENDS.test(side[first - 1]!.core);
  return { from: opens || first === 0 ? start.word : start.from, to: side[to - 1]!.to };
}

/** What each of two passages says that the other does not, word by word. */
export function differing(first: string, second: string): [Span[], Span[]] {
  const [a, b] = [tokens(first), tokens(second)];
  const words = a.map((token) => token.core);
  const found = joined(words, changes(words, b.map((token) => token.core)));
  const of = (side: readonly Token[], name: 'a' | 'b'): Span[] => found.flatMap((change) => span(side, change[name]) ?? []);
  return [of(a, 'a'), of(b, 'b')];
}

/** One of the two boxes: the device it names, when, and its text. */
export interface VersionBox {
  readonly name: string;
  readonly icon: string;
  readonly when: string;
  readonly blocks: readonly Block[];
  /** What the box says when its version does not have the passage. */
  readonly none: string;
}

/** One pair of boxes, where it stands: the blocks of the file from `from` to before `to`, which `held` shows. */
export interface VersionPlace {
  readonly from: number;
  readonly to: number;
  readonly boxes: readonly [VersionBox, VersionBox];
  readonly held: 0 | 1;
}

const copy = es.cloud.question;

/** The boxes of a question, one pair for each stretch of the text; `own` is what this device is, «Mac» or «iPhone». */
export function versionPlaces(question: CloudQuestion, own: string, now: number): VersionPlace[] {
  const first = question.mineDevice;
  const other = question.device ?? copy.otherDevice;
  const mine = { name: first ?? fill(copy.thisDevice, { device: own }), icon: deviceIcon(first ?? own, false), when: question.hereAt === null || first ? '' : changeWhen(question.hereAt, now) };
  const theirs = { name: other, icon: deviceIcon(other, false), when: changeWhen(question.at, now) };
  return question.places.map((place) => ({
    from: place.from,
    to: place.to,
    boxes: [{ ...mine, blocks: place.first, none: copy.passageGone }, { ...theirs, blocks: place.second, none: copy.passageGone }],
    held: question.fileHoldsSecond ? 1 : 0,
  }));
}

/** Whether «Dejar las dos» really keeps both. */
export const keepsBoth = (question: CloudQuestion): boolean => question.both;

/** Whether a question about the same file has come that was not waiting when she answered: her answer is not to be taken back. */
export const asksAgain = (answered: { readonly path: string; readonly known: readonly string[] }, waiting: readonly CloudQuestion[]): boolean =>
  waiting.some((question) => question.path === answered.path && !answered.known.includes(question.id));

/** What is kept of an answer for its notice. */
export const answeredOf = (question: CloudQuestion, waiting: readonly CloudQuestion[]) => ({
  id: question.id,
  path: question.path,
  known: waiting.filter((one) => one.path === question.path).map((one) => one.id),
});

/** The part a question is about, as the tree has it: none for what is no part. */
export type AskedPart = Pick<BranchNode, 'name' | 'label' | 'level'>;

/** The notice of something she eliminated, in the words of any deletion. */
function removedWords(question: CloudQuestion, part: AskedPart | undefined): string {
  const label = part ? part.name ?? part.label : question.title ?? kindName(question.path);
  return fill(es.branchDelete.toast, { Label: label, deleted: agree(es.branchDelete.deleted, part?.level.gender ?? 'masculine') });
}

/**
 * What is said once she has answered; nothing when she keeps what was changed. Where she had written in the passage, taking the
 * other version leaves both. «La otra está en Versiones» only where the two were drawn in a text, which is what Versiones can open.
 */
export function answeredWords(question: CloudQuestion, answer: CloudAnswer, part?: AskedPart): string | null {
  if (answer === 'keep') return null;
  if (answer === 'remove') return removedWords(question, part);
  const held: CloudAnswer = question.fileHoldsSecond ? 'theirs' : 'mine';
  if (answer === 'both' || (answer !== held && question.places.some((place) => place.written))) return copy.keptBoth;
  const said = stayed(question, answer);
  return question.places.length > 0 ? `${said}${copy.otherInVersions}` : said;
}

/** Whose she goes on with: the other device's, or the first one's, which is this device's unless it has another's name. */
function stayed(question: CloudQuestion, answer: CloudAnswer): string {
  const device = answer === 'theirs' ? question.device ?? copy.otherDevice : question.mineDevice;
  return device ? fill(copy.keptOf, { device }) : copy.keptThis;
}
