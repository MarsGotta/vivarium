// Holds Vivarium's save of one file at the instant before it replaces it, so a test can play another
// program saving the same file there (support/hold-rename.c explains the interposer).
//
//   const hold = holdSaveOf('part-2.md');
//   const app = await launchApp(space, { env: hold.env });
//   ...type, then:
//   await hold.reached();          // Vivarium looked at the file for the last time and is about to replace it
//   <the other program writes>
//   hold.release();                // the replacement goes on
//   hold.dispose();
//
// A hold that is never reached makes `reached()` fail: a check that holds nothing has seen nothing.
import { execFileSync } from 'node:child_process';
import { existsSync, mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { eventually } from './ui.mjs';

const SOURCE = fileURLToPath(new URL('./hold-rename.c', import.meta.url));

export function holdSaveOf(name) {
  const dir = mkdtempSync(path.join(tmpdir(), 'vivarium-hold-'));
  const library = path.join(dir, 'hold-rename.dylib');
  try {
    execFileSync('clang', ['-dynamiclib', '-O1', '-o', library, SOURCE], { stdio: ['ignore', 'pipe', 'pipe'], encoding: 'utf8' });
  } catch (error) {
    rmSync(dir, { recursive: true, force: true });
    throw new Error(`the check could not build the library that holds a save in place (clang): ${String(error.stderr || error.message).trim()}`);
  }
  const marks = path.join(dir, 'marks');
  mkdirSync(marks);
  return {
    env: { DYLD_INSERT_LIBRARIES: library, VIVARIUM_HOLD_NAME: name, VIVARIUM_HOLD_DIR: marks },
    /** Resolves when the app has stopped in front of the call that replaces the file. */
    reached: ({ timeout = 12_000 } = {}) =>
      eventually(() => existsSync(path.join(marks, 'held')), Boolean, {
        timeout,
        interval: 2,
        message: `Vivarium reaching the call that puts "${name}" in place (it never replaced the file, or the check's library did not load into the app)`,
      }),
    release: () => writeFileSync(path.join(marks, 'go'), ''),
    dispose: () => rmSync(dir, { recursive: true, force: true }),
  };
}
