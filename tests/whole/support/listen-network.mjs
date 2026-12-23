import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { lstatSync, mkdtempSync, readFileSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

// The sandbox applies from launch and is inherited by child processes. WebDriver accepts
// incoming connections. The interposer detects writes to connected sockets and starts of
// helpers, including helpers whose executables cannot load the probe. The WebView reports resource loads.
export function watchListenNetwork(t) {
  const temp = mkdtempSync(path.join(tmpdir(), 'vivarium-listen-network-'));
  t.after(() => rmSync(temp, { recursive: true, force: true }));
  const probe = path.join(temp, 'network.dylib');
  const log = path.join(temp, 'sockets');
  execFileSync('cc', ['-dynamiclib', '-o', probe, fileURLToPath(new URL('./listen-network.c', import.meta.url))]);
  let baseline;
  return {
    env: { DYLD_INSERT_LIBRARIES: probe, VIVARIUM_TEST_SOCKET_LOG: log },
    sandbox: '(version 1) (allow default) (deny network-outbound)',
    async start(browser) {
      baseline = readFileSync(log, 'utf8');
      assert.match(baseline, /IP socket/, 'the native socket probe observed the WebDriver listener');
      await browser.execute(() => {
        performance.clearResourceTimings();
        window.listenViolations = [];
        document.addEventListener('securitypolicyviolation', (event) => window.listenViolations.push(event.blockedURI));
      });
    },
    async assertQuiet(browser, { outboundOnly = false, startupShell } = {}) {
      const traffic = readFileSync(log, 'utf8').slice(baseline.length).split('\n').filter(Boolean);
      // Work startup may open local descriptors and run the harness's inert login shell.
      // Continue observing every IP connection, send, and other helper during the spelling check.
      const observedTraffic = outboundOnly
        ? traffic.filter((event) => /connect|send|helper/.test(event) && event !== `helper process: ${startupShell}`)
        : traffic;
      assert.deepEqual(observedTraffic, [], 'the native app made no network request and started no unexpected helper');
      const observed = await browser.execute(() => ({
        requests: performance.getEntriesByType('resource').map((entry) => entry.name).filter((name) =>
          /^https?:/.test(name) && new URL(name).hostname !== 'ipc.localhost'),
        violations: window.listenViolations,
      }));
      assert.deepEqual(observed, { requests: [], violations: [] });
    },
  };
}

/**
 * Says whether anything was written in the author folder from now on. The system moves on the change time of a file it writes in, and of
 * a folder where it makes, moves or takes out anything, so `paths` names every file and folder there. File events are of no use for
 * this: on a busy machine macOS tells late, and out of order, what happened before the watch began.
 */
export function watchListenWrites(space, paths) {
  const stamps = () => paths.map((name) => {
    const { ctimeNs, ino } = lstatSync(path.join(space, name), { bigint: true });
    return [name, ino, ctimeNs];
  });
  const before = stamps();
  return () => assert.deepEqual(stamps(), before, 'identities and change times of author files stayed the same');
}
