// The requests Vivarium made to macOS (show in the Finder, open in the default program, open System Settings), which a
// debug build writes to a file instead of asking: one line each, the kind and the path or address, separated by a tab.
import { existsSync, readFileSync } from 'node:fs';
import path from 'node:path';

/** The environment that makes the app log its requests to the macOS opener under `dir`. */
export function openerEnv(dir) {
  return { VIVARIUM_DEBUG_OPENER_LOG: path.join(dir, 'opener.log') };
}

/** What the app asked of macOS, in order: [{ kind, target }]. */
export function openerRequests(env) {
  const file = env.VIVARIUM_DEBUG_OPENER_LOG;
  if (!existsSync(file)) return [];
  return readFileSync(file, 'utf8').split('\n').filter(Boolean).map((line) => {
    const [kind, target] = line.split('\t');
    return { kind, target };
  });
}
