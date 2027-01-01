// The screens stay mounted, and another part or another tree only changes what they are about. So an answer that comes late has to ask
// whether the screen is still about what it was asked for before it changes anything on it.
import { useCallback, useRef } from 'react';

/** Answers whether the screen is still at `here`, the place of the draw it was made in. */
export function useStill(here: string | null): () => boolean {
  const now = useRef(here);
  now.current = here;
  return useCallback(() => now.current === here, [here]);
}
