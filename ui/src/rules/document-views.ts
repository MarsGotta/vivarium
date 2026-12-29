// Plain TypeScript, no framework: what a document's Vista says of what the engine read in the text (P19, DocSemilla).
import { es, fill } from '../copy/es';
import type { Block, Run, ViewDay, ZeedDecisionView, ZeedView } from '../engine/bindings';
import type { NewParagraph } from '../state/paragraph-host';
import { calendarOf } from './time';

/** «14 nov» for a day the text says, with its year («14 nov 2025») when it says one other than `year`. */
export function viewDay(day: ViewDay, year: number): string {
  const month = es.versions.shortMonths[day.month - 1] ?? '';
  const short = `${day.day} ${month}`;
  return day.year !== null && day.year !== year ? `${short} ${day.year}` : short;
}

/** «14 nov» for when a file was last saved, in seconds since 1970, with its year when it is not this year's. */
export function savedDay(seconds: number, now: number): string {
  const day = calendarOf(seconds);
  return viewDay({ day: day.day, month: day.month + 1, year: day.year }, calendarOf(now).year);
}

/** «5 decididas · 1 propuesta»: what the decisions of the Semilla are, as its heading says it. What is kept for the end is decided. */
export function decisionCount(decisions: readonly ZeedDecisionView[]): string {
  const copy = es.zeedView;
  const proposed = decisions.filter((decision) => decision.state.kind === 'proposed').length;
  const decided = decisions.length - proposed;
  const say = (n: number, forms: { one: string; many: string }): string => (n === 1 ? forms.one : fill(forms.many, { n: String(n) }));
  if (proposed === 0) return say(decided, copy.decidedCount);
  return fill(copy.count, { decided: say(decided, copy.decidedCount), proposed: say(proposed, copy.proposedCount) });
}

/** The words of a run of text, without its marks: what the question before discarding a paragraph shows. */
export function plainOf(runs: readonly Run[]): string {
  return runs.map((run) => run.text).join('');
}

/** What the Semilla's «Añadir» opens a new paragraph for. */
export type ZeedPart = 'premise' | 'question' | 'person' | 'decision';

function run(text: string, bold = false): Run {
  return { text, bold, italic: false, strike: false, code: false, link: null };
}

let fresh = 0;

/** A paragraph the editor does not hold yet, with an id no block has. */
function paragraph(runs: Run[]): Block {
  fresh += 1;
  return { kind: 'paragraph', id: `vista-${Date.now().toString(36)}-${fresh}`, runs };
}

/** The words in bold the premise and the question start with: a story's, or those of a tree of another species. */
function zeedLeads(title: string, narrative: boolean): { premise: string; question: string } {
  return narrative
    ? { premise: fill(es.zeedView.titleLead, { title }), question: es.zeedView.questionLead }
    : { premise: es.freeZeed.premiseLead, question: es.freeZeed.takeawayLead };
}

/** The block a new person goes after, when the text already has one or a question. */
function lastPerson(zeed: ZeedView): string | null | undefined {
  return zeed.people.at(-1)?.blockId ?? zeed.question?.blockId;
}

/**
 * The paragraph «Añadir» opens in the Semilla, where it goes and what it starts with: the title's lead for the premise, the
 * question's lead for the question, nothing for a person, and the marker of a decision made today for a decision, which the
 * author writes before. What starts it is the kit's own words; the text is the author's.
 */
export function zeedParagraph(part: ZeedPart, zeed: ZeedView, title: string, narrative = true): NewParagraph {
  const opening = zeed.premiseBlock ?? zeed.opening;
  const lead = (text: string) => paragraph([run(text, true), run(' ')]);
  const own = zeedLeads(title, narrative);
  switch (part) {
    case 'premise':
      return { after: zeed.opening, start: lead(own.premise) };
    case 'question':
      return { after: opening, start: lead(own.question) };
    case 'person':
      return { after: lastPerson(zeed) ?? opening, start: paragraph([]) };
    case 'decision':
      return { after: zeed.decisionsEnd, start: paragraph([run(` ${zeed.newDecision}`)]) };
  }
}
