// «Empezar con otro espacio»: what is on this device and not on the Mac, and taking the space off it. The engine deletes only what she
// was told (`Leaving.stamp`), in one step; the app then opens the empty space and every screen begins again on it.
import { useCallback, useEffect, useState } from 'react';

import { parseLeaving, stampWith, type Leaving, type Unwritten } from '../model/start-over';
import { noteStore } from './note-store';
import { useSpace } from './space-context';
import { useSync } from './use-sync';

export type Ended = 'done' | 'busy' | 'changed' | 'failed';

/** What the sheet shows: what the engine counts, and the notes that could not be written, with one stamp for both. */
export type Shown = Leaving & { readonly notes: readonly Unwritten[]; readonly engine: string };

export interface StartOver {
  /** What would be lost now; nothing until it is read, or when it could not be (`unread`). */
  readonly leaving: Shown | null;
  readonly unread: boolean;
  /** Takes off what she was shown and nothing else. When it says `done` the screens are already gone. */
  readonly start: () => Ended;
}

export function useStartOver(open: boolean): StartOver {
  const { space, renew } = useSpace();
  const { state, running } = useSync();
  const [leaving, setLeaving] = useState<Shown | null>(null);

  const [unread, setUnread] = useState(false);

  const read = useCallback(() => {
    try {
      // Written first: what can still be written is not lost, and the engine counts it as it stands in the file.
      const notes = noteStore.unwritten();
      const found = space ? parseLeaving(space.leaving()) : null;
      setLeaving(found && { ...found, notes, engine: found.stamp, stamp: stampWith(found.stamp, notes) });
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
      if (stampWith(leaving.engine, noteStore.unwritten()) !== leaving.stamp) {
        read();
        return 'changed';
      }
      const ended = renew(() => {
        const how = space.startOver(leaving.engine) as Ended;
        // Before any screen binds the new space: nothing held for this one is written there.
        if (how === 'done') noteStore.forget();
        return how;
      });
      if (ended !== 'done') read();
      return ended;
    } catch {
      read();
      return 'failed';
    }
  }, [space, leaving, renew, read]);

  return { leaving, unread, start };
}
