// The rules of what takes time, the same everywhere in the app: nothing before 200 milliseconds, then the shape of what comes, over ten
// seconds what it is doing and how to stop it, and after thirty without an answer the choice to go on or stop. Never a spin without end.

/** Before this nothing is drawn: a flicker bothers more than the wait. */
export const SHOW_AFTER = 200;
/** From here it says what it is doing and how to stop it. */
export const LONG_AFTER = 10_000;
/** Without a sign of life for this long, it says so. */
export const STUCK_AFTER = 30_000;
/** How long a button says it is done before it is itself again. */
export const DONE_FOR = 2_000;
/** Saving is said only when it takes longer than this. */
export const SAVING_AFTER = 1_000;
/** One breath of a gap. */
export const BREATH = 2_400;

export type WaitStage = 'quiet' | 'waiting' | 'long' | 'stuck';

/** Where a wait stands, by how long ago it started and how long ago it last heard from who it asked. */
export function stageOf(sinceStart: number, sinceHeard: number = sinceStart): WaitStage {
  if (sinceHeard >= STUCK_AFTER) return 'stuck';
  if (sinceStart >= LONG_AFTER) return 'long';
  return sinceStart >= SHOW_AFTER ? 'waiting' : 'quiet';
}

/** How long until the stage may change, or null when nothing else can happen but an answer. */
export function nextLook(sinceStart: number, sinceHeard: number = sinceStart): number | null {
  if (sinceHeard >= STUCK_AFTER) return null;
  const left = [SHOW_AFTER - sinceStart, LONG_AFTER - sinceStart, STUCK_AFTER - sinceHeard].filter((time) => time > 0);
  return Math.min(...left);
}

/** How much of the way to being drawn a gap has gone: nothing at all until its time has come, and then all of it. */
export const appearsAtEnd = (progress: number): number => (progress < 1 ? 0 : 1);

/** How a button's work ended: nothing to say, a word that stays two seconds, or the reason it could not be done. */
export type Outcome = void | { readonly done: string } | { readonly failed: string };

export type ButtonState =
  | { readonly kind: 'rest' }
  | { readonly kind: 'waiting' }
  | { readonly kind: 'done'; readonly word: string }
  | { readonly kind: 'failed'; readonly reason: string };

export const REST: ButtonState = { kind: 'rest' };

export function settled(outcome: Outcome): ButtonState {
  if (!outcome) return REST;
  return 'done' in outcome ? { kind: 'done', word: outcome.done } : { kind: 'failed', reason: outcome.failed };
}

/** What the button says: its own words, what it did for two seconds, or that it can be tried again. */
export function wordOf(state: ButtonState, label: string, retry: string): string {
  if (state.kind === 'done') return state.word;
  return state.kind === 'failed' ? retry : label;
}
