// The phone's side of the record of errors: every call to the bridge that fails or takes long, and every error no screen expected.
// The engine cleans what is sent and keeps the files in the app's own folder, never in her space.
import { AppState, Platform } from 'react-native';

import { SLOW_MS, unexpected } from '@ui/engine/trouble';

type Bridge = typeof import('vivarium-bridge');

/** Asked for when a line is written: a file that only keeps something on the device does not load the engine with it. */
const bridge = (): Bridge => require('vivarium-bridge') as Bridge;

/** Something she asked for was not done, where no screen says so. */
export function gaveUp(what: string): void {
  noteTrouble({ kind: 'failed', command: what, code: 'threw', detail: null, ids: [], ms: 0 });
}

/** Hands a line over. Without the bridge there is nowhere to say it, and nothing else should fail for that. */
export function noteTrouble(trouble: object): void {
  try {
    bridge().noteTrouble(JSON.stringify(trouble));
  } catch {
    // The record itself is what failed.
  }
}

const works = new Set<string>();

/** The trees of this space, so that the id of one is told apart from any other word a call was given. */
export function knowWorks(ids: readonly string[]): void {
  for (const id of ids) works.add(id);
}

/** Of what a call was given, only what is an id: a tree's, or the path of a document. */
function idsOf(args: readonly unknown[]): [string, string][] {
  const found: [string, string][] = [];
  for (const arg of args) {
    if (typeof arg !== 'string' || /\s/.test(arg)) continue;
    if (works.has(arg)) found.push(['workId', arg]);
    else if (arg.endsWith('.md')) found.push(['documentId', arg]);
  }
  return found;
}

/** A refusal of the bridge by its tag, and the Mac's word when it has one. */
function refusal(raw: unknown): { code: string; detail: string | null } {
  const { tag, inner } = (raw ?? {}) as { tag?: unknown; inner?: { reason?: unknown; detail?: unknown } };
  const reason = typeof inner?.reason === 'string' ? `.${inner.reason}` : '';
  const code = typeof tag === 'string' ? `${tag}${reason}` : 'threw';
  return { code, detail: typeof inner?.detail === 'string' ? inner.detail : null };
}

/** The outcomes that come back without throwing and still mean she did not get what she asked for. */
const REFUSED = ['Conflict', 'Locked', 'Failed', 'Busy', 'Refused'];

/** Runs one call, noting it when it fails, is refused or takes long. */
export function noticed<T>(command: string, args: readonly unknown[], run: () => T): T {
  const began = Date.now();
  const failed = (raw: unknown): never => {
    noteTrouble({ kind: 'failed', command, ...refusal(raw), ids: idsOf(args), ms: Date.now() - began });
    throw raw;
  };
  const answered = <A>(answer: A): A => {
    const tag = (answer as { tag?: unknown } | null | undefined)?.tag;
    const ms = Date.now() - began;
    if (typeof tag === 'string' && REFUSED.includes(tag)) noteTrouble({ kind: 'failed', command, ...refusal(answer), ids: idsOf(args), ms });
    else if (ms > SLOW_MS) noteTrouble({ kind: 'slow', command, ids: idsOf(args), ms });
    return answer;
  };
  try {
    const result = run();
    return result instanceof Promise ? (result.then(answered, failed) as T) : answered(result);
  } catch (raw) {
    return failed(raw);
  }
}

type Call = (...args: unknown[]) => unknown;

/** The bridge's handle on her space, with every call noticed. */
export function watchFailures<T extends object>(space: T): T {
  const calls = new Map<PropertyKey, Call>();
  return new Proxy(space, {
    get(target, name) {
      const value = Reflect.get(target, name) as unknown;
      if (typeof value !== 'function') return value;
      let call = calls.get(name);
      if (!call) {
        call = (...args: unknown[]) => noticed(String(name), args, () => (value as Call).apply(target, args));
        calls.set(name, call);
      }
      return call;
    },
  });
}

interface Handlers {
  ErrorUtils?: { getGlobalHandler: () => (error: unknown, fatal?: boolean) => void; setGlobalHandler: (handler: (error: unknown, fatal?: boolean) => void) => void };
  HermesInternal?: { enablePromiseRejectionTracker?: (options: { allRejections: boolean; onUnhandled: (id: number, error: unknown) => void }) => void };
}

function watchErrors(): void {
  const { ErrorUtils, HermesInternal } = globalThis as Handlers;
  const before = ErrorUtils?.getGlobalHandler();
  ErrorUtils?.setGlobalHandler((error, fatal) => {
    noteTrouble(unexpected('error', error));
    before?.(error, fatal);
  });
  // A development build has its own watch of promises, which this would take the place of.
  if (!__DEV__) HermesInternal?.enablePromiseRejectionTracker?.({ allRejections: true, onUnhandled: (_id, error) => noteTrouble(unexpected('promise', error)) });
}

function watchFront(): void {
  let away = false;
  AppState.addEventListener('change', (state) => {
    if (state !== 'background' && !(state === 'active' && away)) return;
    away = state === 'background';
    bridge().recordInFront(!away);
  });
}

/** Starts the record in `folder`, the app's own. Without it the app goes on as before. */
export function openRecord(folder: () => string): void {
  try {
    bridge().openRecord(`${folder()}/logs`, String(Platform.Version));
    watchErrors();
    watchFront();
  } catch {
    // No record on this run: nothing else depends on it.
  }
}
