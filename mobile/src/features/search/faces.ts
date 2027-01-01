// What the faces of the results need from the open tree, which the search's answer does not say (`search-faces.ts` of the Mac).
import type { Notebook, RetiredPlace } from '@engine/bindings';

import { decisionStandings, faceWorkOf, type FaceWork } from '@ui/rules/search/search-faces';
import { useWork } from '../../space/use-work';
import { useWorkViews } from '../../space/use-work-views';
import { nowSeconds } from '../../platform/clock';
import { attempt, readCatalogue } from '../../space/roots-reads';
import { useRemade } from '../../platform/use-remade';

/** What reads where each decision stands. */
interface Standings {
  notebook(workId: string): string;
  retiredEverywhere(workId: string): string;
}

function standingsOf(space: Standings, work: string): ReadonlyMap<string, string> {
  const book = attempt(() => JSON.parse(space.notebook(work)) as Notebook);
  if (!book) return new Map();
  return decisionStandings(book, attempt(() => JSON.parse(space.retiredEverywhere(work)) as RetiredPlace[]) ?? []);
}

/** `words` are those of the answer on screen: what is read for one answer stands until the next. `decided` when the answer has
 * something of the Cuaderno, the only case where its file is read. */
export function useFaceWork(words: string, decided: boolean): FaceWork {
  const { space, work, view } = useWork();
  const id = work?.id;
  const materialName = useWorkViews().views?.materialName ?? '';
  return useRemade(() => {
    const catalogue = space && id ? attempt(() => readCatalogue(space, id)) : null;
    return faceWorkOf({
      types: catalogue?.types ?? [],
      work: view ?? undefined,
      materialName,
      standings: decided && space && id ? standingsOf(space, id) : new Map(),
      now: nowSeconds(),
    });
  }, [space, id, view, decided, materialName], [words]);
}
