// The shell keeps one of each screen mounted, and opening another work only changes what it is about. What she had chosen, filtered or could
// take back in one work is nothing to the next, so there the screen begins again.
import { useLocalSearchParams } from 'expo-router';
import { Fragment, type ReactNode } from 'react';

import { useSpace } from './space-context';

export function EachWork({ children }: { children: ReactNode }) {
  const { work } = useLocalSearchParams<{ work?: string }>();
  const { current } = useSpace();
  return <Fragment key={work ?? current?.id}>{children}</Fragment>;
}
