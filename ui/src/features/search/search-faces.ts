import { computed, inject, resource } from '@angular/core';
import { Engine } from '../../engine/engine.service';
import { decisionStandings, faceWorkOf, type FaceWork } from '../../rules/search/search-faces';
import { SearchStore } from '../../state/search/search.store';
import { RootCatalogueStore } from '../../state/roots/root-catalogue.store';
import { OpenWorkStore } from '../../state/tree/open-work.store';
import { WorkViewsStore } from '../../state/story/work-views.store';

/** What the faces of the results need from the open work, which the search's answer does not say. */
export function faceWork() {
  const openWork = inject(OpenWorkStore);
  const rootList = inject(RootCatalogueStore);
  const engine = inject(Engine);
  const search = inject(SearchStore);
  const views = inject(WorkViewsStore);
  const clock = resource({ params: () => search.answer()?.words, loader: () => engine.clockNow() });
  const decided = computed(() => search.answer()?.report.areas.some((area) => area.area === 'notebook') ?? false);
  /** Where each decision stands, read only when the results have something of the Cuaderno. */
  const standings = resource({
    params: () => (decided() ? openWork.id() : undefined),
    loader: async ({ params }) => {
      const [notebook, places] = await Promise.all([engine.notebook(params), engine.retiredEverywhere(params).catch(() => [])]);
      return decisionStandings(notebook, places);
    },
  });
  return computed<FaceWork>(() => {
    const catalogue = rootList.catalogue;
    return faceWorkOf({
      types: catalogue.hasValue() ? catalogue.value().types : [],
      work: openWork.work() ?? undefined,
      materialName: views.materialName(),
      standings: standings.hasValue() ? standings.value() : new Map(),
      now: clock.hasValue() ? clock.value() : Math.floor(Date.now() / 1000),
    });
  });
}
