// A field that saves itself: a pause in the typing, leaving the field and closing what holds it all save. It takes the file's words
// again only while she has typed nothing of her own that waits.
import { useCallback, useEffect, useRef, useState } from 'react';

const PAUSE = 800;

export function useAutosave(written: string, save: (words: string) => void) {
  const [typed, setTyped] = useState<string | null>(null);
  const waiting = useRef<string | null>(null);
  const timer = useRef<ReturnType<typeof setTimeout> | null>(null);
  const send = useRef(save);
  send.current = save;
  const flush = useCallback(() => {
    if (timer.current) clearTimeout(timer.current);
    timer.current = null;
    const words = waiting.current;
    waiting.current = null;
    if (words !== null) send.current(words);
  }, []);
  // What was saved is what the file says from now on.
  useEffect(() => {
    if (waiting.current === null) setTyped(null);
  }, [written]);
  useEffect(() => flush, [flush]);
  const type = useCallback(
    (words: string) => {
      setTyped(words);
      waiting.current = words;
      if (timer.current) clearTimeout(timer.current);
      timer.current = setTimeout(flush, PAUSE);
    },
    [flush],
  );
  return { text: typed ?? written, type, flush };
}
