/** What a wait shows as it grows (EstadosCarga): nothing, the shape of what comes, how long it has been, and a way out. */
export type WaitStage = 'quiet' | 'shape' | 'long' | 'stuck';

/** The moments of a wait, in milliseconds. */
export const WAIT = {
  /** Below this nothing is shown: a blink bothers more than the wait. */
  quiet: 200,
  /** «Guardando…» is said only past this. */
  saving: 1_000,
  /** How long a button says that it has finished before it goes back to rest. */
  done: 2_000,
  /** Past this the wait says what it is doing and for how long. */
  long: 10_000,
  /** Past this, with no answer, it says so and offers to go on waiting or to stop. */
  stuck: 30_000,
} as const;

/** The stage of a wait that began `elapsed` milliseconds ago; `patience` is how much of it the author chose to go on waiting. */
export function waitStage(elapsed: number, patience = 0): WaitStage {
  if (elapsed < WAIT.quiet) return 'quiet';
  if (elapsed < WAIT.long) return 'shape';
  return elapsed - patience < WAIT.stuck ? 'long' : 'stuck';
}

/** When the next change of a wait comes, in milliseconds from now: its next stage, or the next second it counts. */
export function nextWaitTick(elapsed: number): number {
  if (elapsed < WAIT.quiet) return WAIT.quiet - elapsed;
  if (elapsed < WAIT.long) return WAIT.long - elapsed;
  return 1_000 - (elapsed % 1_000);
}

/** How long a wait has lasted, in the words given: whole seconds, then whole minutes. */
export function waitedFor(elapsed: number, words: { readonly seconds: string; readonly minute: string; readonly minutes: string }): string {
  const seconds = Math.floor(elapsed / 1_000);
  if (seconds < 60) return words.seconds.replace('{n}', String(seconds));
  const minutes = Math.floor(seconds / 60);
  return minutes === 1 ? words.minute : words.minutes.replace('{n}', String(minutes));
}
