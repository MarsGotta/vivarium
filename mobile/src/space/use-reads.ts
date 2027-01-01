// The open space as the screens of Raíces and of the views read it: the bridge's handle holds the methods the reads name.
import type { RootsReads } from './roots-reads';
import { useSpace } from './space-context';

export function useReads(): RootsReads | null {
  const { space } = useSpace();
  return space;
}
