// Plain TypeScript, no framework: how wide the workspace's two side columns may be and how a key or a drag moves them.

export type Column = 'navigator' | 'panel';

/** What the engine keeps: the width in points of each side column. */
export interface Widths {
  readonly navigator: number;
  readonly panel: number;
}

/** The widths the design draws, which a double click on a handle brings back. */
export const DRAWN: Widths = { navigator: 248, panel: 340 };

/** What each column may be dragged to. These are the engine's ranges. */
export const RANGE: Readonly<Record<Column, { readonly min: number; readonly max: number }>> = {
  navigator: { min: 200, max: 420 },
  panel: { min: 280, max: 520 },
};

/** The editor keeps the drawn text column (640) and its 32 points of air on each side, and the lines the columns draw. */
export const EDITOR_MINIMUM = 710;

/** The step of an arrow key, and of an arrow key with Shift. */
const STEP = 16;
const BIG_STEP = 64;

/** The widest `column` may be in a row `row` points wide, so that the editor keeps its text column. */
export function widest(column: Column, row: number, widths: Widths): number {
  const other = column === 'navigator' ? widths.panel : widths.navigator;
  return Math.max(RANGE[column].min, Math.min(RANGE[column].max, row - other - EDITOR_MINIMUM));
}

/** `width` held inside what `column` may be in a row `row` points wide. */
export function clamp(column: Column, width: number, row: number, widths: Widths): number {
  return Math.round(Math.min(widest(column, row, widths), Math.max(RANGE[column].min, width)));
}

/** The width a drag brings `column` to when the pointer is at `pointer`, in points from the row's left edge. */
export function dragged(column: Column, pointer: number, row: number, widths: Widths): number {
  return clamp(column, column === 'navigator' ? pointer : row - pointer, row, widths);
}

/** The width a key brings `column` to, or null when the key does nothing. The arrows move the line the handle stands
 *  on, so Right widens the navigator and narrows the panel. */
export function keyed(column: Column, key: string, shift: boolean, within: { readonly row: number; readonly widths: Widths }): number | null {
  const { row, widths } = within;
  const now = widths[column];
  const step = shift ? BIG_STEP : STEP;
  const toward = column === 'navigator' ? 1 : -1;
  if (key === 'ArrowRight') return clamp(column, now + toward * step, row, widths);
  if (key === 'ArrowLeft') return clamp(column, now - toward * step, row, widths);
  if (key === 'Home') return RANGE[column].min;
  if (key === 'End') return widest(column, row, widths);
  return null;
}
