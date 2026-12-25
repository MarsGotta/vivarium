// The phone's side of the notes store: the screens read it as they read any state, and it is written when the app leaves.
import { useEffect, useSyncExternalStore } from 'react';
import { AppState } from 'react-native';

import { useSpace } from '../lib/space-context';
import { noteStore, type NoteBridge } from '../lib/note-store';

export function useNotes(work: string | null) {
  const { space, arrivals } = useSpace();
  useSyncExternalStore(noteStore.subscribe, () => noteStore.version);
  useEffect(() => {
    if (space) noteStore.bind(space as unknown as NoteBridge);
  }, [space]);
  // What she wrote goes to its file, and into a version, as soon as the app leaves the screen.
  useEffect(() => {
    const subscription = AppState.addEventListener('change', (state) => {
      if (state === 'active') return;
      noteStore.flushAll();
      space?.recordVersion();
    });
    return () => subscription.remove();
  }, [space]);
  // What a sync brought is read again where she has nothing of her own waiting.
  useEffect(() => {
    if (space && work && arrivals) noteStore.follows(work);
  }, [space, work, arrivals]);
  return noteStore;
}

/** At launch: what was left unwritten when the app was closed is written, whether or not she opens Notas. */
export function HeldNotesWriter() {
  const { space } = useSpace();
  useEffect(() => {
    if (space) noteStore.bind(space as unknown as NoteBridge);
  }, [space]);
  return null;
}
