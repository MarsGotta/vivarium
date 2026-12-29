// Where a result of the search is read (E91): the screen each place is opened in, and whether a screen is the one a result
// took her to. Opening reads and draws; it writes nothing.
import { router } from 'expo-router';
import type { SearchResult } from '@engine/bindings';

import { DOCUMENT_FILES, docTitle } from '../model/docs';
import type { WorkView } from '../model/payload';

/** The file of the writing screen a result is read in: a part, or a document of the tree as text. Null for the rest. */
export function partOf(result: SearchResult): string | null {
  const place = result.place;
  if (place.area === 'branches') return place.branchId;
  return place.area === 'tree' ? DOCUMENT_FILES[place.document] : null;
}

/** What the editor is asked to mark of a result. */
export function markFor(result: SearchResult): { text: string; matches: SearchResult['matches']; block: { index: number; offset: number } | null } {
  const at = result.at;
  return { text: result.text, matches: result.matches, block: at.kind === 'block' ? { index: at.index, offset: at.offset } : null };
}

/** The part a conversation is read over: the one its last question was about, else the one she is writing. */
export interface ConversationPart {
  (conversationId: string): string | null;
}

interface Where {
  readonly work: string;
  readonly view: WorkView | null;
  readonly partOfConversation: ConversationPart;
}

function writing(where: Where, part: string | null, title: string): void {
  if (part) router.navigate({ pathname: '/escribir', params: { work: where.work, part, title } });
}

const ENTRY_PAGES: Readonly<Record<string, '/decisiones' | '/revisiones' | '/notas'>> = { decision: '/decisiones', revision: '/revisiones', note: '/notas' };

/** Opens the place of a result, as its own page is opened. */
export function openResult(result: SearchResult, where: Where): void {
  const place = result.place;
  const node = (id: string) => where.view?.nodes.find((one) => one.id === id)?.label;
  switch (place.area) {
    case 'branches':
      return writing(where, place.branchId, node(place.branchId) ?? place.short);
    case 'tree':
      return writing(where, DOCUMENT_FILES[place.document], docTitle[place.document]);
    case 'roots':
      return router.navigate({ pathname: '/raiz', params: { work: where.work, root: place.rootId } });
    case 'notebook':
      // Its page is the roots' view when that view keeps the entry: no section of the Cuaderno lists it.
      if (place.inRoots) return router.navigate({ pathname: '/quien-sabe', params: { work: where.work } });
      return router.navigate({ pathname: ENTRY_PAGES[place.entryKind] ?? '/notas', params: { entry: place.entryId } });
    case 'material': {
      const line = result.at.kind === 'line' ? result.at.lineId : null;
      return router.navigate({ pathname: '/canon', params: { work: where.work, doc: place.documentId, line: line ?? '' } });
    }
    case 'conversations': {
      const part = where.partOfConversation(place.conversationId);
      return writing(where, part, (part && node(part)) || '');
    }
  }
}
