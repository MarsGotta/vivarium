// Which shell the window gets. The width of the window decides, never the device, so split view, Slide Over and
// rotation give the iPad's sidebar only while it has room for it.

/** The narrowest window that holds the sidebar (320) and a detail beside it. */
export const WIDE_FROM = 700;

export type Shell = 'tabs' | 'sidebar';

export function shellFor(width: number): Shell {
  return width >= WIDE_FROM ? 'sidebar' : 'tabs';
}
