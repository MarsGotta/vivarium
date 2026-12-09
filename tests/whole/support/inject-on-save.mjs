// A worker that plays "another program" at the worst moment: while Vivarium is in the middle of saving.
//
// A save that replaces a file atomically has to put its bytes somewhere beside the file first, so a new
// entry appears in the folder (or in a folder above it) a moment before the file itself is replaced.
// The worker watches those folders in a tight loop and, the instant something new shows up there after
// `notBefore`, renames the version prepared in `staged` over `target`: an editor saving the same file.
// It reports when it did so, and which entry gave the save away. Its loop is its own thread's, so the
// check can go on driving the app meanwhile.
import { readdirSync, renameSync } from 'node:fs';
import { parentPort, workerData } from 'node:worker_threads';

const { watch, staged, target, notBefore, giveUpAt } = workerData;

const listing = () => new Map(watch.map((dir) => [dir, new Set(readdirSync(dir))]));
let known = listing();

while (Date.now() < giveUpAt) {
  const now = listing();
  if (Date.now() < notBefore) {
    known = now;
    continue;
  }
  for (const [dir, names] of now) {
    for (const name of names) {
      if (known.get(dir).has(name)) continue;
      renameSync(staged, target);
      parentPort.postMessage({ injected: true, at: Date.now(), entry: `${dir}/${name}` });
      process.exit(0);
    }
  }
  known = now;
}
parentPort.postMessage({ injected: false, at: Date.now() });
