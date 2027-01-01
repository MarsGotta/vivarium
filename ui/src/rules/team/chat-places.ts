// What an answer points at: the places of the work its quotes and links name, and how they are written under it.
import type { ChatCitation, ChatPlace, ChatPlaceKind } from '../../engine/bindings';

/** A quote the work holds. */
export type FoundCitation = ChatCitation & { place: ChatPlace };

/** The quotes apart: those with a place, and the words Vivarium does not find in the work, each once. */
export function citationsOf(citations: readonly ChatCitation[]): { found: FoundCitation[]; missing: string[] } {
  const found = citations.filter((citation): citation is FoundCitation => citation.place !== null);
  const missing = citations.filter((citation) => citation.place === null).map((citation) => citation.quote);
  return { found, missing: [...new Set(missing)] };
}

/** The first words of a quote, cut between words, so a list of places stays short. */
export function firstWords(quote: string, limit = 60): string {
  const line = quote.replace(/\s+/g, ' ').trim();
  if (line.length <= limit) return line;
  const cut = line.slice(0, limit + 1);
  const space = cut.lastIndexOf(' ');
  return `${cut.slice(0, space > 0 ? space : limit)}…`;
}

/** What the work holds that a link can name: each id with its kind. */
export type WorkIds = ReadonlyMap<string, ChatPlaceKind>;

function decoded(path: string): string {
  try {
    return decodeURIComponent(path);
  } catch {
    return path;
  }
}

/** The place a link of an answer names, when it is one of the work's ids; a heading after `#` is left aside. */
export function linkedPlace(href: string, ids: WorkIds): { kind: ChatPlaceKind; id: string } | null {
  const id = decoded(href.split(/[#?]/)[0] ?? '').replace(/^(?:\.?\/)+/, '');
  const kind = ids.get(id);
  return kind ? { kind, id } : null;
}
