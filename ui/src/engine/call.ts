// The only place that calls `invoke` or listens to an event: every request of the interface to the engine goes through here.
import { invoke } from '@tauri-apps/api/core';
import { emit as tauriEmit, listen as tauriListen, type EventCallback, type UnlistenFn } from '@tauri-apps/api/event';
import { toEngineError } from './error';
import { noticed } from './noticed';
import type { ScreenTrouble } from './bindings';

/** Hands a line to the record of errors. When even that fails there is nowhere left to say it. */
export function noteTrouble(trouble: ScreenTrouble): void {
  void invoke('note_trouble', { trouble })?.catch(() => undefined);
}

const noticing = { tell: noteTrouble, refusal: toEngineError };

export function call<T>(command: string, args?: Record<string, unknown>): Promise<T> {
  return noticed(command, args, () => invoke<T>(command, args), noticing);
}

/** As `listen` of Tauri: a screen that could not be subscribed would hear nothing, and the record says so. */
export function listen<T>(event: string, handler: EventCallback<T>): Promise<UnlistenFn> {
  return noticed(`listen:${event}`, undefined, () => tauriListen<T>(event, handler), noticing);
}

/** As `emit` of Tauri, noticed the same way: what one window says to another. */
export function emit(event: string, payload?: unknown): Promise<void> {
  return noticed(`emit:${event}`, undefined, () => tauriEmit(event, payload), noticing);
}

export function sendFile(command: string, file: { workId: string | null; owner: string; name: string }, bytes: Uint8Array): Promise<string> {
  const { workId, owner, name } = file;
  return noticed(command, { workId, owner }, () => invoke<string>(command, bytes, { headers: headersOf({ work: workId, owner, name }) }), noticing);
}

/** Hands the engine the files of one thing, each with its name: they are read now, and travel one after another in the raw body. */
export function sendFiles<T>(command: string, files: readonly (readonly [string, File])[], about: { readonly workId?: string; readonly title?: string } = {}): Promise<T> {
  const list = JSON.stringify(files.map(([name, file]) => [name, file.size]));
  const send = async (): Promise<T> => {
    const bytes = await new Blob(files.map(([, file]) => file)).arrayBuffer();
    return invoke<T>(command, bytes, { headers: headersOf({ work: about.workId, title: about.title, files: list }) });
  };
  return noticed(command, about, send, noticing);
}

/** What goes with the bytes of a file, each in a header of its own and encoded, because a name has accents. */
function headersOf(said: Readonly<Record<string, string | null | undefined>>): Record<string, string> {
  return Object.fromEntries(Object.entries(said).flatMap(([name, value]) => (value ? [[`x-vivarium-${name}`, encodeURIComponent(value)]] : [])));
}
