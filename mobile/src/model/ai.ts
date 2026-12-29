// What the phone shows of the AI that runs on the Mac: the conversation as the engine sent it (`Conversation`), the proposals with the
// exact text that would be written, the queue of what she asked while the Mac was away, and how the Mac stands. The channel, the
// runs and every decision belong to the Mac's engine; this file only turns what it answers into what the screens draw. Pure, so
// Jest runs it without the phone.
import { es, fill } from '@ui/copy/es';
import { citationsOf, firstWords } from '@ui/rules/chat-places';
import type { CanonDocumentView, ChangeCard, ChatProposal, ChatStage, ChatTurn, Conversation, CycleClose, DraftState, Effort, ReviewStage, SecondReadingRun, SecondReadingState, SpellingSettings, Task, TaskRoute, VoicePending } from '@engine/bindings';

import type { ReadingNews } from './check';
import { ai, sync } from './copy';
import type { LinkState, MacFacts } from './link';

/** What the Mac answers, as the engine's `AiReply` writes it. */
export type AiReply =
  | { readonly type: 'started'; readonly conversationId: string; readonly repeated: boolean }
  | { readonly type: 'progress'; readonly version: number; readonly conversation: Conversation; readonly done: boolean }
  | { readonly type: 'conversations'; readonly items: readonly Conversation[] }
  | { readonly type: 'conversation'; readonly conversation: Conversation }
  | { readonly type: 'stopped' }
  | ({ readonly type: 'reading' } & ReadingNews)
  | { readonly type: 'draft'; readonly state: DraftState }
  | { readonly type: 'polish'; readonly polish: boolean; readonly pending?: readonly VoicePending[] }
  | { readonly type: 'attribution'; readonly version: number; readonly running: boolean; readonly stage: ReviewStage | null; readonly view: CanonDocumentView }
  | { readonly type: 'secondReading'; readonly enabled: boolean; readonly offer: SecondReadingState | null; readonly run: SecondReadingRun | null }
  | { readonly type: 'models'; readonly routes: readonly TaskRoute[] }
  | { readonly type: 'spelling'; readonly settings: SpellingSettings }
  | { readonly type: 'close'; readonly running: boolean; readonly stage: ReviewStage | null; readonly close: CycleClose }
  | { readonly type: 'refused'; readonly reason: string; readonly detail: string };

export function parseReply(text: string): AiReply {
  return JSON.parse(text) as AiReply;
}

/** Something she asked that the Mac has not taken yet (`Queued`). */
export interface Queued {
  readonly id: string;
  readonly at: string;
  readonly workId: string;
  readonly branchId: string;
  readonly kind: 'chat' | 'draft' | 'tree' | 'polish' | 'canon' | 'models' | 'spelling';
  readonly text: string;
  readonly state: 'waiting' | 'refused';
  readonly reason: string | null;
  /** The request as the Mac will be sent it (`AiCall`): what an entry point that is not a chat asked. */
  readonly call?: {
    readonly type: string;
    readonly polish?: boolean | null;
    readonly workId?: string;
    readonly document?: string;
    readonly choice?: { readonly task: Task; readonly model: string | null; readonly effort: Effort | null } | null;
  };
}

export function parseQueue(text: string): Queued[] {
  const items = JSON.parse(text) as Queued[];
  return Array.isArray(items) ? items : [];
}

/** How the Mac stands for the AI. */
export type Standing = 'none' | 'away' | 'slow' | 'version' | 'otherSpace' | 'noAgent' | 'ready';

export function standingOf(link: LinkState, facts: MacFacts | null): Standing {
  if (link.kind === 'none' || link.kind === 'forgotten') return 'none';
  if (link.kind === 'slow' || link.kind === 'version' || link.kind === 'otherSpace') return link.kind;
  if (link.kind !== 'connected') return 'away';
  return facts?.claude === false && facts.codex === false ? 'noAgent' : 'ready';
}

/** Who answers what she asks: the one assistant the Mac has, or else the Mac, which chooses. */
export function whoAnswers(facts: MacFacts | null): string {
  if (facts?.claude && !facts.codex) return 'Claude';
  if (facts?.codex && !facts.claude) return 'Codex';
  return es.waits.mac;
}

/** The one line the chat says when it has no Mac to ask, or none when it has. */
export function standingLine(standing: Standing): string | null {
  switch (standing) {
    case 'none':
      return ai.noMac;
    case 'away':
      return ai.away;
    case 'slow':
      return ai.slow;
    case 'version':
      return ai.version;
    case 'otherSpace':
      return ai.otherSpace;
    case 'noAgent':
      return ai.noAgent;
    case 'ready':
      return null;
  }
}

/** The word for a sync the Mac did not take, which a request needs before it. */
function syncRefusal(reason: string): string | undefined {
  return (ai.refusals as Record<string, string>)[reason] ?? (sync.problems as Record<string, string>)[reason];
}

/** Why a request still waits: the Mac is in use, has another space open, or has not been met. */
export function waitingWord(item: Queued): string {
  if (item.reason?.startsWith('busy')) return ai.busy;
  return (item.reason && syncRefusal(item.reason)) || ai.waiting;
}

/** The state of a queued request, as it is shown beside what she wrote. */
export function queueState(item: Queued): string {
  if (item.state === 'waiting') return waitingWord(item);
  const why = item.reason ? (ai.refusals as Record<string, string>)[item.reason] : undefined;
  return why ?? ai.refused;
}

/** The word for a refusal of the Mac. */
export function refusalText(reason: string): string {
  return syncRefusal(reason) ?? ai.refusals.bad;
}

export type ProposalState = 'open' | 'accepted' | 'rejected';

export interface ProposalView {
  readonly id: string;
  /** «Propuesta · Parte (II), párrafo 1», or the plot decision's title. */
  readonly header: string;
  readonly icon: string;
  readonly quote: string;
  /** The exact bytes the Mac would write: what the screen shows and what the decision sends back. */
  readonly replacement: string;
  readonly rationale: string;
  readonly state: ProposalState;
  /** The line under the card once it was decided. */
  readonly outcome: string;
  readonly decision: boolean;
  readonly proposal: ChatProposal;
}

function outcomeOf(proposal: ChatProposal): string {
  if (proposal.status === 'open') return '';
  if (proposal.status === 'rejected') return es.chat.rejectedNothing;
  return proposal.kind === 'decision' ? es.chat.appliedDecision : es.chat.appliedHere;
}

export function proposalView(proposal: ChatProposal): ProposalView {
  const decision = proposal.kind === 'decision';
  return {
    id: proposal.id,
    header: decision ? fill(es.chat.plotDecision, { title: proposal.label }) : fill(es.chat.proposal, { target: proposal.label }),
    icon: decision ? 'book-marked' : 'network',
    quote: proposal.quote,
    replacement: proposal.replacement,
    rationale: proposal.rationale,
    state: proposal.status,
    outcome: outcomeOf(proposal),
    decision,
    proposal,
  };
}

export interface TurnView {
  readonly id: string;
  readonly question: string;
  readonly quote: string | null;
  /** «Leyendo: …» while it reads, «Leyó: …» after. */
  readonly reading: string | null;
  /** «Ha leído: …»: the same once it ended, as the chat at the whole screen says it (`iPadChatPantalla`). */
  readonly hasRead: string | null;
  readonly answer: string;
  readonly thinking: boolean;
  /** What a stage that did not end well says. */
  readonly note: string | null;
  readonly proposals: readonly ProposalView[];
  /** The cards of changes the app itself would make. */
  readonly cards: readonly ChangeCard[];
  /** Where each quote of an ended answer is. The phone names the place; it does not open it. */
  readonly places: readonly { readonly quote: string; readonly label: string }[];
  /** The words an ended answer quotes that Vivarium does not find in the work. */
  readonly missing: readonly string[];
}

export function stageNote(stage: ChatStage): string | null {
  switch (stage) {
    case 'thinking':
    case 'done':
      return null;
    case 'stopped':
      return es.chat.stopped;
    case 'usageLimit':
      return fill(es.chat.limit, { model: es.chat.model });
    case 'disconnected':
      return es.chat.disconnected;
    case 'integrityError':
      return es.chat.integrity;
    case 'launchRefused':
      return es.chat.refused;
    case 'error':
      return es.chat.failed;
  }
}

export function turnView(turn: ChatTurn): TurnView {
  const thinking = turn.stage === 'thinking';
  const context = turn.reading.join(', ');
  return {
    id: turn.id,
    question: turn.question,
    quote: turn.quote,
    reading: context ? fill(thinking ? es.chat.reading : es.chat.read, { context }) : null,
    hasRead: context && !thinking ? fill(es.chat.whole.read, { context }) : null,
    answer: turn.answer,
    thinking,
    note: stageNote(turn.stage),
    proposals: turn.proposals.map(proposalView),
    cards: turn.changes ?? [],
    ...quotedPlaces(thinking ? [] : turn.citations ?? []),
  };
}

function quotedPlaces(citations: NonNullable<ChatTurn['citations']>): Pick<TurnView, 'places' | 'missing'> {
  const { found, missing } = citationsOf(citations);
  return {
    places: found.map(({ quote, place }) => ({ quote: firstWords(quote), label: place.label })),
    missing: missing.map((quote) => firstWords(quote)),
  };
}

/** Whether a conversation's last turn is still being written on the Mac. */
export function isRunning(conversation: Conversation | null): boolean {
  const last = conversation?.turns[conversation.turns.length - 1];
  return last?.stage === 'thinking';
}

/** The rows of the list of conversations: newest first, by the moment and not by its text, which may be in UTC or in her own time. */
export function conversationRows(items: readonly Conversation[]): readonly Conversation[] {
  const moment = (item: Conversation): number => Date.parse(item.updatedAt) || 0;
  return [...items].sort((a, b) => moment(b) - moment(a));
}

/** What a draft shows: the version in front and whether the Mac is still writing. */
export interface DraftView {
  readonly writing: boolean;
  readonly failed: boolean;
  readonly id: string | null;
  readonly note: { readonly label: string; readonly text: string }[];
  /** The paragraphs as the Mac would write them, plain text. */
  readonly paragraphs: readonly string[];
}

export function draftView(state: DraftState | null): DraftView | null {
  if (!state) return null;
  const writing = state.stage === 'thinking';
  const failed = state.stage !== null && state.stage !== 'thinking' && state.stage !== 'done';
  const active = state.versions.find((version) => version.id === state.active && !version.discarded) ?? null;
  if (!writing && !failed && !active) return null;
  const note = active
    ? [
        { label: ai.draft.advances, text: active.note.advances },
        { label: ai.draft.invented, text: active.note.invented },
        { label: ai.draft.decided, text: active.note.decided },
      ].filter((line) => line.text.trim() !== '')
    : [];
  return {
    writing,
    failed,
    id: active?.id ?? null,
    note,
    paragraphs: active ? active.paragraphs.map((runs) => runs.map((run) => run.text).join('')) : [],
  };
}

/** The request that asks the Mac for a chat message: the context the desktop chat sends (the part, her selection, the panel). */
export function sendCall(input: {
  readonly workId: string;
  readonly branchId: string;
  readonly text: string;
  readonly conversationId: string | null;
  readonly selection: { readonly revision: string; readonly ranges: readonly unknown[] } | null;
  readonly panel?: string | null;
}): string {
  return JSON.stringify({
    type: 'send',
    id: '',
    workId: input.workId,
    request: {
      kind: 'send',
      conversationId: input.conversationId,
      branchId: input.branchId,
      text: input.text,
      selection: input.selection,
      model: null,
      panel: input.panel ?? null,
      prepare: null,
    },
  });
}

export function watchCall(workId: string, conversationId: string, seen: number): string {
  return JSON.stringify({ type: 'watch', workId, conversationId, seen });
}

export function decideCall(workId: string, conversationId: string, view: ProposalView, action: 'apply' | { readonly reject: string | null }): string {
  const body =
    action === 'apply'
      ? { kind: 'accept', shown: view.proposal, replacement: view.replacement }
      : { kind: 'reject', reason: action.reject && action.reject.trim() !== '' ? action.reject : null };
  return JSON.stringify({ type: 'decide', workId, conversationId, proposalId: view.id, action: body });
}

export function cardCall(workId: string, conversationId: string, card: ChangeCard, action: { readonly words: readonly (string | null)[] } | 'reject'): string {
  const body = action === 'reject' ? { kind: 'reject', reason: null } : { kind: 'apply', shown: card, words: action.words };
  return JSON.stringify({ type: 'decide', workId, conversationId, proposalId: card.id, action: body });
}

export function undoCall(workId: string, conversationId: string, card: ChangeCard): string {
  return JSON.stringify({ type: 'undo', workId, conversationId, proposalId: card.id });
}

export function draftCall(workId: string, branchId: string, action: unknown): string {
  return JSON.stringify({ type: 'draft', id: '', workId, branchId, action });
}

export const requestDraft = (direction: string, cursor: unknown = null) => ({ kind: 'request', cursor, direction, model: null });
