// A small exFAT volume, mounted in a temporary folder: a file system that cannot exchange two files, so
// the one place a test can see what Vivarium does when a save cannot be made safely. macOS mounts a disk
// image for the person who owns it; nothing here needs more rights than that, and nothing outside the
// temporary folder is touched.
//
//   const volume = mountExfat();
//   const space = makeSpace({ root: volume.root });
//   ...
//   volume.unmount();
import { execFileSync } from 'node:child_process';
import { mkdirSync, mkdtempSync, realpathSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';

const run = (command, args) => execFileSync(command, args, { stdio: ['ignore', 'pipe', 'pipe'], encoding: 'utf8' });

export function mountExfat({ size = '24m' } = {}) {
  const dir = realpathSync(mkdtempSync(path.join(tmpdir(), 'vivarium-exfat-')));
  const image = path.join(dir, 'volume.dmg');
  const root = path.join(dir, 'volume');
  mkdirSync(root);
  const unmount = () => {
    try {
      run('hdiutil', ['detach', root, '-force']);
    } catch {
      // not mounted: nothing to detach
    }
    rmSync(dir, { recursive: true, force: true });
  };
  try {
    run('hdiutil', ['create', '-size', size, '-fs', 'ExFAT', '-volname', 'VIVARIUM', '-type', 'UDIF', image]);
    run('hdiutil', ['attach', image, '-nobrowse', '-mountpoint', root]);
    const mounted = run('mount', []).split('\n').find((line) => line.includes(` on ${root} (`));
    if (!mounted || !/\(exfat[,)]/.test(mounted)) throw new Error(`the volume at ${root} is not exFAT: ${mounted ?? 'it is not mounted'}`);
  } catch (error) {
    unmount();
    throw new Error(`the check could not make an exFAT volume to put the author space in: ${String(error.stderr || error.message).trim()}`);
  }
  return { root, unmount };
}
