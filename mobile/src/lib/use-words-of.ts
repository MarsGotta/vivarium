// A screen of one tree makes it the tree she is in, so that the copy says that tree's words.
import { useEffect } from 'react';

import { useSpace } from './space-context';

export function useWordsOf(work: string): void {
  const { current, choose } = useSpace();
  const other = work !== '' && current != null && current.id !== work;
  useEffect(() => {
    if (other) choose(work);
  }, [other, work, choose]);
}
