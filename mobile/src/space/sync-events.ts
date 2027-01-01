// A save tells the sync that something is worth passing: the writing screen calls `notifySaved` after a save the engine took, and the
// sync's provider listens. Nothing else knows about the other.
type Listener = (work?: string) => void;
const listeners = new Set<Listener>();

export function onSaved(listener: Listener): () => void {
  listeners.add(listener);
  return () => {
    listeners.delete(listener);
  };
}

/** The editor names its work: nobody reads the space again while she types, and the next change of screen reads that work. */
export function notifySaved(work?: string): void {
  for (const listener of [...listeners]) listener(work);
}
