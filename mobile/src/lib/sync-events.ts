// A save tells the sync that something is worth passing: the writing screen calls `notifySaved` after a save the engine took, and the
// sync's provider listens. Nothing else knows about the other.
type Listener = () => void;
const listeners = new Set<Listener>();

export function onSaved(listener: Listener): () => void {
  listeners.add(listener);
  return () => {
    listeners.delete(listener);
  };
}

export function notifySaved(): void {
  for (const listener of [...listeners]) listener();
}
