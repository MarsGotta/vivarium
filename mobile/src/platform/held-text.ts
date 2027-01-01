// What she has typed in a field and not yet sent, kept outside the field. A field the iPhone draws in a sheet and the iPad in a column
// is two different views, so a window that crosses the breakpoint draws it again: it starts with her words, not empty. The words leave
// when she sends them, keeps them elsewhere or cancels, as they did when the field was the only place that held them.
import { useCallback, useState } from 'react';

const held = new Map<string, string>();

/** The words held for a field, or none. */
export function heldText(key: string): string | undefined {
  return held.get(key);
}

/** Holds a field's words; an empty field holds nothing. */
export function holdText(key: string, text: string): void {
  if (text === '') held.delete(key);
  else held.set(key, text);
}

/** `useState` for the text of a field, held under `key` so a field drawn again in another layout starts with her words. */
export function useHeldText(key: string, initial = ''): [string, (text: string) => void] {
  const [state, setState] = useState(() => ({ key, text: held.get(key) ?? initial }));
  // A field that now stands for another thing (another selection, another conversation) shows what is held for that one.
  const text = state.key === key ? state.text : (held.get(key) ?? initial);
  const set = useCallback(
    (next: string) => {
      holdText(key, next);
      setState({ key, text: next });
    },
    [key],
  );
  return [text, set];
}
