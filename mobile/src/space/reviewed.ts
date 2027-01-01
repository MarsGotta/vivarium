// What the bridge's calls that change a text answer (`Reviewed`), as the screens' own union: the payload parsed, or «the text moved on», or why it failed.
// The shape is structural, so the mapping is tested without the native module.

/** A `Reviewed` of the generated bindings: a tag and, for «done» and «failed», the fields. */
export interface ReviewedLike {
  readonly tag: string;
  readonly inner?: { readonly json?: string; readonly detail?: string };
}

export type Outcome<T> =
  | { readonly kind: 'done'; readonly value: T }
  /** The text changed since the screen read it: nothing was written, and the screen reads again. */
  | { readonly kind: 'stale' }
  | { readonly kind: 'failed'; readonly detail: string };

export function outcomeOf<T>(reviewed: ReviewedLike): Outcome<T> {
  switch (reviewed.tag) {
    case 'Done':
      try {
        return { kind: 'done', value: JSON.parse(reviewed.inner?.json ?? 'null') as T };
      } catch (error) {
        return { kind: 'failed', detail: String(error) };
      }
    case 'Stale':
      return { kind: 'stale' };
    default:
      return { kind: 'failed', detail: reviewed.inner?.detail ?? 'unknown' };
  }
}

/** Runs a call of the bridge: a call that throws is a failure, never a crash of the screen. */
export function outcomeOfCall<T>(call: () => ReviewedLike): Outcome<T> {
  try {
    return outcomeOf<T>(call());
  } catch (error) {
    return { kind: 'failed', detail: String(error) };
  }
}
