// Plain TypeScript, no framework: what both apps say of the readings asked of the AI in «Revisar» when they stop, and why.
import { es, fill } from '../../copy/es';
import type { Model, ReviewProgress, ReviewStage, SameModelReason } from '../../engine/bindings';
import { clockOf } from '../time';

/** The stages of a reading under way. */
export const READING_STAGES: ReadonlySet<string> = new Set<ReviewStage>(['readingBranch', 'readingContext', 'reviewing']);

/** How many comments a reading has left so far. */
export const commentsFound = (report: ReviewProgress | undefined): number => report?.commentsByLens.reduce((total, count) => total + count, 0) ?? 0;

/** «La lectura de Historia se ha parado», or that the reading has when the kit no longer offers it. */
export function stoppedTitle(reading: string | undefined): string {
  return reading ? fill(es.review.stoppedIn, { reading }) : es.review.stopped;
}

/** Why a reading stopped. `changed` is a passage that is no longer the one the author chose. */
export function stoppedWhy(stage: ReviewStage | 'starting' | 'changed', reader: Model): string {
  const words = { model: es.settings.modelNames[reader], agent: es.settings.agentNames[reader] };
  switch (stage) {
    case 'usageLimit':
    case 'missing':
    case 'outdated':
    case 'signedOut':
    case 'integrityError':
    case 'mcpUnavailable':
    case 'unreadable':
    case 'changed':
      return fill(es.review[stage], words);
    default:
      return es.review.failed;
  }
}

/** Whether what Claude's limit stopped can go on with Codex: Codex's own limit leaves no Codex to go on with. */
export function goesOnWithCodex(stage: string, reader: Model | null, connected: boolean): boolean {
  return stage === 'usageLimit' && reader !== 'codex' && connected;
}

/** What a reading that stopped had left, why it did, and when Claude is back while nobody else can read it. */
export function stoppedBody(why: string, { kept, resetAt, codex }: { readonly kept: number; readonly resetAt: number | null; readonly codex: boolean }): string {
  const comments = kept === 0 ? '' : kept === 1 ? es.review.keptOne : fill(es.review.keptMany, { count: String(kept) });
  const returns = codex || resetAt === null ? '' : fill(es.review.returns, { time: clockOf(resetAt).time });
  return [why, comments, returns].filter(Boolean).join(' ');
}

/**
 * Why the model that reads is the one that may also write, when it is worth saying. The engine says why a run fell back to
 * Claude; when Claude is simply what the author chose it matters only for the reading against the work's facts.
 */
export function sameModelReason(reader: Model | null, labels: readonly string[], said: SameModelReason | null): SameModelReason | null {
  return said ?? (reader === 'claude' && labels.includes('continuidad') ? 'chosen' : null);
}
