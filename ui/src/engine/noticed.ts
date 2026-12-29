// The one place where a command that fails or takes long is noticed, whatever asked for it.
import { SLOW_MS, idsOf } from '../rules/trouble';
import type { ScreenTrouble } from './bindings';

/** What a refusal carries, whatever its class. */
interface Refusal {
  readonly code: string;
  readonly detail: string | null;
}

/** How a command is run and what is told about it. */
export interface Noticing {
  readonly tell: (trouble: ScreenTrouble) => void;
  readonly refusal: (raw: unknown) => Error & Refusal;
}

/** What Tauri says by itself, before the engine is reached: a code from a closed list. */
function shellCode(raw: unknown): string | null {
  if (typeof raw !== 'string') return null;
  if (raw.startsWith('invalid args')) return 'invalid-args';
  return /^Command \S+ not found/.test(raw) ? 'unknown-command' : null;
}

export async function noticed<T>(command: string, args: object | undefined, run: () => Promise<T>, noticing: Noticing): Promise<T> {
  const began = performance.now();
  const took = (): number => Math.round(performance.now() - began);
  try {
    const answer = await run();
    const ms = took();
    if (ms > SLOW_MS) noticing.tell({ kind: 'slow', command, ids: idsOf(args), ms });
    return answer;
  } catch (raw) {
    const error = noticing.refusal(raw);
    const code = shellCode(raw) ?? error.code;
    noticing.tell({ kind: 'failed', command, code, detail: error.detail, ids: idsOf(args), ms: took() });
    throw error;
  }
}
