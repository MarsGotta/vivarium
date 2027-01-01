// What the screens of the Mac and the phone tell the record of errors. Nothing is judged safe here: the
// engine cleans every value. This only picks what is worth sending.

/** A command that takes longer than this is noted even when it answers. */
export const SLOW_MS = 5000;

/** The arguments named like an id (`workId`, `id`, `owner`), at the top or one object down, as pairs. */
export function idsOf(args: object | undefined): [string, string][] {
  const found: [string, string][] = [];
  const look = (from: object, deeper: boolean): void => {
    for (const [name, value] of Object.entries(from)) {
      if (typeof value === 'string' && /(Id|^id|^owner)$/.test(name)) found.push([name, value]);
      else if (deeper && value !== null && typeof value === 'object' && !ArrayBuffer.isView(value) && !Array.isArray(value)) look(value, false);
    }
  };
  if (args) look(args, true);
  return found;
}

const messageOf = (error: Error | null, thrown: unknown): string => error?.message ?? (typeof thrown === 'string' ? thrown : '');

/** An error nothing was waiting for, as the record takes it: an engine's refusal is known by its code. */
export function unexpected(caught: 'error' | 'promise' | 'render', thrown: unknown) {
  const error = thrown instanceof Error ? thrown : null;
  const code = (thrown as { code?: unknown } | null)?.code;
  const name = error?.name ?? typeof thrown;
  return {
    kind: 'unexpected' as const,
    caught,
    name: typeof code === 'string' ? `${name}.${code}` : name,
    message: messageOf(error, thrown),
    stack: error?.stack ?? '',
  };
}
