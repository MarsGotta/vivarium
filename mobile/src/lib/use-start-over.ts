// «Empezar con otro espacio»: what is on this device and not on the Mac, and taking the space off it. The engine deletes only what she
// was told (`Leaving.stamp`), in one step; the app then opens the empty space and every screen begins again on it.
import { useCallback, useEffect, useState } from 'react';

import { parseLeaving, type Leaving } from '../model/start-over';
import { useSpace } from './space-context';
import { useSync } from './use-sync';

export type Ended = 'done' | 'busy' | 'changed' | 'failed';

export interface StartOver {
  /** What would be lost now; nothing until it is read, or when it could not be (`unread`). */
  readonly leaving: Leaving | null;
  readonly unread: boolean;
  /** Takes off what she was shown and nothing else. When it says `done` the screens are already gone. */
  readonly start: () => Ended;
}

export function useStartOver(open: boolean): StartOver {
  const { space, renew } = useSpace();
  const { state, running } = useSync();
  const [leaving, setLeaving] = useState<Leaving | null>(null);

  const [unread, setUnread] = useState(false);

  const read = useCallback(() => {
    try {
      const found = space ? parseLeaving(space.leaving()) : null;
      setLeaving(found);
      setUnread(found === null);
    } catch {
      setLeaving(null);
      setUnread(true);
    }
  }, [space]);

  // Read when the sheet opens, and again after each sync while it is open: less waits then, or nothing.
  useEffect(() => {
    if (open && !running) read();
  }, [open, running, state, read]);

  const start = useCallback((): Ended => {
    if (!space || !leaving) return 'failed';
    try {
      const ended = renew(() => space.startOver(leaving.stamp) as Ended);
      if (ended !== 'done') read();
      return ended;
    } catch {
      read();
      return 'failed';
    }
  }, [space, leaving, renew, read]);

  return { leaving, unread, start };
}
