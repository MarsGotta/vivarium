import { type Signal, inject } from '@angular/core';
import type { SearchPlace, SearchResult } from '../../engine/bindings';
import type { Place } from '../../rules/history';
import { ChatStore } from '../../state/chat.store';
import { DocumentViewsStore, modeKey } from '../../state/document-views.store';
import { NotebookStore } from '../../state/notebook.store';
import { SearchStore } from '../../state/search.store';
import { WorkStore } from '../../state/work.store';
import { WorkspaceViews } from '../../state/workspace-views';
import type { Mark } from '../search';

/** What the way there and back needs from the workspace. */
export interface SearchHost {
  readonly place: Signal<Place | null>;
  readonly focused: Signal<boolean>;
  openPage(): Promise<void>;
  openRoot(id: string): Promise<void>;
  openChat(): Promise<void>;
  closeViews(): void;
  focus(on: boolean): void;
  /** Runs a move that «Atrás» does not remember as somewhere new. */
  passing(move: () => Promise<void>): Promise<void>;
}

type Where<A extends SearchPlace['area']> = Extract<SearchPlace, { area: A }>;

/** The sentence with the ones around it, so that the same words twice in a file are told apart. */
export function markOf(result: SearchResult, within: readonly string[]): Mark {
  const before = result.before ? `${result.before.text} ` : '';
  const after = result.after ? ` ${result.after.text}` : '';
  const matches = result.matches.map(({ start, end }) => ({ start: start + before.length, end: end + before.length }));
  return { sentence: `${before}${result.text}${after}`, matches, within };
}

/** Where on screen the words of a result are read, the closest first. */
export function containersOf(result: SearchResult): readonly string[] {
  switch (result.place.area) {
    case 'branches':
    case 'tree':
      return ['.workspace .centre'];
    case 'roots':
      return ['.workspace .centre vv-root-pane .root-card'];
    case 'notebook':
      return ['.workspace .centre vv-note-view', '.workspace .centre vv-notebook-pane vv-side', '.workspace .centre vv-notebook-pane'];
    case 'conversations': {
      const at = result.at;
      const message = at.kind === 'message'
        ? [`vv-whole-chat ki-message[data-turn="${CSS.escape(at.turnId)}"][message-role="${at.speaker.kind === 'author' ? 'user' : 'assistant'}"]`]
        : [];
      return [...message, 'vv-whole-chat'];
    }
  }
}

/** A document opens on its Vista; a sentence the page does not draw as it is written is read in its Texto. */
function documentOpening() {
  const store = inject(SearchStore);
  const work = inject(WorkStore);
  const documents = inject(DocumentViewsStore);
  return async (place: Where<'tree'>, result: SearchResult): Promise<void> => {
    const id = work.work()?.id;
    if (!id) return;
    const key = modeKey(id, place.documentId);
    documents.choose(key, 'view');
    await work.openBranch(place.documentId);
    setTimeout(() => {
      if (store.trip()?.result.ordinal === result.ordinal && !CSS.highlights.has('vv-search')) documents.choose(key, 'text');
    }, 900);
  };
}

/** Decisiones and Revisiones show the entry to be read; a note opens as Notas shows it. */
function entryOpening() {
  const work = inject(WorkStore);
  const notebook = inject(NotebookStore);
  return async (place: Where<'notebook'>): Promise<void> => {
    const read = place.entryKind === 'decision' || place.entryKind === 'revision';
    await work.openNotebook(read ? null : place.entryId, place.entryKind);
    if (read) notebook.reveal.set(place.entryId);
    else notebook.selected.set(place.entryId);
  };
}

/** Opens the place of a result, as its own page is opened, and leaves the trip the strip stands on (E91). */
export function resultOpening(host: SearchHost) {
  const store = inject(SearchStore);
  const work = inject(WorkStore);
  const views = inject(WorkspaceViews);
  const chat = inject(ChatStore);
  const openEntry = entryOpening();
  const openDocument = documentOpening();
  let opening = false;

  async function openPlace(result: SearchResult): Promise<void> {
    const place = result.place;
    if (place.area === 'conversations') {
      chat.choose(place.conversationId);
      return host.openChat();
    }
    if (place.area === 'roots') await host.openRoot(place.rootId);
    else if (place.area === 'notebook') await openEntry(place);
    else if (place.area === 'tree') await openDocument(place, result);
    else await work.openBranch(place.branchId);
    host.closeViews();
  }

  /** The place she is in now, when it is the one asked for: a part that could not open leaves no strip. */
  function arrived(place: SearchPlace): Place | null {
    if (place.area === 'conversations') return views.searchOpen() ? null : { kind: 'view', view: 'chat' };
    if (place.area === 'notebook') return { kind: 'notebook', section: place.entryKind };
    if (place.area === 'roots') return work.roots.view()?.summary.id === place.rootId ? { kind: 'root', id: place.rootId } : null;
    const id = place.area === 'tree' ? place.documentId : place.branchId;
    return work.current()?.id === id ? { kind: 'branch', id } : null;
  }

  return {
    async take(result: SearchResult): Promise<void> {
      if (opening || !await work.flushPending()) return;
      opening = true;
      try {
        store.trip.set(null);
        await openPlace(result);
        const place = arrived(result.place);
        if (place) store.trip.set({ result, place });
        void store.remember();
      } finally {
        opening = false;
      }
    },
  };
}
