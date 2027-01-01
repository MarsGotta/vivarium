// What the screens read of the sync: one context, kept apart from the provider so that a screen does not pull in the bridge.
import { createContext, useContext } from 'react';

import type { SyncLine, SyncProblem, Progress, SyncStateView, Why } from './sync';
import { NO_SYNC } from './sync';

export interface Sync {
  readonly state: SyncStateView;
  readonly running: boolean;
  readonly progress: Progress | null;
  readonly line: SyncLine;
  /** Why the last sync did not finish, until one does. */
  readonly problem?: SyncProblem | null;
  /** Whether the first copy of the Mac's space is what runs now. */
  readonly firstCopy: boolean;
  /** Runs a sync now, if the Mac is reachable and none runs. */
  readonly now: (why?: Why) => void;
  /** Settles the passages of a text both sides changed, or one of its notes when `note` names it, and syncs again. `stamp` is the one
   * of what she was shown. While a sync runs it waits for its end. False when nothing was settled because what she was shown is not what
   * there is now: `state` says what is. */
  readonly resolve: (path: string, choice: 'mine' | 'mac', stamp: string, note?: string | null) => Promise<boolean>;
  /** Whether a choice of hers waits for the sync that runs to end. */
  readonly choosing: boolean;
  readonly sheetOpen: boolean;
  readonly openSheet: () => void;
  readonly closeSheet: () => void;
}

export const Context = createContext<Sync>({
  state: NO_SYNC,
  running: false,
  progress: null,
  line: { kind: 'none', text: '' },
  firstCopy: false,
  now: () => undefined,
  resolve: () => Promise.resolve(false),
  choosing: false,
  sheetOpen: false,
  openSheet: () => undefined,
  closeSheet: () => undefined,
});

export const useSync = (): Sync => useContext(Context);

