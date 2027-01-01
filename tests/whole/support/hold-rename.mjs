// Holds Vivarium's save of one file call by call, so a test can play another program saving the same
// file between two of them and read what the file holds in the middle of the save (the interposer is
// explained in support/hold-rename.c).
//
//   const hold = holdSaveOf('part-2.md');
//   const app = await launchApp(space, { env: hold.env });
//   ...type, then:
//   await hold.reached(1);            // the save stands in front of its first call that touches the file
//   <the other program writes>
//   hold.release(1);                  // the call goes on
//   if (await hold.reachedWithin(2, 2000)) { <read the folder: the save is half done> hold.release(2); }
//   hold.releaseAll();
//   hold.dispose();
//
// A hold that is never reached makes `reached()` fail: a check that holds nothing has seen nothing.
import { execFileSync } from 'node:child_process';
import { existsSync, mkdirSync, mkdtempSync, readFileSync, renameSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';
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
    /** Resolves when the save has stopped in front of its n-th call that touches the file. */
    reached: (n = 1, { timeout = 12_000 } = {}) =>
      eventually(() => existsSync(path.join(marks, `held-${n}`)), Boolean, {
        timeout,
        interval: 2,
        message: `Vivarium reaching its call number ${n} that touches "${name}" (it never made one, or the check's library did not load into the app)`,
      }),
    /** Whether the save stops in front of its n-th call within `ms`; false when the save ended before. */
    reachedWithin: async (n, ms) => {
      const deadline = Date.now() + ms;
      while (Date.now() < deadline) {
        if (existsSync(path.join(marks, `held-${n}`))) return true;
        await sleep(2);
      }
      return existsSync(path.join(marks, `held-${n}`));
    },
    /** What the n-th call held is: its two paths. */
    call: (n) => readFileSync(path.join(marks, `held-${n}`), 'utf8').trim(),
    release: (n) => writeFileSync(path.join(marks, `go-${n}`), ''),
    releaseAll: () => writeFileSync(path.join(marks, 'go-all'), ''),
    /** The app may still be running, and leave a mark in the folder while it is being emptied: it is tried again. */
    dispose: () => rmSync(dir, { recursive: true, force: true, maxRetries: 10, retryDelay: 50 }),
  };
}

/**
 * Another program saves `staged` over `target` while Vivarium is in the middle of its own save of it: the save stands in front of
 * its first call that touches the file, so the moment lasts as long as the other program needs. It then goes on to its end.
 */
export async function saveOverWhileHeld(hold, staged, target) {
  await hold.reached(1, { timeout: 30_000 });
  renameSync(staged, target);
  hold.releaseAll();
}
