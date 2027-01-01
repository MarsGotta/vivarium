// What the author's screen shows of the app under test, read from outside the app (the Mac's window
// server, its list of running apps and its Dock), never through the app's own WebDriver page. The reading
// is done by support/screen-probe.m, which this file compiles with clang into a temporary folder.
//
//   const watch = await watchScreen(appBinary());   // before the app starts
//   const app = await launchApp(space);
//   ...
//   const seen = await watch.stop();                 // { start, focus: [...], exposed: [...], regular: [...] }
//   const now = inspectApp(app.pid);                 // the app at this moment
//
// A reading that cannot be made (no accessibility access to the Dock, no window of the app, no frontmost
// app at the start) throws: a check that sees nothing has seen nothing.
import { execFileSync, spawn } from 'node:child_process';
import { mkdtempSync, realpathSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';
import { fileURLToPath } from 'node:url';
import { endsWithTheTest } from './running.mjs';

const SOURCE = fileURLToPath(new URL('./screen-probe.m', import.meta.url));
let built;

/** Compiles the probe once per process; the folder goes away when the process ends. */
function probe() {
  if (built) return built.file;
  const dir = realpathSync(mkdtempSync(path.join(tmpdir(), 'vivarium-screen-')));
  const file = path.join(dir, 'screen-probe');
  try {
    execFileSync(
      'clang',
      ['-fobjc-arc', '-O1', '-framework', 'AppKit', '-framework', 'ApplicationServices', '-framework', 'CoreGraphics', '-o', file, SOURCE],
      { stdio: ['ignore', 'pipe', 'pipe'], encoding: 'utf8' },
    );
  } catch (error) {
    rmSync(dir, { recursive: true, force: true });
    throw new Error(`the check could not build the program that reads the screen (clang): ${String(error.stderr || error.message).trim()}`);
  }
  built = { dir, file };
  process.once('exit', () => rmSync(dir, { recursive: true, force: true }));
  return file;
}

/**
 * Starts watching, until `stop()`, what the author could notice of the app whose executable is `binary`
 * (it need not be running yet): which app holds the keyboard focus, every window of the app that is
 * ordered in on a display, and every moment the app is one macOS lists as regular (in the Dock and the
 * app switcher). `start` is the app that held the focus when the watch began.
 */
export async function watchScreen(binary) {
  const child = endsWithTheTest(spawn(probe(), ['watch', realpathSync(binary)], { stdio: ['ignore', 'pipe', 'pipe'] }));
  const lines = [];
  const errors = [];
  let pending = '';
  child.stdout.on('data', (chunk) => {
    pending += String(chunk);
    let at;
    while ((at = pending.indexOf('\n')) >= 0) {
      const line = pending.slice(0, at);
      pending = pending.slice(at + 1);
      if (line.trim()) lines.push(JSON.parse(line));
    }
  });
  child.stderr.on('data', (chunk) => errors.push(String(chunk)));
  const exited = new Promise((resolve) => child.once('exit', resolve));
  const deadline = Date.now() + 10_000;
  while (!lines.some((l) => l.kind === 'focus') && Date.now() < deadline) {
    if (child.exitCode !== null) throw new Error(`the program that watches the screen ended at once: ${errors.join('').trim()}`);
    await sleep(20);
  }
  const start = lines.find((l) => l.kind === 'focus');
  if (!start || !start.pid) {
    child.kill('SIGKILL');
    throw new Error('no app holds the keyboard focus before the checks start, so there is no focus to leave alone');
  }
  let stopped;
  return {
    start,
    /** Ends the watch and returns what it saw; asking again returns the same. */
    stop() {
      stopped ??= (async () => {
        await sleep(150); // what the Mac still has to announce
        child.kill('SIGTERM');
        await exited;
        return {
          start,
          focus: lines.filter((l) => l.kind === 'focus'),
          exposed: lines.filter((l) => l.kind === 'exposed'),
          regular: lines.filter((l) => l.kind === 'regular'),
        };
      })();
      return stopped;
    },
  };
}

/** The app and the screen at this moment: displays, the app's windows, its place in the Dock and the app switcher, the focus. */
export function inspectApp(pid) {
  const info = JSON.parse(execFileSync(probe(), ['inspect', String(pid)], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'pipe'] }));
  if (!info.axTrusted) throw new Error('the checks have no accessibility access, so the Dock cannot be read; allow the terminal that runs them in System Settings, Privacy & Security, Accessibility');
  if (!Array.isArray(info.dock) || info.dock.length === 0) throw new Error('the Dock could not be read through accessibility: no icons at all');
  if (info.displays.length === 0) throw new Error('the Mac reports no display');
  if (!info.app || info.app.pid !== pid) throw new Error(`no app is running with the process ${pid}`);
  return info;
}

const overlaps = (w, d) => w.x < d.x + d.width && w.x + w.width > d.x && w.y < d.y + d.height && w.y + w.height > d.y;
const isAppWindow = (w) => w.alpha > 0 && w.width >= 300 && w.height >= 200;

/** macOS can clear `onscreen` while WebKit draws in a window outside every display. */
export function appWindows(info) {
  return info.windows.filter(isAppWindow);
}

/** The app's windows and any other onscreen windows that overlap a display. */
export function windowsOnADisplay(info) {
  return info.windows.filter((w) => (isAppWindow(w) || (w.onscreen && w.alpha > 0)) && info.displays.some((d) => overlaps(w, d)));
}

/** The Dock's icons that belong to the app: by its name or by the program they were made for. */
export function dockIconsOf(info) {
  return info.dock.filter((icon) => icon.running && (icon.title === info.app.name || (icon.url && icon.url === info.app.executable)));
}

/** The apps the Dock and the app switcher list: the regular ones. */
export function switcherListsApp(info) {
  return info.regularApps.some((a) => a.pid === info.app.pid);
}

/** The environment the running process was started with, as `ps` shows it for a process of the same user. */
export function environmentOf(pid) {
  const shown = execFileSync('ps', ['eww', '-p', String(pid)], { encoding: 'utf8' });
  const env = {};
  for (const match of shown.matchAll(/(?:^|\s)([A-Z][A-Z0-9_]*)=(\S*)/g)) env[match[1]] = match[2];
  return env;
}
