// What the app does as it leaves the screen, in the few seconds iOS gives it: what she has written goes to its files first, wherever she
// was writing it, then into one version, and then to the copy in the cloud.
import { useEffect, useRef } from 'react';
import { AppState } from 'react-native';

import { gaveUp } from '../platform/record';
import { useSpace } from './space-context';

type Save = () => unknown;

/** How long the version waits for a save that says nothing. */
export const LONGEST_MS = 2_000;

const saves = new Set<Save>();

/** What this place holds of hers is saved with the rest as the app leaves the screen. */
export function useSaveOnLeaving(save: Save): void {
  const latest = useRef(save);
  latest.current = save;
  useEffect(() => {
    const mine = () => latest.current();
    saves.add(mine);
    return () => void saves.delete(mine);
  }, []);
}

async function tried(save: Save): Promise<void> {
  try {
    await save();
  } catch {
    gaveUp('leaving-save');
  }
}

/** Everything is saved, or there is no more time for it. */
async function saved(): Promise<void> {
  let late: ReturnType<typeof setTimeout> | undefined;
  const time = new Promise<void>((resolve) => (late = setTimeout(resolve, LONGEST_MS)));
  await Promise.race([Promise.all([...saves].map(tried)), time]);
  clearTimeout(late);
}

/** One for the whole app. iOS says `inactive` and then `background` as it goes: that is once. */
export function LeavingKeeper() {
  const { space } = useSpace();
  useEffect(() => {
    let away = false;
    const subscription = AppState.addEventListener('change', (state) => {
      const goes = !away && state !== 'active';
      away = state !== 'active';
      if (!goes) return;
      void saved().then(() => {
        space?.recordVersion();
        space?.catchUpCloud();
      });
    });
    return () => subscription.remove();
  }, [space]);
  return null;
}
