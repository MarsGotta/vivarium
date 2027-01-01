// What the author has on the screen when she writes to the team, in the words the engine accepts: a plain
// lowercase word for the screen, the id of what is open in it and, from the editor, a few of her words.
import type { ChatScreen } from '../../engine/bindings';

/** The views that take the centre of the window, as the workspace names them. */
export type CentreView = 'map' | 'timeline' | 'canon' | 'knowledge' | 'calendar' | 'metrics-roots' | 'metrics-craft';
/** The author's own pages: Tu voz, Preferencias, Topes and the practice guide. */
export type AuthorPage = 'voice' | 'preferences' | 'caps' | 'practice' | 'cloud';

/** What she has in front of her, as the workspace knows it. */
export interface OnScreen {
  page: AuthorPage | null;
  view: CentreView | null;
  notebook: boolean;
  /** The root whose card is open, or null. */
  root: string | null;
  /** A root being written, with no file yet. */
  newRoot: boolean;
  /** The branch or document in the editor, or null. */
  branch: string | null;
  /** The kind of the work's document in the editor, when it is one. */
  document: 'zeed' | 'tone' | 'outline' | 'whereWeAre' | null;
}

/** Her words in the editor: what she has selected, and the start of the paragraph she is at. */
export interface EditorWords {
  selected: string | null;
  near: string | null;
}

const PAGES: Record<AuthorPage, string> = { voice: 'voz', preferences: 'preferencias', caps: 'topes', practice: 'guia-de-practica', cloud: 'copia-en-la-nube' };
const VIEWS: Record<CentreView, string> = {
  map: 'mapa', timeline: 'cronologia', canon: 'canon', knowledge: 'quien-sabe', calendar: 'calendario',
  'metrics-roots': 'metricas', 'metrics-craft': 'metricas-de-escritura',
};
const DOCUMENTS = { zeed: 'semilla', tone: 'tono', outline: 'escaleta', whereWeAre: 'donde-estamos' } as const;

const SELECTED = 400;
const NEAR = 160;

/** The screen, and what is open in it, when it is one thing with an id. */
function shown(place: OnScreen): { view: string; open: string | null } {
  if (place.page) return { view: PAGES[place.page], open: null };
  if (place.view) return { view: VIEWS[place.view], open: null };
  if (place.notebook) return { view: 'cuaderno', open: null };
  if (place.root || place.newRoot) return { view: 'raiz', open: place.root };
  if (!place.branch) return { view: 'obra', open: null };
  return { view: place.document ? DOCUMENTS[place.document] : 'editor', open: place.branch };
}

/** Her words on one line, cut at `limit` characters; null when there are none. */
function clipped(words: string | null, limit: number): string | null {
  const line = words?.replace(/\s+/g, ' ').trim() ?? '';
  if (!line) return null;
  return Array.from(line).slice(0, limit).join('');
}

/** Whether the text of a part or a document is what stands on the screen. */
function written(place: OnScreen): boolean {
  return [place.page, place.view, place.notebook, place.root, place.newRoot].every((other) => !other) && place.branch !== null;
}

/**
 * The screen as it goes to the engine. Her words go only when the text of a part or a document is on the screen;
 * what she has quoted already goes as her quote, so it is not sent a second time as a selection.
 */
export function screenOf(place: OnScreen, words: EditorWords | null, quoted: boolean): ChatScreen {
  const { view, open } = shown(place);
  const seen = written(place) ? words : null;
  return {
    view,
    open,
    selected: quoted ? null : clipped(seen?.selected ?? null, SELECTED),
    near: clipped(seen?.near ?? null, NEAR),
  };
}
