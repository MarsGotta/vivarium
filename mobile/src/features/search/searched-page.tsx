// A pushed page a result of the search can take her to: the strip then stands under its bar, and its way back is to the search.
import type { SearchResult } from '@engine/bindings';
import { es } from '@ui/copy/es';

import { useTrip } from './search-context';
import { SearchStrip } from './strip';
import { useTravel } from './use-travel';
import { Page, type PageProps } from '../../shell/page';

/** `searched` says whether a result is read on this page. */
export function SearchedPage({ searched, back, ...page }: PageProps & { searched: (result: SearchResult) => boolean }) {
  const hit = useTrip(searched);
  const toSearch = useTravel().back;
  return <Page {...page} back={hit ? { label: es.search.strip.backShort, onPress: toSearch } : back} strip={<SearchStrip here={searched} />} found={Boolean(hit)} />;
}
