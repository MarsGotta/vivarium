// The accent key of a Spanish keyboard, pressed as macOS does (support/dead-keys.m says how and why).
//
//   const keys = deadKeys();
//   const app = await launchApp(space, { env: keys.env });
//   await keys.accent('´');
//   await keys.letter('o', 'ó');   // 'accented', or 'alone' when the page let go of the accent
//   keys.dispose();
import { execFileSync } from 'node:child_process';
import { existsSync, mkdirSync, mkdtempSync, readFileSync, renameSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { eventually } from './ui.mjs';

const SOURCE = fileURLToPath(new URL('./dead-keys.m', import.meta.url));

export function deadKeys() {
  const dir = mkdtempSync(path.join(tmpdir(), 'vivarium-keys-'));
  const library = path.join(dir, 'dead-keys.dylib');
  try {
    execFileSync('clang', ['-dynamiclib', '-fobjc-arc', '-O1', '-framework', 'AppKit', '-framework', 'WebKit', '-o', library, SOURCE], { stdio: ['ignore', 'pipe', 'pipe'], encoding: 'utf8' });
  } catch (error) {
    rmSync(dir, { recursive: true, force: true });
    throw new Error(`the check could not build the library that presses the accent key (clang): ${String(error.stderr || error.message).trim()}`);
  }
  const orders = path.join(dir, 'orders');
  mkdirSync(orders);
  let count = 0;
  const order = async (words) => {
    count += 1;
    const mine = count;
    writeFileSync(path.join(dir, 'order'), words);
    renameSync(path.join(dir, 'order'), path.join(orders, `go-${mine}`));
    const answer = path.join(orders, `done-${mine}`);
    await eventually(() => existsSync(answer), Boolean, { timeout: 8000, interval: 5, message: `the app follows «${words}»` });
    return readFileSync(answer, 'utf8');
  };
  return {
    env: { DYLD_INSERT_LIBRARIES: library, VIVARIUM_KEYS_DIR: orders },
    accent: (mark) => order(`accent ${mark}`),
    letter: (plain, accented) => order(`letter ${plain} ${accented}`),
    dispose: () => rmSync(dir, { recursive: true, force: true }),
  };
}
