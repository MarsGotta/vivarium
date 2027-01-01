// «Citar en 3.2»: what the part she is writing is called, and the quote that waits for its editor. The writing screen says which part
// it holds; the material leaves the quote here and opens it, and the editor puts it where the caret was.
import { useSyncExternalStore } from 'react';

export interface OpenPart {
  readonly work: string;
  readonly id: string;
  /** Its number, or its name when it has none. */
  readonly name: string;
  readonly label: string;
}

export interface Quote {
  readonly words: string;
  readonly source: string;
  readonly href: string;
}

let open: OpenPart | null = null;
let waiting: { readonly part: string; readonly quote: Quote } | null = null;
const listeners = new Set<() => void>();
const tell = () => listeners.forEach((listener) => listener());
const listen = (listener: () => void) => {
  listeners.add(listener);
  return () => void listeners.delete(listener);
};

/** The part the editor holds, or none when it takes no quote (locked). */
export function holdPart(part: OpenPart | null): void {
  if (open?.id === part?.id && open?.work === part?.work && open?.name === part?.name) return;
  open = part;
  tell();
}

export function leaveQuote(part: string, quote: Quote): void {
  waiting = { part, quote };
  tell();
}

/** The quote that waits for this part, once. */
export function takeQuote(part: string): Quote | null {
  if (waiting?.part !== part) return null;
  const { quote } = waiting;
  waiting = null;
  return quote;
}

export const useOpenPart = (): OpenPart | null => useSyncExternalStore(listen, () => open);
export const useWaitingQuote = (): string | null => useSyncExternalStore(listen, () => waiting?.part ?? null);
