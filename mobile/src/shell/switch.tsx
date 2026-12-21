import { type ReactNode } from 'react';
import { useWindowDimensions } from 'react-native';

import { shellFor } from '../model/layout';

/** Draws one of two things by the window's width: the tabs' side below the breakpoint, the sidebar's at or above it. */
export function WidthSwitch({ tabs, sidebar }: { tabs: ReactNode; sidebar: ReactNode }) {
  const { width } = useWindowDimensions();
  return shellFor(width) === 'sidebar' ? sidebar : tabs;
}
