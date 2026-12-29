import { computed, inject, resource } from '@angular/core';
import type { NotebookSection } from '../../engine/bindings';
import { Engine } from '../../engine/engine.service';
import { es } from '../../copy/es';
import { needsSearch, placesTelling, standingOf } from '../../rules/notebook';
import { documentName } from '../../rules/outline-views';
import { dayWords, statusWord } from '../../rules/phrases';
import type { FaceWork } from '../../rules/search-faces';
import { SearchStore } from '../../state/search.store';
import { WorkStore } from '../../state/work.store';
import { WorkViewsStore } from '../../state/work-views.store';

/** What the faces of the results need from the open work, which the search's answer does not say. */
export function faceWork() {
  const work = inject(WorkStore);
  const engine = inject(Engine);
  const search = inject(SearchStore);
  const views = inject(WorkViewsStore);
  const clock = resource({ params: () => search.answer()?.words, loader: () => engine.clockNow() });
  const decided = computed(() => search.answer()?.report.areas.some((area) => area.area === 'notebook') ?? false);
  /** Where each decision stands, read only when the results have something of the Cuaderno. */
  const standings = resource({
    params: () => (decided() ? work.work()?.id : undefined),
    loader: async ({ params }) => {
      const [notebook, places] = await Promise.all([engine.notebook(params), engine.retiredEverywhere(params).catch(() => [])]);
      const entries = notebook.sections.filter((section: NotebookSection) => section.kind === 'decision').flatMap((section) => section.entries);
      return new Map(entries.map((entry) => {
        const standing = standingOf(entry, needsSearch(entry) ? placesTelling(places, entry) : []);
        return [entry.id, es.notebook.standing[standing].toLocaleLowerCase('es')] as const;
      }));
    },
  });
  return computed<FaceWork>(() => {
    const open = work.work();
    const catalogue = work.roots.catalogue;
    const now = clock.hasValue() ? clock.value() : Math.floor(Date.now() / 1000);
    return {
      rootIcons: new Map((catalogue.hasValue() ? catalogue.value().types : []).map((type) => [type.id, type.icon])),
      statuses: new Map((open?.nodes ?? []).map((node) => [node.id, statusWord(node)?.toLocaleLowerCase('es') ?? ''])),
      documentNames: new Map((open?.documents ?? []).map((one) => [one.id, one.kind === 'outline' ? documentName(open?.documents, 'outline') : es.documents[one.kind]])),
      materialName: views.materialName(),
      standings: standings.hasValue() ? standings.value() : new Map(),
      when: (updatedAt: string) => dayWords(Math.floor(Date.parse(updatedAt) / 1000), now),
      year: new Date(now * 1000).getFullYear(),
    };
  });
}
