// What the checks of the publication state, the calendar and the outputs share: a prepared Tidewater space
// whose part 2 is given a state by writing its front matter (as another program would), the words the author
// presses, and readers for the part's file and the decision log. Nothing here edits a fixture in place.
import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { PART_2 } from './paths.mjs';
import { bytes, makeSpace } from './space.mjs';
import { eventually, page } from './ui.mjs';

export const WORK = 'tidewater';
export const PART_1 = `${WORK}/branches/ep3-harvest-festival/ch-05-iris/part-1.md`;
export const DECISIONS = `${WORK}/.vivarium/decisions.jsonl`;
/** The day the checks fix with the debug build's setting. */
export const TODAY = '2026-12-12';
export const NOW = `${TODAY}T10:00:00Z`;
export const DAY = '2026-12-19';

/** The part's file with its `status` line changed and, when given, a planned day or a published day added. */
export function withState(buffer, status, { planned = null, published = null } = {}) {
  let source = buffer.toString().replace(/^status: .*$/m, `status: ${status}`);
  const extra = [planned && `x-vivarium-planned: "${planned}"`, published && `x-vivarium-published: ${published}`].filter(Boolean);
  if (extra.length) source = source.replace(/\n---(?=\r?\n)/, `\n${extra.join('\n')}\n---`);
  return Buffer.from(source);
}

/** A prepared space with part 2 (and part 1, when asked) in the given state. */
export function makeStateSpace({ part2 = null, part1 = null } = {}) {
  const space = makeSpace({ gitRepo: false });
  if (part2) writeFileSync(path.join(space, PART_2), withState(bytes(space, PART_2), part2.status, part2));
  if (part1) writeFileSync(path.join(space, PART_1), withState(bytes(space, PART_1), part1.status ?? 'stable', part1));
  return space;
}

/** The fields of a part's front matter, as its file holds them. */
export function fieldsOf(space, file = PART_2) {
  const [, front = ''] = /^---\r?\n([\s\S]*?)\r?\n---/.exec(bytes(space, file).toString()) ?? [];
  const fields = {};
  for (const line of front.split(/\r?\n/)) {
    const match = /^([A-Za-z0-9_-]+):\s*(.*?)\s*$/.exec(line);
    if (match) fields[match[1]] = match[2].replace(/^"(.*)"$/, '$1');
  }
  return fields;
}

/** The lines of the work's decision log, as objects. */
export function decisions(space) {
  const file = path.join(space, DECISIONS);
  if (!existsSync(file)) return [];
  return readFileSync(file, 'utf8').split('\n').filter(Boolean).map((line) => JSON.parse(line));
}

/** Fills the date field of the popover that is open and waits until its first button can be pressed. */
export async function enterDay(browser, day) {
  await eventually(() => page(browser, 'find', 'Fecha', 'dialog'), (matches) => matches.length > 0, { message: 'the date field' });
  assert(await browser.execute((value) => {
    const field = document.querySelector('[role="dialog"] input[type="date"]');
    if (!field) return false;
    field.value = value;
    field.dispatchEvent(new Event('input', { bubbles: true, composed: true }));
    field.dispatchEvent(new Event('change', { bubbles: true }));
    return true;
  }, day), 'the popover has a date field');
  // The popover's first action saves the day; it is not ink since S33 of the second design review (one ink action per screen).
  await eventually(() => browser.execute(() => {
    const save = document.querySelector('[role="dialog"] .actions ki-button');
    return save?.shadowRoot?.querySelector('button')?.disabled === false;
  }), Boolean, { message: 'the day enables the button' });
}

function assert(ok, message) {
  if (!ok) throw new Error(message);
}

/** The words of the lock line under the title, or null when the text is not locked. */
export async function lockLine(browser) {
  const words = await page(browser, 'shownWords', 'editor');
  const line = words.find((word) => /^El texto \w+ está protegido\.$/.test(word));
  return line ?? null;
}

/** The author's prose blocks of the editor, with whether each can be typed into. */
export async function proseBlocks(browser) {
  return (await page(browser, 'editor')).blocks;
}

export function ensureFolder(folder) {
  mkdirSync(folder, { recursive: true });
  return folder;
}

/**
 * Opens the state's popover the way the author does since the design review (R51): the state is the badge of the part, and
 * what changes it («Aprobar…», «Programar…», «Cambiar la programación…») is an item of the cycle's «⋯» menu.
 */
export async function pressState(browser, label) {
  await page(browser, 'click', 'Más acciones del ciclo', 'titleBar');
  await eventually(() => page(browser, 'find', label, null), (found) => found.length > 0, { message: `the «⋯» menu offering «${label}»` });
  await page(browser, 'click', label, null);
}

/** Closes the state's popover with Escape, as the author does. */
export async function closeState(browser) {
  await browser.execute(() => document.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true })));
  await eventually(() => browser.execute(() => !document.querySelector('vv-publication-state [role="dialog"]')), Boolean, { message: 'the state popover closed' });
}
