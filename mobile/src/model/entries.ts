// The AI entry points of the phone that are not the part's chat, all run by the Mac: «Pulir mi voz» (Tu voz), «Atribuir con la IA»
// (Canon) and «Preguntar sobre esta raíz» (a root's page). This file builds what each asks the Mac and turns what the Mac answers, and
// what waits in the queue, into what the screens draw. Pure, so Jest runs it without the phone. Nothing here applies model text: the
// Mac's engine carries out each decision, and its result reaches the phone by a sync or, for what no sync carries, in the answer.
import type { CanonDocumentView, CanonLineView, Resume, ReviewStage } from '@engine/bindings';
import { whoOf } from '@ui/rules/canon';
import { es, fill } from '@ui/copy/es';

import { ai } from './copy';
import { voiceCopy } from './notebook-copy';
import type { AiReply, Queued, Standing } from './ai';

/** What a queued request the Mac took started, when it is no conversation of the chat. */
const NOT_CONVERSATIONS: readonly string[] = ['draft', 'polish', 'canon', 'models', 'spelling'];

/** Whether what the Mac took from the queue started a conversation the chat follows. */
export function isConversation(id: string): boolean {
  return !NOT_CONVERSATIONS.includes(id);
}

// ---------------------------------------------------------------------------------------------------------------------
// «Pulir mi voz»
// ---------------------------------------------------------------------------------------------------------------------

/** The request that turns «Pulir mi voz» on or off on the Mac, or only reads it (`null`). */
export function polishCall(polish: boolean | null): string {
  return JSON.stringify({ type: 'polish', id: '', polish });
}

export interface PolishRow {
  /** How the switch stands: as the Mac last said, never as she asked before the Mac did it. */
  readonly on: boolean;
  /** Whether pressing it asks something: there is a Mac to ask, now or when they meet. */
  readonly enabled: boolean;
  /** Her change that waits for the Mac, if one does. */
  readonly waiting: Queued | null;
  /** The line under the row: what waits, or that it needs the Mac. */
  readonly note: string | null;
}

export function polishRow(known: boolean, queue: readonly Queued[], standing: Standing): PolishRow {
  const waiting = queue.find((item) => item.kind === 'polish') ?? null;
  const note = waiting
    ? fill(waiting.call?.polish ? ai.entries.polishOn : ai.entries.polishOff, { state: queueStateWord(waiting) })
    : standing === 'none'
      ? voiceCopy.polishNeeds
      : null;
  return { on: known, enabled: standing !== 'none', waiting, note };
}

/** What pressing the switch does: takes back her change that waits, or asks for the other state. */
export function polishPress(row: PolishRow): { readonly kind: 'discard'; readonly id: string } | { readonly kind: 'ask'; readonly polish: boolean } {
  return row.waiting ? { kind: 'discard', id: row.waiting.id } : { kind: 'ask', polish: !row.on };
}

function queueStateWord(item: Queued): string {
  if (item.state === 'waiting') return item.reason?.startsWith('busy') ? ai.busy : ai.waiting;
  return ai.refused;
}

// ---------------------------------------------------------------------------------------------------------------------
// «Atribuir con la IA»
// ---------------------------------------------------------------------------------------------------------------------

export type Attribution = Extract<AiReply, { readonly type: 'attribution' }>;

export function attributeCall(workId: string, document: string): string {
  return JSON.stringify({ type: 'attribute', id: '', workId, document });
}

export function attributionCall(workId: string, document: string, seen: number): string {
  return JSON.stringify({ type: 'attribution', workId, document, seen });
}

export type LineDecision = { readonly kind: 'confirm'; readonly speaker: string | null; readonly addressee: string | null } | { readonly kind: 'dismiss' };

/** Her decision on one line, with the exact names the proposal showed her. */
export function decideLineCall(workId: string, document: string, line: string, action: LineDecision): string {
  return JSON.stringify({ type: 'decideLine', workId, document, line, action });
}

/** What the AI proposed of a line, as it is drawn beside it. */
export interface ProposalLine {
  /** «La IA propone: Narradora». */
  readonly who: string;
  /** «Motivo: …». */
  readonly reason: string;
  /** What «Confirmar» writes, exactly as shown. */
  readonly confirm: LineDecision;
}

export function proposalLine(line: CanonLineView): ProposalLine | null {
  const proposal = line.proposal;
  if (!proposal) return null;
  return {
    who: fill(es.canon.proposal, { who: whoOf(proposal.speaker, proposal.addressee) }),
    reason: fill(es.canon.proposalReason, { reason: proposal.reason }),
    confirm: { kind: 'confirm', speaker: proposal.speaker, addressee: proposal.addressee },
  };
}

/** What the AI proposed of each line of a document, by the line's anchor. */
export function proposalsOf(view: CanonDocumentView): ReadonlyMap<string, ProposalLine> {
  const found = new Map<string, ProposalLine>();
  for (const line of view.lines) {
    const proposal = proposalLine(line);
    if (proposal) found.set(line.id, proposal);
  }
  return found;
}

/** The attribution's line: running, how it ended, or what waits for the Mac. */
export function attributionNote(answer: Attribution | null, waiting: Queued | null): string | null {
  if (waiting) return waiting.state === 'refused' ? ai.refused : queueStateWord(waiting);
  if (!answer) return null;
  if (answer.running) return es.canon.attributing;
  return answer.stage === null ? null : stageWord(answer.stage);
}

function stageWord(stage: ReviewStage): string {
  return stage === 'done' ? es.canon.attributeDone : es.canon.attributeFailed;
}

export interface CanonEntry {
  /** The document to draw: the Mac's, with its proposals, once it answered for this one; else the phone's own. */
  readonly view: CanonDocumentView | null;
  readonly note: string | null;
  /** The request for this document that waits for the Mac. */
  readonly waiting: Queued | null;
  /** Whether «Atribuir» asks something now. */
  readonly canAttribute: boolean;
}

export function canonEntry(input: {
  readonly mine: CanonDocumentView | null;
  readonly answer: Attribution | null;
  readonly queue: readonly Queued[];
  readonly standing: Standing;
}): CanonEntry {
  const { mine, answer, queue, standing } = input;
  const id = mine?.document.id ?? null;
  const theirs = answer && answer.view.document.id === id ? answer : null;
  const waiting = queue.find((item) => item.kind === 'canon' && item.call?.document === id) ?? null;
  const view = theirs?.view ?? mine;
  const open = view ? view.lines.some((line) => line.speaker === null) : false;
  const ready = standing === 'ready' || standing === 'away';
  return { view, note: attributionNote(theirs, waiting), waiting, canAttribute: ready && open && waiting === null && !theirs?.running };
}

// ---------------------------------------------------------------------------------------------------------------------
// «Preguntar sobre esta raíz»
// ---------------------------------------------------------------------------------------------------------------------

/** The words the desktop's chat starts with when she asks about a root. */
export function rootQuestion(name: string): string {
  return fill(es.roots.aboutRoot, { name });
}

/** The part a root's question hangs on, as the desktop's chat needs one: the part she last wrote in that work, or none. */
export function rootChatPart(resume: Resume | null | undefined): string | null {
  return resume?.follow?.branchId ?? null;
}

/** The panel the desktop tells the team is open while she looks at a root. */
export const ROOT_PANEL = 'raiz';
