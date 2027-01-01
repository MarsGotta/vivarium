// The iPad's sidebar stands beside what she is reading, so it shows the tree of it: a route that opens something of another tree
// opens that tree.
import { useGlobalSearchParams } from 'expo-router';
import { useEffect, useEffectEvent } from 'react';

import { useSpace } from './space-context';

/** `here` is the route open; `beside` is whether the sidebar is in sight of it at all. */
export function useFollowWork(here: string, beside: boolean): void {
  const { work } = useGlobalSearchParams<{ work?: string }>();
  const { reading, current, choose } = useSpace();
  // Only when the route changes: what she chooses afterwards in the Biblioteca holds.
  const follow = useEffectEvent(() => {
    if (!beside || !work || work === current?.id) return;
    if (reading?.works.some((one) => one.id === work && !one.archived)) choose(work);
  });
  useEffect(() => follow(), [here, work, beside]);
}
