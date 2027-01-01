// Starts the debug build of Vivarium on an author space and drives it through the WebDriver server
// that tauri-plugin-wdio-webdriver embeds in debug builds (the only free WebDriver route on macOS).
//
// The entrance these checks rely on:
//   <app binary> <folder>
// The app opens <folder> as the author space. TAURI_WEBDRIVER_PORT names the port of the embedded
// WebDriver server. VIVARIUM_DEBUG_APPEARANCE=light|dark is the debug build's setting that opens its
// window in that appearance, whatever macOS uses (the person's decision for writing-19 and writing-20,
// 2026-12-08: "si, hazlo con el ajuste de depuración"). The installed app has no such setting, and
// nothing here touches the Mac's preferences.
//
// VIVARIUM_DEBUG_WINDOW=offscreen is the debug build's setting that keeps the checks off the author's
// screen (the person's decision for quiet-gate-windows, 2026-12-09: "si", to opening the debug app off
// screen without taking focus): the window lies outside every screen, the app has no Dock icon and is not
// in the app switcher, and nothing takes the keyboard focus. It is a variable of its own, beside
// VIVARIUM_DEBUG_APPEARANCE, and every launch through this file sets it, so every whole gate (start,
// journeys, design) opens the app off screen. Only a debug build reads it: the installed app opens on
// screen as always.
//
// Each launch gets its own port, its own HOME and a fresh WebKit data store. State survives
// from one launch to the next only in the author space.
import { execFileSync, spawn } from 'node:child_process';
import { once } from 'node:events';
import { mkdirSync, existsSync, mkdtempSync, realpathSync, rmSync, writeFileSync } from 'node:fs';
import { createServer } from 'node:net';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';
import { remote } from '../../../gdd/checks/lib/drivers.mjs';
import { ROOT } from './paths.mjs';
import { endsWithTheTest } from './running.mjs';

let resolvedBinary;

/** The debug binary of the Tauri app in src-tauri/, as Cargo names it, under the workspace's target folder. */
export function appBinary() {
  if (resolvedBinary) return resolvedBinary;
  let metadata;
  try {
    metadata = JSON.parse(
      execFileSync('cargo', ['metadata', '--no-deps', '--format-version', '1', '--offline'], {
        cwd: ROOT,
        encoding: 'utf8',
        stdio: ['ignore', 'pipe', 'pipe'],
      }),
    );
  } catch (error) {
    const reason = String(error.stderr || error.message).trim().split('\n')[0];
    throw new Error(`Vivarium's app does not exist in ${ROOT}: cargo metadata failed (${reason})`);
  }
  const manifest = path.join(realpathSync(ROOT), 'src-tauri', 'Cargo.toml');
  const app = metadata.packages.find((p) => realpathSync(p.manifest_path) === manifest);
  if (!app) throw new Error('Vivarium\'s app does not exist: no Cargo package at src-tauri/Cargo.toml');
  const bin = app.targets.find((t) => t.kind.includes('bin'));
  if (!bin) throw new Error(`the package ${app.name} has no binary target`);
  const file = path.join(metadata.target_directory, 'debug', bin.name);
  if (!existsSync(file)) {
    throw new Error(`the debug app is not built at ${file}: run sh gdd/checks/build-debug.sh gdd/checks/tauri.gate.json`);
  }
  resolvedBinary = file;
  return file;
}

function freePort() {
  return new Promise((resolve, reject) => {
    const server = createServer();
    server.unref();
    server.on('error', reject);
    server.listen(0, '127.0.0.1', () => {
      const { port } = server.address();
      server.close(() => resolve(port));
    });
  });
}

async function waitForServer(port, child, output) {
  const deadline = Date.now() + 60_000;
  while (Date.now() < deadline) {
    if (child.exitCode !== null || child.signalCode !== null) {
      throw new Error(`the app exited (${child.exitCode ?? child.signalCode}) before its WebDriver server answered:\n${output.join('').slice(-2000)}`);
    }
    try {
      const response = await fetch(`http://127.0.0.1:${port}/status`);
      if (response.ok) return;
    } catch {
      // not listening yet
    }
    await sleep(250);
  }
  throw new Error(`the app's embedded WebDriver server did not answer on port ${port} within 60 s; is tauri-plugin-wdio-webdriver registered in debug builds?`);
}

/**
 * Starts the app on `folder` and opens a WebDriver session to it. `env` adds variables to the app's own
 * (support/hold-rename.mjs uses it to load its interposer). `sandbox` is an optional macOS sandbox profile.
 * Returns `{ browser, pid, home, output, close, crash }`; `pid` is the app's process, `close()` ends the session
 * and the process, and `crash()` ends the process at once, as a crash would. The app opens off screen, with
 * VIVARIUM_DEBUG_WINDOW=offscreen, whatever the caller's own environment holds.
 */
export async function launchApp(folder, { appearance, env: extra = {}, sandbox } = {}) {
  const binary = appBinary();
  const port = await freePort();
  const home = realpathSync(mkdtempSync(path.join(tmpdir(), 'vivarium-home-')));
  // Test launches have no login-shell Claude unless the test installs its own fake.
  const shell = path.join(home, 'login-shell');
  writeFileSync(shell, '#!/bin/sh\nprintf "\\000%s\\000" "${0%/*}"\n', { mode: 0o700 });
  mkdirSync(path.join(home, 'trash'));
  const output = [];
  const env = {
    ...process.env,
    HOME: home,
    SHELL: shell,
    TAURI_WEBDRIVER_PORT: String(port),
    WDIO_EMBEDDED_SERVER: 'true',
    VIVARIUM_DEBUG_WINDOW: 'offscreen',
    // What a test eliminates goes to a folder of its own, never to the Trash of whoever runs it.
    VIVARIUM_DEBUG_TRASH: path.join(home, 'trash'),
    // And what goes wrong in a test is recorded in a folder of its own, never with the record of the installed app.
    VIVARIUM_DEBUG_LOG_DIR: path.join(home, 'logs'),
    // GitHub is asked for a code as soon as she brings a space: here it is one of this computer that never answers, unless the test has
    // its own (support/fake-github.mjs). No test reaches the network nor writes in the Keychain.
    VIVARIUM_DEBUG_GITHUB: 'http://127.0.0.1:9',
    VIVARIUM_DEBUG_GITHUB_REPOS: path.join(home, 'github'),
  };
  delete env.VIVARIUM_DEBUG_APPEARANCE;
  if (appearance) env.VIVARIUM_DEBUG_APPEARANCE = appearance;
  Object.assign(env, extra);
  // Pass the interposer setting after sandbox-exec, which cannot inherit DYLD settings.
  const command = sandbox ? '/usr/bin/sandbox-exec' : binary;
  const launchArgs = folder === undefined ? [] : [folder];
  const args = sandbox
    ? ['-p', sandbox, '/usr/bin/env', ...Object.entries(extra).map(([name, value]) => `${name}=${value}`), binary, ...launchArgs]
    : launchArgs;
  const child = endsWithTheTest(spawn(command, args, {
    env,
    stdio: ['ignore', 'pipe', 'pipe'],
  }));
  child.stdout.on('data', (chunk) => output.push(String(chunk)));
  child.stderr.on('data', (chunk) => output.push(String(chunk)));
  const stop = async () => {
    if (child.exitCode === null && child.signalCode === null) {
      child.kill('SIGTERM');
      const exited = new Promise((resolve) => child.once('exit', resolve));
      if ((await Promise.race([exited.then(() => true), sleep(5000).then(() => false)])) === false) {
        child.kill('SIGKILL');
        await exited;
      }
    }
    rmSync(home, { recursive: true, force: true });
  };
  const kill = async () => {
    if (child.exitCode === null && child.signalCode === null) {
      child.kill('SIGKILL');
      await new Promise((resolve) => child.once('exit', resolve));
    }
    rmSync(home, { recursive: true, force: true });
  };
  try {
    await waitForServer(port, child, output);
    const browser = await remote({
      hostname: '127.0.0.1',
      port,
      path: '/',
      capabilities: {},
      logLevel: 'error',
      connectionRetryCount: 1,
    });
    // A script that reaches the page while it is being replaced gets no answer: it is let go after a second and asked again, not
    // after the driver's own thirty.
    await browser.setTimeout({ script: 1_000 });
    await browser.waitUntil(async () => (await browser.execute('return document.readyState')) === 'complete', {
      timeout: 30_000,
      timeoutMsg: 'the app\'s page never finished loading',
    });
    await browser.setTimeout({ script: 30_000 });
    return {
      browser,
      pid: child.pid,
      home,
      output,
      async close() {
        await browser.deleteSession().catch(() => {});
        await stop();
      },
      /** Requests the normal window close and waits for the application's save and exit. */
      async quit() {
        const exited = once(child, 'exit', { signal: AbortSignal.timeout(15_000) });
        const closing = browser.closeWindow().catch(() => {});
        const [code, signal] = await exited;
        await closing;
        if (code !== 0 || signal !== null) throw new Error(`The app exited with ${code ?? signal}`);
        await stop();
      },
      /** Ends the process at once, as a crash would: nothing is closed and nothing is saved. */
      async crash() {
        await kill();
      },
    };
  } catch (error) {
    await stop();
    throw error;
  }
}
