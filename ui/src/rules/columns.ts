// Plain TypeScript, no framework: how wide the workspace's two side columns may be and how a key or a drag moves them.

export type Column = 'navigator' | 'panel';

/** What the engine keeps: the width in points of each side column. */
export interface Widths {
  readonly navigator: number;
  readonly panel: number;
}

/** The room the columns share: the width of their row, and which of them stand in it now. */
export interface Room {
  readonly row: number;
  readonly navigator: boolean;
  readonly panel: boolean;
}

/** The widths the design draws, which a double click on a handle brings back. */
export const DRAWN: Widths = { navigator: 248, panel: 340 };

/** The least each column may be dragged to, which is the engine's own. They have no greatest: the text sets it. */
export const LEAST: Widths = { navigator: 200, panel: 280 };

/** The editor keeps a text column that can still be read (380), its 32 points of air on each side and the lines the columns
 *  draw (owner decision 2026-12-24: the author may want the chat wider than the text). */
export const EDITOR_MINIMUM = 450;

/** The step of an arrow key, and of an arrow key with Shift. */
const STEP = 16;
const BIG_STEP = 64;

/** The widest `column` may be in `room`, beside the other one, so that the text can still be read. */
export function widest(column: Column, room: Room, widths: Widths): number {
  const other = column === 'navigator' ? 'panel' : 'navigator';
  return Math.max(LEAST[column], room.row - (room[other] ? widths[other] : 0) - EDITOR_MINIMUM);
}

/** `width` held inside what `column` may be in `room`. */
export function clamp(column: Column, width: number, room: Room, widths: Widths): number {
  return Math.round(Math.min(widest(column, room, widths), Math.max(LEAST[column], width)));
}

/** The widths as they fit in `room`: a window made narrower takes from the panel first, and then from the navigator. */
export function fitted(widths: Widths, room: Room): Widths {
  const panel = Math.min(widths.panel, widest('panel', room, widths));
  return { panel, navigator: Math.min(widths.navigator, widest('navigator', room, { ...widths, panel })) };
}

/** The width a drag brings `column` to when the pointer is at `pointer`, in points from the row's left edge. */
export function dragged(column: Column, pointer: number, room: Room, widths: Widths): number {
  return clamp(column, column === 'navigator' ? pointer : room.row - pointer, room, widths);
}

/** The width a key brings `column` to, or null when the key does nothing. The arrows move the line the handle stands
 *  on, so Right widens the navigator and narrows the panel. */
export function keyed(column: Column, key: string, shift: boolean, within: { readonly room: Room; readonly widths: Widths }): number | null {
  const { room, widths } = within;
  const now = widths[column];
  const step = shift ? BIG_STEP : STEP;
  const toward = column === 'navigator' ? 1 : -1;
  if (key === 'ArrowRight') return clamp(column, now + toward * step, room, widths);
  if (key === 'ArrowLeft') return clamp(column, now - toward * step, room, widths);
  if (key === 'Home') return LEAST[column];
  if (key === 'End') return widest(column, room, widths);
  return null;
}
