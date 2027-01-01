// What came of asking the bridge to change something, as the pages of Métricas, of the Cuaderno and of Entregas take it.
import type { CopyReceipt } from '@engine/bindings';

/** What a change came to, as the bridge says it (`Reviewed` of crates/mobile). */
export interface Answered {
  readonly tag: string;
  readonly inner?: unknown;
}

/** Done with its payload, refused because the file changed since it was read, or not taken. */
export type Outcome<T> = { readonly ok: true; readonly value: T } | { readonly ok: false; readonly stale: boolean };

/** Asks the bridge to change something. A call that throws counts as not taken: nothing was written. */
export function ask<T>(call: () => Answered): Outcome<T> {
  try {
    const answered = call();
    if (answered.tag !== 'Done') return { ok: false, stale: answered.tag === 'Stale' };
    return { ok: true, value: JSON.parse((answered.inner as { json: string }).json) as T };
  } catch {
    return { ok: false, stale: false };
  }
}

export type Done = Outcome<null>;
export interface Copied {
  readonly plain: string;
  readonly receipt: CopyReceipt;
}
