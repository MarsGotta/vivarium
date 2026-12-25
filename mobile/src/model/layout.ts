// Which shell the window gets. The width of the window decides, never the device, so split view, Slide Over and
// rotation give the iPad's sidebar only while it has room for it.

/** The narrowest window that holds the sidebar (320) and a detail beside it. */
export const WIDE_FROM = 700;

export type Shell = 'tabs' | 'sidebar';

export function shellFor(width: number): Shell {
  return width >= WIDE_FROM ? 'sidebar' : 'tabs';
}

/** `.vt-side` and `.vt-panel`: the sidebar and the column at the right, in points; `.vt-bar`: the bar over a detail. */
export const SIDEBAR = 320;
export const PANEL = 340;
export const BAR = 50;

/** The narrowest detail a column at the right may sit beside: the writing column of the landscape board, with room to spare. */
export const BESIDE_FROM = 400;

/**
 * Where the column at the right (the chat and comments, Comprobar, the map's detail) goes in a wide window: beside the detail while
 * the detail keeps room for its text, as the landscape boards draw it, and over the detail's right edge, under its bar, when it does
 * not (an iPad held upright, where beside it would leave the text 160 points): the bar's buttons, the one that closes the column
 * among them, stay in reach. Folding the sidebar gives its room to the detail. Either way nothing is unmounted when the window turns.
 */
export function panelPlacement(width: number, sidebar = true): 'beside' | 'over' {
  return width - (sidebar ? SIDEBAR : 0) - PANEL >= BESIDE_FROM ? 'beside' : 'over';
}

/** The narrowest detail whose bar says its actions in words: under it, as the boards draw them with the column open, only the icons. */
export const WORDS_FROM = 720;

/** Whether the bar over a detail has room for words, beside the sidebar and the column at the right that are in sight. */
export function barWords(width: number, sidebar: boolean, panel: boolean): boolean {
  const beside = panel && panelPlacement(width, sidebar) === 'beside';
  return width - (sidebar ? SIDEBAR : 0) - (beside ? PANEL : 0) >= WORDS_FROM;
}

/** The narrowest window whose documents keep the landscape boards' rows (the Tono's layers beside its dials, four heads abreast). */
export const FULL_ROW_FROM = 1000;

/** Whether a document lays its boxes in the landscape board's rows; below it (an iPad held upright) they stack, two abreast at most. */
export function fullRow(width: number): boolean {
  return width >= FULL_ROW_FROM;
}
