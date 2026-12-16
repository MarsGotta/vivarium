// What the checks of marking a part as published share: the prepared space with part 2 as the brief
// describes it, the words the author presses, the debug-only settings that fix the date and hold the
// write, a watcher that reads the part's file while Vivarium writes it, and the Mac's clipboard.
//
// Where each thing is read: the check panel is the first <aside> on screen (ui.mjs's `sidePanel`),
// the publish dialog is the question laid over the others (`topDialog`), and the part's file is read
// from disk, never from the screen.
import { execFileSync } from 'node:child_process';
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';
import { FIXTURES, PART_2 } from './paths.mjs';
import { bytes, git, makeSpace, splitBranch } from './space.mjs';
import { eventually, expandAll, openBranch, openWork, page } from './ui.mjs';

/** The copy the briefs and the design canvas draw. */
export const COPY = {
  check: 'Comprobar',
  markInPanel: 'Marcar como publicada…',
  mark: 'Marcar como publicada',
  cancel: 'Cancelar',
  copy: 'Copiar el texto para publicar',
  copyShort: 'Copiar para publicar',
  title: '¿Marcar la parte (II) como publicada?',
  body: 'Vivarium no publica por ti. Hazlo en Wattpad y vuelve aquí para marcarla.',
  reading: 'Unos 2 minutos de lectura',
  comments: 'Quedan 2 comentarios abiertos. No bloquean nada.',
  marking: 'Al marcarla',
  nothingBlocks: 'Nada bloquea: publicas cuando quieras.',
  normThree: 'Norma: 2 guiones en vez de raya, 1 comillas rectas',
  normTwo: 'Norma: 2 guiones en vez de raya',
  failed: 'No se ha podido guardar la parte (II). No se ha marcado como publicada.',
  outside: 'La parte (II) ha cambiado fuera de Vivarium. No se ha marcado como publicada.',
  copied: 'Parte (II) copiada · unos 2 min de lectura',
};

/** The work's folder inside the space, and its decision log. */
export const WORK = 'tidewater';
export const DECISIONS = `${WORK}/.vivarium/decisions.jsonl`;
/** The comments of part 2, as the review keeps them: one file per branch under the work's `.vivarium/leaves/`. */
export const LEAVES = `${WORK}/.vivarium/leaves/${PART_2.slice(WORK.length + 1)}.json`;

/** The day the checks fix with the debug build's setting, and the one a later confirmation uses. */
export const TODAY = '2026-12-09';
export const LATER = '2026-12-12';
const NOW = (date) => `${date}T10:00:00Z`;

/** The last paragraph of part 2, and the word the author types at its end. */
export const LAST_PARAGRAPH = 'Nora tardó en contestar. Al fondo, el motor de una lancha arrancó y se apagó dos veces, y por fin un perro ladró desde algún patio. Después volvió el silencio, y en él cupo todo lo que ninguna de las dos se atrevía a decir.';
export const TYPED = ' Fin.';
/** The line another program adds at the end of part 2. */
export const OUTSIDE_LINE = 'La marea ya cubría el muelle.';
export const MARGIN_LINE = 'Nota al margen.';

/**
 * A prepared Tidewater space (a git repository with no uncommitted changes) whose part 2 is the
 * 410-word draft of the brief. `comments` writes the part's comments, `part2` replaces its file
 * with other bytes, and `env` adds the app's debug-only settings.
 */
export function makePublishSpace({ comments = null, part2 = null } = {}) {
  const dir = makeSpace({ additions: [['mark-published/part-2.md', PART_2]], gitRepo: false });
  if (part2) writeFileSync(path.join(dir, PART_2), part2);
  if (comments) {
    const file = path.join(dir, LEAVES);
    mkdirSync(path.dirname(file), { recursive: true });
    writeFileSync(file, `${JSON.stringify(comments, null, 2)}\n`);
  }
  git(dir, 'init', '-q', '-b', 'main');
  git(dir, 'add', '-A');
  git(dir, 'commit', '-q', '-m', 'Prepared space');
  const dirty = git(dir, 'status', '--porcelain', '--untracked-files=all', '--ignored');
  if (dirty !== '') throw new Error(`the prepared space is not clean:\n${dirty}`);
  return dir;
}

/** The comments of part 2: `open` of them open, the rest resolved. */
export function commentsOf(open) {
  const all = ['c1', 'c2'].map((id, at) => ({
    id,
    label: at === 0 ? 'norma' : 'continuidad',
    quote: 'el Faro',
    message: `Comentario ${at + 1}`,
    status: at < open ? 'open' : 'resolved',
  }));
  return { comments: all };
}

/** The environment of the app for a check: the date it is in, and the path that holds its write. */
export function publishEnv({ today = TODAY, hold = null } = {}) {
  const env = { VIVARIUM_DEBUG_NOW: NOW(today) };
  if (hold) env.VIVARIUM_DEBUG_PUBLISH_HOLD = hold.file;
  return env;
}

/**
 * The debug build's hold of the write that marks a part as published: the engine writes `file` once
 * it has read the part and waits until the check removes it, so the check can change the file or
 * its folder in between.
 */
export function holdPublish() {
  const dir = mkdtempSync(path.join(tmpdir(), 'vivarium-hold-'));
  const file = path.join(dir, 'held');
  return {
    file,
    async reached({ timeout = 15_000 } = {}) {
      await eventually(() => existsSync(file), Boolean, { timeout, interval: 20, message: 'Vivarium reading the part to mark it' });
    },
    release() {
      rmSync(file, { force: true });
    },
    dispose() {
      rmSync(dir, { recursive: true, force: true });
    },
  };
}

/** Opens the work and then part 2, as the author does. */
export async function openPart2(browser) {
  await openWork(browser);
  await expandAll(browser);
  return openBranch(browser, 'Parte (II)');
}

/** Presses the title bar's "Comprobar" and waits until the check panel says what it found. */
export async function pressComprobar(browser) {
  await page(browser, 'click', COPY.check, 'titleBar');
  return eventually(() => panelWords(browser), (words) => words.some((word) => /^Norma: |^Norma$/.test(word)), {
    timeout: 15_000,
    interval: 100,
    message: 'the check panel saying what the check found',
  });
}

/**
 * Runs «Comprobar antes de publicar» from the macOS menu, as the author does on a published part, whose bar has no «Comprobar»
 * since 13 December (PropBarra `publicada`), and waits for the check panel to say what it found.
 */
export async function checkFromMenu(browser) {
  await browser.executeAsync((done) => {
    window.__TAURI_INTERNALS__.invoke('plugin:event|emit', { event: 'app-menu', payload: 'check' }).then(() => done(true), (error) => done(String(error)));
  });
  return eventually(() => panelWords(browser), (words) => words.some((word) => /^Norma: |^Norma$/.test(word)), {
    timeout: 15_000,
    interval: 100,
    message: 'the check panel saying what the check found',
  });
}

/** What the title bar and its «⋯» menu offer for the open part: the bar's words and the menu items on offer. */
export async function barOffers(browser) {
  const bar = (await page(browser, 'shownWords', 'titleBar')) ?? [];
  const menu = await browser.execute(() => [...document.querySelectorAll('ki-menu[anchor="cycle-more"] ki-menu-item')]
    .filter((item) => !item.hidden).map((item) => item.textContent.trim()));
  return { bar, menu };
}

/** Every piece of text and label shown in the right-hand panel. */
export async function panelWords(browser) {
  return (await page(browser, 'shownWords', 'sidePanel')) ?? [];
}

/** Every piece of text and label shown in the publish dialog. */
export async function dialogWords(browser) {
  return (await page(browser, 'shownWords', 'topDialog')) ?? [];
}

/** Opens the publish dialog from the title bar and waits until it is on screen. */
export async function openDialogFromTitleBar(browser) {
  await page(browser, 'click', COPY.mark, 'titleBar');
  return waitForDialog(browser);
}

/** Opens the publish dialog from the end of the check panel and waits until it is on screen. */
export async function openDialogFromCheckPanel(browser) {
  await page(browser, 'click', COPY.markInPanel, 'sidePanel');
  return waitForDialog(browser);
}

/** Waits until the publish dialog is on screen, and returns its words. */
export function waitForDialog(browser) {
  return eventually(() => dialogWords(browser), (words) => words.includes(COPY.title), {
    timeout: 10_000,
    interval: 50,
    message: `the publish dialog saying "${COPY.title}"`,
  });
}

/**
 * Presses "Marcar como publicada" in the publish dialog. With a hold, the check waits until the
 * engine has read the part, runs `during` (the other program's write, or the folder turned
 * read-only) and then lets the write go on.
 */
export async function pressConfirm(browser, { hold = null, during = null } = {}) {
  await page(browser, 'click', COPY.mark, 'topDialog');
  if (!hold) return;
  await hold.reached();
  if (during) await during();
  hold.release();
}

/** Returns to the editor after the close-24 handoff. */
export async function dismissCycleClose(browser) {
  await eventually(() => page(browser, 'find', 'Ahora no'), (buttons) => buttons.length > 0, {
    message: 'the cycle close opening after publication',
  });
  await page(browser, 'click', 'Ahora no');
  await eventually(() => browser.execute(() => document.querySelector('vv-cycle-close') === null), Boolean, {
    message: 'the author returning to the editor',
  });
}

/** The navigator's row for part 2, or null when it is not on screen. */
export async function part2Row(browser) {
  const rows = await page(browser, 'rows');
  return rows.find((row) => row.label === 'Parte (II)') ?? null;
}

/** The fields of the front matter of part 2, as its file holds them. */
export function frontMatterOf(space) {
  const { frontMatter } = splitBranch(bytes(space, PART_2));
  const fields = {};
  for (const line of frontMatter.split('\n')) {
    const match = /^([A-Za-z0-9_-]+):\s*(.*?)\s*$/.exec(line);
    if (match) fields[match[1]] = match[2];
  }
  return fields;
}

/**
 * The bytes of `buffer` with its front matter saying it was published on `date`: the two lines of the mark and the number
 * the part had when it was published (its place among its siblings), which keeps its label from changing afterwards.
 */
export function markedBytes(buffer, date) {
  const { frontMatter, body } = splitBranch(buffer);
  const lines = frontMatter.split('\n').map((line) => (line.startsWith('status:') ? 'status: stable' : line));
  const closing = lines.lastIndexOf('---');
  const order = lines.find((line) => line.startsWith('x-vivarium-order:'))?.split(':')[1].trim();
  lines.splice(closing, 0, `x-vivarium-published: ${date}`, ...(order ? [`x-vivarium-number: "${order}"`] : []));
  return Buffer.from(lines.join('\n') + body, 'utf8');
}

/** The bytes of `buffer` with the line `line` added at its end, as another program would. */
export function withLineAtEnd(buffer, line) {
  return Buffer.concat([buffer, Buffer.from(`\n${line}\n`, 'utf8')]);
}

/** The prose of this unformatted fixture, with its original spacing and without the front matter (publish-6, copy-2). */
export function proseOf(buffer) {
  return splitBranch(buffer).body;
}

/**
 * Watches the part's file while Vivarium writes it and remembers whether it ever held one of
 * `wanted` without the other, so a check can say that the words and the mark went to disk together.
 */
export function watchFile(space, { first, second }) {
  let stopped = false;
  let broken = null;
  const file = path.join(space, PART_2);
  const loop = (async () => {
    while (!stopped) {
      try {
        const now = readFileSync(file, 'utf8');
        const hasFirst = now.includes(first);
        const hasSecond = now.includes(second);
        if (hasFirst !== hasSecond) broken = `the file held ${hasFirst ? `"${first}" without "${second}"` : `"${second}" without "${first}"`}`;
      } catch {
        // The file is not at its path for an instant: a crash there is another change's concern.
      }
      await sleep(5);
    }
  })();
  return {
    async stop() {
      stopped = true;
      await loop;
      return broken;
    },
  };
}

/** The two flavours the Mac's clipboard holds for the copied prose: HTML and plain text. */
export function clipboard() {
  const script = `
    ObjC.import('AppKit');
    const board = $.NSPasteboard.generalPasteboard;
    const read = (type) => {
      const value = board.stringForType(type);
      if (value === null || value === undefined) return null;
      const text = ObjC.unwrap(value);
      return typeof text === 'string' ? text : null;
    };
    JSON.stringify({ html: read('public.html'), text: read('public.utf8-plain-text') });
  `;
  return JSON.parse(execFileSync('osascript', ['-l', 'JavaScript', '-e', script], { encoding: 'utf8' }));
}

/** The lines of the work's decision log, one JSON object each. */
export function decisionLines(space) {
  const file = path.join(space, DECISIONS);
  if (!existsSync(file)) return [];
  return readFileSync(file, 'utf8').split('\n').filter(Boolean);
}

/** The fixture's part 2, as the prepared space holds it. */
export function fixturePart2() {
  return readFileSync(path.join(FIXTURES, 'mark-published', 'part-2.md'));
}
