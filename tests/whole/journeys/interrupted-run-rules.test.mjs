// A run of the tests that is interrupted, or that a gate stops for taking too long, leaves nothing of its own running.
import assert from 'node:assert/strict';
import { spawn } from 'node:child_process';
import { once } from 'node:events';
import { test } from 'node:test';
import { setTimeout as sleep } from 'node:timers/promises';

const support = new URL('../support/running.mjs', import.meta.url);
// The number goes as text: told to use colours, as in a terminal, `console.log` writes a number inside colour codes.
const file = `
import { spawn } from 'node:child_process';
const { endsWithTheTest } = await import(${JSON.stringify(support.href)});
console.log(String(endsWithTheTest(spawn('sleep', ['60'])).pid));
setInterval(() => {}, 1000);
`;

const runs = (pid) => {
  try {
    return process.kill(pid, 0);
  } catch {
    return false;
  }
};

for (const signal of ['SIGTERM', 'SIGINT']) {
  test(`interrupted-run · what a file of tests has started ends with it when it is stopped with ${signal}`, async () => {
    const child = spawn(process.execPath, ['--input-type=module', '-e', file], { stdio: ['ignore', 'pipe', 'inherit'] });
    const pid = Number((await once(child.stdout, 'data'))[0]);
    try {
      assert.ok(runs(pid));
      child.kill(signal);
      await once(child, 'exit');
      for (let turn = 0; turn < 50 && runs(pid); turn += 1) await sleep(20);
      assert.ok(!runs(pid), 'it is still running');
    } finally {
      if (runs(pid)) process.kill(pid, 'SIGKILL');
    }
  });
}
