// The search in the whole work.
import { call } from '../call';
import type { SearchArea, SearchPage, SearchRecheck, SearchReport, SearchResult } from '../bindings';

export const search = {
  /** Every place of the work that says `text`, with no AI; null when a newer search started. */
  searchWork: (workId: string, text: string) => call<SearchReport | null>('search_work', { workId, text }),
  /** Fifty results from `offset`: of one place or of all (`area` null), and of one of its groups. */
  searchPage: (workId: string, text: string, from: { area: SearchArea | null; group: string | null; offset: number }) =>
    call<SearchPage>('search_page', { workId, text, ...from }),
  /** What became of a result since the search: the same, changed, silent or gone. */
  searchRecheck: (workId: string, text: string, result: SearchResult) => call<SearchRecheck>('search_recheck', { workId, text, result }),
  /** The last five searches of this tree on this computer. */
  recentSearches: (workId: string) => call<string[]>('recent_searches', { workId }),
  /** Keeps a search the author made, not each letter of it. */
  rememberSearch: (workId: string, text: string) => call<string[]>('remember_search', { workId, text }),
  forgetSearches: (workId: string) => call<void>('forget_searches', { workId }),
};
