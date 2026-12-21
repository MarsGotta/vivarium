// The tree she is in and the bridge's handle on her space, for the screens that read one tree.
import { useSpace } from './space-context';

export function useWork() {
  const { space, reading, current } = useSpace();
  const view = current && reading ? (reading.views[current.id] ?? null) : null;
  return { space, work: current, view, author: reading?.author ?? '' };
}
