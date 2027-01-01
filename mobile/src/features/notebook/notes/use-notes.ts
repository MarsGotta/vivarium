// The phone's side of the notes store: the screens read it as they read any state, and it is written when the app leaves.
import { useEffect, useSyncExternalStore } from 'react';

import { useSaveOnLeaving } from '../../../space/leaving';
import { useSpace } from '../../../space/space-context';
import { noteStore } from '../note-store';

export function useNotes(work: string | null) {
  const { space, arrivals } = useSpace();
  useSyncExternalStore(noteStore.subscribe, () => noteStore.version);
  useEffect(() => {
    if (space) noteStore.bind(space);
  }, [space]);
  // What a sync brought is read again where she has nothing of her own waiting.
  useEffect(() => {
    if (space && work && arrivals) noteStore.follows(work);
  }, [space, work, arrivals]);
  return noteStore;
}

/** Whether or not she opens Notas: what was left unwritten when the app was closed is written at launch, and what is not yet, as it
 * leaves the screen. */
export function HeldNotesWriter() {
  const { space } = useSpace();
  useSaveOnLeaving(() => noteStore.flushAll());
  useEffect(() => {
    if (space) noteStore.bind(space);
  }, [space]);
  return null;
}
