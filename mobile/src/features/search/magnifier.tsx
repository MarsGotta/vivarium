// The magnifier of the boards: on the iPhone it opens the search's page, whose back button says where she came from.
import { router } from 'expo-router';

import { es } from '@ui/copy/es';
import { useSearchSession } from './search-context';
import { useWork } from '../../space/use-work';
import type { Origin } from './search-model';
import { IconButton } from '../../ui/kit';

/** Opens the page, remembering where to go back to. */
export function useOpenSearch(): (from: Origin) => void {
  const session = useSearchSession();
  return (from) => {
    session?.from(from);
    router.navigate('/buscar');
  };
}

export function Magnifier({ from }: { from: Origin }) {
  const open = useOpenSearch();
  const session = useSearchSession();
  const { work } = useWork();
  return session && work ? <IconButton name="search" label={es.search.heading} onPress={() => open(from)} testID="open-search" /> : null;
}
