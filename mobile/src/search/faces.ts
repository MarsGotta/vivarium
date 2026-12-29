// What the faces of the results need from the open tree, which the search's answer does not say (`search-faces.ts` of the Mac).
import { useMemo } from 'react';
import type { Notebook, NotebookSection, RetiredPlace } from '@engine/bindings';

import { es } from '@ui/copy/es';
import { needsSearch, placesTelling, standingOf } from '@ui/rules/notebook';
import { documentName } from '@ui/rules/outline-views';
import { dayWords, statusWord } from '@ui/rules/phrases';
import type { FaceWork } from '@ui/rules/search-faces';
import { useWork } from '../lib/use-work';
import { useWorkViews } from '../screens/Vistas';
import { nowSeconds } from '../model/clock';
import { attempt, readCatalogue, type RootsReads } from '../model/roots-reads';

/** What reads where each decision stands. */
interface Standings {
  notebook(workId: string): string;
  retiredEverywhere(workId: string): string;
}

function standingsOf(space: Standings, work: string): ReadonlyMap<string, string> {
  const book = attempt(() => JSON.parse(space.notebook(work)) as Notebook);
  if (!book) return new Map();
  const places = attempt(() => JSON.parse(space.retiredEverywhere(work)) as RetiredPlace[]) ?? [];
  const entries = book.sections.filter((section: NotebookSection) => section.kind === 'decision').flatMap((section) => section.entries);
  return new Map(entries.map((entry) => {
    const standing = standingOf(entry, needsSearch(entry) ? placesTelling(places, entry) : []);
    return [entry.id, es.notebook.standing[standing].toLocaleLowerCase('es')] as const;
  }));
}

/** `words` are those of the answer on screen: what is read for one answer stands until the next. `decided` when the answer has
 * something of the Cuaderno, the only case where its file is read. */
export function useFaceWork(words: string, decided: boolean): FaceWork {
  const { space, work, view } = useWork();
  const id = work?.id;
  const materialName = useWorkViews().views?.materialName ?? '';
  return useMemo(() => {
    const catalogue = space && id ? attempt(() => readCatalogue(space as unknown as RootsReads, id)) : null;
    const now = nowSeconds();
    return {
      rootIcons: new Map((catalogue?.types ?? []).map((type) => [type.id, type.icon])),
      statuses: new Map((view?.nodes ?? []).map((node) => [node.id, statusWord(node)?.toLocaleLowerCase('es') ?? ''])),
      documentNames: new Map((view?.documents ?? []).map((one) => [one.id, one.kind === 'outline' ? documentName(view?.documents, 'outline') : es.documents[one.kind]])),
      materialName,
      standings: decided && space && id ? standingsOf(space as unknown as Standings, id) : new Map(),
      when: (updatedAt: string) => dayWords(Math.floor(Date.parse(updatedAt) / 1000), now),
      year: new Date(now * 1000).getFullYear(),
    };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [space, id, view, words, decided, materialName]);
}
