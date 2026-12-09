// `pnpm test` for the UI: runs Angular's unit tests when the project has specs, and says so when it has none.
// The builder writes no spec files (the checks role does), so a fresh copy has nothing to run yet.
import { spawnSync } from 'node:child_process';
import { readdirSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = join(dirname(fileURLToPath(import.meta.url)), '..');

function specs(dir) {
  return readdirSync(dir, { withFileTypes: true }).flatMap((entry) => {
    const path = join(dir, entry.name);
    if (entry.isDirectory()) return specs(path);
    return entry.name.endsWith('.spec.ts') ? [path] : [];
  });
}

if (specs(join(root, 'src')).length === 0) {
  console.log('ui: no spec files yet, nothing to run');
  process.exit(0);
}
const run = spawnSync('./node_modules/.bin/ng', ['test', '--no-watch'], { cwd: root, stdio: 'inherit' });
process.exit(run.status ?? 1);
