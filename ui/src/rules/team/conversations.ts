// Plain TypeScript, no framework: how the work's conversations are listed beside the chat in the whole window.
import { es } from '../../copy/es';
import type { BranchNode, Conversation } from '../../engine/bindings';
import { labelInSentence } from '../phrases';
import { daysBefore } from '../time';
import { versionDay } from '../writing/versions';

/** When a conversation was last used: the list keeps those of a day, of a week and the older ones apart. */
export type Age = 'today' | 'week' | 'before';

export interface ConversationGroup {
  /** The ones she keeps on top stand first, under no name. */
  readonly age: Age | null;
  readonly rows: readonly Conversation[];
}

const WEEK = 7;

function ageOf(row: Conversation, now: number): Age {
  const days = daysBefore(Date.parse(row.updatedAt) / 1000, now);
  if (days <= 0) return 'today';
  return days < WEEK ? 'week' : 'before';
}

/** The conversations as the list draws them: the kept ones, then by when they were last used. `rows` come newest first. */
export function groupedByAge(rows: readonly Conversation[], now: number): readonly ConversationGroup[] {
  const kept = rows.filter((row) => row.pinned === true);
  const rest = rows.filter((row) => row.pinned !== true);
  const groups: ConversationGroup[] = [{ age: null, rows: kept }];
  for (const age of ['today', 'week', 'before'] as const) groups.push({ age, rows: rest.filter((row) => ageOf(row, now) === age) });
  return groups.filter((group) => group.rows.length > 0);
}

/** When a conversation was last used, as the list beside the panel's chat says it under the name: «Ahora» today, then «Ayer» and «4 dic». */
export function lastUsed(row: Conversation, now: number): string {
  const at = Date.parse(row.updatedAt) / 1000;
  return daysBefore(at, now) === 0 ? es.versions.now : versionDay(at, now);
}

/** Whether there is something to keep as a note: a question nobody has answered yet is none. */
export function answered(row: Conversation): boolean {
  return row.turns.some((turn) => turn.answer.trim() !== '');
}

const plain = (text: string): string => text.normalize('NFD').replace(/\p{M}/gu, '').toLocaleLowerCase('es');

/** Everything a conversation says: its name, the questions with what they quote, and the answers. */
function said(row: Conversation): string {
  return plain([row.title, ...row.turns.flatMap((turn) => [turn.quote ?? '', turn.question, turn.answer])].join('\n'));
}

/** The conversations whose name or messages have every word of `query`, whatever its accents and capitals. */
export function speakingOf(rows: readonly Conversation[], query: string): readonly Conversation[] {
  const words = plain(query).split(/\s+/).filter(Boolean);
  if (words.length === 0) return rows;
  return rows.filter((row) => {
    const text = said(row);
    return words.every((word) => text.includes(word));
  });
}

/** The first line of an answer as it reads, without the marks of its Markdown. */
function firstLine(answer: string): string {
  const line = answer.split('\n').map((one) => one.replace(/^[\s#>*+-]+/, '').trim()).find((one) => one !== '') ?? '';
  return line.replace(/\[([^\]]*)\]\([^)]*\)/g, '$1').replace(/[*_`]+/g, '');
}

/** The words under a conversation's name: its last question, or how the answer starts when the name says that question already. */
export function lastWords(row: Conversation): string {
  const last = row.turns.at(-1);
  if (!last) return '';
  const question = last.question.replace(/\s+/g, ' ').trim();
  return question.startsWith(row.title) ? firstLine(last.answer) : question;
}

/** The outermost branch with a plan of its own that comes after the one the open part is in; at the end of the work, that one. */
export function nextToPlan(nodes: readonly BranchNode[], open: string | null): BranchNode | null {
  const planned = nodes.filter((node) => node.level.holdsPlan);
  const outer = Math.min(...planned.map((node) => node.depth));
  const at = nodes.findIndex((node) => node.id === open);
  if (at < 0) return null;
  const top = planned.filter((node) => node.depth === outer);
  const here = nodes.slice(0, at + 1).findLast((node) => top.includes(node));
  return here ? top[top.indexOf(here) + 1] ?? here : null;
}

/** A branch inside a question, with its kit's noun: «episodio 5», or «episodio «La lonja»» when it has no number. */
export function namedInQuestion({ label, level }: Pick<BranchNode, 'label' | 'level'>): string {
  const inside = labelInSentence(label, level.noun);
  if (inside !== label) return inside;
  const number = /^\d+(?= · |$)/.exec(label)?.[0];
  return number ? `${level.noun} ${number}` : `${level.noun} «${label}»`;
}
