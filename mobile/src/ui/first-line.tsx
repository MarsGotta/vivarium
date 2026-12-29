// At the largest text a row is many lines tall: its radio or its icon stands by the first of them, not at the middle of all.
import type { ReactNode } from 'react';
import { View, useWindowDimensions } from 'react-native';

/** Past this the lines of a row are many, and what stands before them goes to the top. */
const LARGE = 1.6;

/** `line` is the height of the first line at the usual size of text. At that size the row places what it holds as it did. */
export function ByFirstLine({ line, children }: { line: number; children: ReactNode }) {
  const { fontScale } = useWindowDimensions();
  if (!(fontScale > LARGE)) return children;
  return <View style={{ alignSelf: 'flex-start', height: line * fontScale, justifyContent: 'center' }}>{children}</View>;
}
