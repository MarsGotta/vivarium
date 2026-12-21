// The safe area the screens lay out in. The iPad's boards draw a 24 point status bar over every screen, in landscape too; iPadOS may
// report less at the top in landscape while it still draws the time and the battery there, so the top never goes under the bar.
import { useSafeAreaInsets, type EdgeInsets } from 'react-native-safe-area-context';

/** `.vt-status`: the height of the status bar the boards draw. */
export const STATUS_BAR = 24;

/** The system's safe area, with the top at least the status bar's height. */
export function boardInsets(insets: EdgeInsets): EdgeInsets {
  return { ...insets, top: Math.max(insets.top, STATUS_BAR) };
}

/** `useSafeAreaInsets`, as the screens use it. */
export function useInsets(): EdgeInsets {
  return boardInsets(useSafeAreaInsets());
}
