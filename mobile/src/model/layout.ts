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

/** The narrowest detail that holds a page in two columns: the card at the left, what joins it at the right (iPadRaiz). */
export const COLUMNS_FROM = 720;

/** Whether the page of a root stands in two columns, with nothing open at its right. */
export function twoColumns(width: number, sidebar: boolean): boolean {
  return width - (sidebar ? SIDEBAR : 0) >= COLUMNS_FROM;
}

/**
 * The narrowest detail whose bar over a part names «Revisar» and «Borrador», and the one that also has room for «Marcar como
 * publicada» beside them. That bar keeps the magnifier, Mapa and Métricas as icons, so its words fit sooner than other bars'.
 */
export const PART_WORDS_FROM = 510;
export const PART_PUBLISH_FROM = 700;

export interface PartBar {
  /** Whether «Aprobar el …» keeps its words; otherwise it is its sign. Absent with no such button. */
  readonly approve?: boolean;
  /** Whether the actions of the part are said in words. */
  readonly words: boolean;
  /** Whether «Marcar como publicada» stands in the bar; otherwise it is in «⋯». */
  readonly publish: boolean;
  /** False when «Revisar» and «Borrador» are in «⋯»: a work that comes out together, with a column open. */
  readonly tools?: boolean;
}

/** The bar with its places and its actions as signs, and with «Revisar» and «Borrador» in words, without «Aprobar». */
const BAR_SIGNS = 425;
const BAR_WORDS = 500;

/** How much «Aprobar el …» takes: its words as wide as the bar's letters, or its sign. */
const approveRoom = (label: string): number => label.length * 9 + 40;

/** `column` is whether anything is open at the right: with it, «Marcar como publicada» goes into «⋯» (`MovilModelo`).
 * `approve` is what the button that approves says: it keeps its words before «Revisar» and «Borrador» keep theirs, and no
 * button is ever cut, however long the work's words are. */
export function partBar(width: number, sidebar: boolean, column: boolean, approve?: string): PartBar {
  const beside = column && panelPlacement(width, sidebar) === 'beside';
  const detail = width - (sidebar ? SIDEBAR : 0) - (beside ? PANEL : 0);
  const publish = !column && detail >= PART_PUBLISH_FROM;
  if (approve === undefined) return { words: detail >= PART_WORDS_FROM, publish };
  // With a column open, «Aprobar el …» keeps its words and stays in sight, and the other two go into «⋯» (`MovilLibre`).
  if (column) return { words: false, publish, approve: true, tools: false };
  const named = detail >= BAR_SIGNS + approveRoom(approve);
  return { words: detail >= BAR_WORDS + (named ? approveRoom(approve) : 44), publish, approve: named };
}

/** The narrowest window whose documents keep the landscape boards' rows (the Tono's layers beside its dials, four heads abreast). */
export const FULL_ROW_FROM = 1000;

/** Whether a document lays its boxes in the landscape board's rows; below it (an iPad held upright) they stack, two abreast at most. */
export function fullRow(width: number): boolean {
  return width >= FULL_ROW_FROM;
}
