import { DestroyRef, computed, effect, inject, signal, untracked } from '@angular/core';
import type { SearchResult } from '../../engine/bindings';
import { type Place, samePlace } from '../../rules/history';
import { positionOf, totalOf } from '../../rules/search';
import { SearchStore } from '../../state/search.store';
import { WorkStore } from '../../state/work.store';
import { WorkspaceViews } from '../../state/workspace-views';
import { SearchMarks } from '../search';
import { type SearchHost, containersOf, markOf, resultOpening } from './search-opening';

/** The part she left focus mode from to search, which comes back in it (E85). */
function focusReturn(host: SearchHost) {
  const views = inject(WorkspaceViews);
  const behind = signal<string | null>(null);
  const isBehind = (place: Place | null): boolean => place?.kind === 'branch' && place.id === behind();
  effect(() => {
    const [here, searching] = [host.place(), views.searchOpen()];
    untracked(() => {
      if (!searching && here && !isBehind(here)) behind.set(null);
    });
  });
  return {
    behind,
    returned(place: Place): void {
      if (!isBehind(place)) return;
      behind.set(null);
      host.focus(true);
    },
  };
}

/** The strip over the place a result took her to, and the words marked there while it stands (E92). */
function strip(host: SearchHost) {
  const store = inject(SearchStore);
  const views = inject(WorkspaceViews);
  const marks = new SearchMarks();
  const shown = computed(() => {
    const [trip, answer, here] = [store.trip(), store.answer(), host.place()];
    if (!trip || !answer || host.focused() || views.searchOpen() || !samePlace(here, trip.place)) return null;
    const filter = store.filter();
    return {
      words: answer.words, result: trip.result,
      at: positionOf(answer.report.counts, filter, trip.result.ordinal) + 1, total: totalOf(answer.report.counts, filter),
    };
  });
  const marked = computed(() => shown()?.result ?? null);
  effect(() => {
    const result = marked();
    untracked(() => (result ? marks.show(markOf(result, containersOf(result))) : marks.clear()));
  });
  inject(DestroyRef).onDestroy(() => marks.clear());
  return shown;
}

/** A button elsewhere asked for the page with its words searched, as the chat's list of conversations does. */
function followAsked(open: () => Promise<void>): void {
  const store = inject(SearchStore);
  effect(() => {
    const asked = store.asked();
    if (!asked) return;
    untracked(() => {
      store.asked.set(null);
      store.words.set(asked.words);
      void open().then(() => store.enter());
    });
  });
}

/**
 * «Buscar en toda la obra» from anywhere, a result opened at its place, and the strip that leads back (E85, E91, E92).
 */
export function searchJourney(host: SearchHost) {
  const store = inject(SearchStore);
  const work = inject(WorkStore);
  const views = inject(WorkspaceViews);
  const focus = focusReturn(host);
  const opening = resultOpening(host);
  const open = async (): Promise<void> => {
    if (views.searchOpen()) return store.selectAsked.update((times) => times + 1);
    const behind = host.focused() ? work.current()?.id ?? null : null;
    if (behind) host.focus(false);
    await host.openPage();
    focus.behind.set(behind);
  };
  const take = async (result: SearchResult): Promise<void> => {
    focus.behind.set(null);
    await opening.take(result);
  };
  followAsked(open);
  return {
    strip: strip(host),
    open,
    returned: focus.returned,
    opened: take,
    /** «Anterior» and «Siguiente», through the results of the filter that was on. */
    async step(delta: number): Promise<void> {
      const trip = store.trip();
      if (!trip) return;
      const next = await store.step(trip.result.ordinal, delta);
      if (next) await host.passing(() => take(next));
    },
    leave(): void {
      store.trip.set(null);
    },
  };
}
