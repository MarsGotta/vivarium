import { type Signal, inject } from '@angular/core';
import type { SearchPlace, SearchResult, SearchSpot } from '../../engine/bindings';
import type { Place } from '../../rules/shell/history';
import { ChatStore } from '../../state/team/chat.store';
import { DocumentViewsStore, modeKey } from '../../state/documents/document-views.store';
import { NotebookStore } from '../../state/notebook/notebook.store';
import { SearchStore } from '../../state/search/search.store';
import { RootStore } from '../../state/roots/root.store';
import { EditorSessionStore } from '../../state/writing/editor-session.store';
import { WorkStore } from '../../state/writing/work.store';
import { OpenWorkStore } from '../../state/tree/open-work.store';
import { CentreStore } from '../../state/shell/centre.store';
import type { Mark } from '../search';

/** What the way there and back needs from the workspace. */
export interface SearchHost {
  readonly place: Signal<Place | null>;
  readonly focused: Signal<boolean>;
  openPage(): Promise<unknown>;
  openRoot(id: string): Promise<void>;
  openChat(): Promise<void>;
  /** A thing of the material or of the canon, at a line of it when it has one. */
  openMaterial(document: string, line: string | null): Promise<void>;
  /** Quién sabe qué, where the old notes about it are. */
  openKnowledge(): Promise<void>;
  closeViews(): void;
  focus(on: boolean): void;
  /** Runs a move that «Atrás» does not remember as somewhere new. */
  passing(move: () => Promise<void>): Promise<void>;
}

type Where<A extends SearchPlace['area']> = Extract<SearchPlace, { area: A }>;

/** Whether an entry of the notebook is one that the roots' own view keeps. */
const inRoots = (place: SearchPlace): boolean => place.area === 'notebook' && place.inRoots;

/** The sentence with the ones around it, so that the same words twice in a file are told apart. */
export function markOf(result: SearchResult, within: readonly string[]): Mark {
  const place = result.place;
  // That view lists the notes by their titles alone: with the words inside the note, its title says which one it is.
  if (place.area === 'notebook' && place.inRoots && result.at.kind !== 'title') return { sentence: place.title, matches: [{ start: 0, end: place.title.length }], within };
  const before = result.before ? `${result.before.text} ` : '';
  const after = result.after ? ` ${result.after.text}` : '';
  const matches = result.matches.map(({ start, end }) => ({ start: start + before.length, end: end + before.length }));
  return { sentence: `${before}${result.text}${after}`, matches, within };
}

/** The line of a thing of the material, when the result names one, and else the whole view. */
function thingContainers(at: SearchSpot): readonly string[] {
  const id = lineOf(at);
  return id ? [`vv-canon #canon-${CSS.escape(id)}`, 'vv-canon'] : ['vv-canon'];
}

const lineOf = (at: SearchSpot): string | null => (at.kind === 'line' ? at.lineId : null);

/** Where on screen the words of a result are read, the closest first. */
export function containersOf(result: SearchResult): readonly string[] {
  switch (result.place.area) {
    case 'branches':
    case 'tree':
      return ['.workspace .centre'];
    case 'roots':
      return ['.workspace .centre vv-root-pane .root-card'];
    case 'notebook':
      if (result.place.inRoots) return [`vv-who-knows .note-list li[data-entry="${CSS.escape(result.place.entryId)}"]`];
      return ['.workspace .centre vv-note-view', '.workspace .centre vv-notebook-pane vv-side', '.workspace .centre vv-notebook-pane'];
    case 'material':
      return thingContainers(result.at);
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
  const openWork = inject(OpenWorkStore);
  const documents = inject(DocumentViewsStore);
  return async (place: Where<'tree'>, result: SearchResult): Promise<void> => {
    const id = openWork.id();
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
    if (read) notebook.askToRead(place.entryId);
    else notebook.select(place.entryId);
  };
}

/** The place of what is read in a view of its own, when that view is the one on screen. */
function inView(centre: CentreStore, area: 'conversations' | 'material'): Place | null {
  if (area === 'material') return centre.view() === 'canon' ? { kind: 'view', view: 'canon' } : null;
  return centre.view() === 'search' ? null : { kind: 'view', view: 'chat' };
}

/** Opens the place of a result, as its own page is opened, and leaves the trip the strip stands on (E91). */
export function resultOpening(host: SearchHost) {
  const store = inject(SearchStore);
  const [work, session] = [inject(WorkStore), inject(EditorSessionStore)];
  const roots = inject(RootStore);
  const centre = inject(CentreStore);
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
    if (place.area === 'material') return host.openMaterial(place.documentId, lineOf(result.at));
    if (inRoots(place)) return host.openKnowledge();
    if (place.area === 'roots') await host.openRoot(place.rootId);
    else if (place.area === 'notebook') await openEntry(place);
    else if (place.area === 'tree') await openDocument(place, result);
    else await work.openBranch(place.branchId);
    host.closeViews();
  }

  function inNotebook(place: Where<'notebook'>): Place | null {
    if (!place.inRoots) return { kind: 'notebook', section: place.entryKind };
    return centre.view() === 'knowledge' ? { kind: 'view', view: 'knowledge' } : null;
  }

  /** The place she is in now, when it is the one asked for: a part that could not open leaves no strip. */
  function arrived(place: SearchPlace): Place | null {
    if (place.area === 'conversations' || place.area === 'material') return inView(centre, place.area);
    if (place.area === 'notebook') return inNotebook(place);
    if (place.area === 'roots') return roots.view()?.summary.id === place.rootId ? { kind: 'root', id: place.rootId } : null;
    const id = place.area === 'tree' ? place.documentId : place.branchId;
    return session.current()?.id === id ? { kind: 'branch', id } : null;
  }

  return {
    async take(result: SearchResult): Promise<void> {
      if (opening || !await session.flushPending()) return;
      opening = true;
      try {
        store.stand(null);
        await openPlace(result);
        const place = arrived(result.place);
        if (place) store.stand({ result, place });
        void store.remember();
      } finally {
        opening = false;
      }
    },
  };
}
