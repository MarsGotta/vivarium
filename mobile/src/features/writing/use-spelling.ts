// Spelling on the writing screen: the check that runs after a pause in typing, the menu of a marked word and what its choices do.
// The engine does the checking (with iOS's checker under it) and keeps the words she adds or ignores; this hook only asks, in the
// order the desktop does, and tells the editor page what to draw.
import { useCallback, useEffect, useMemo, useRef, useState, type RefObject } from 'react';
import type { Space } from 'vivarium-bridge';
import type { IgnoredWords, SpellingCheck, SpellingEdit, SpellingSettings, IgnoreEdit } from '@engine/bindings';

import type { EditorHandle } from '../../editor/EditorView';
import { useAi } from '../team/ai-context';
import { outcomeOfCall } from '../../space/reviewed';
import { NO_SPELLING, SPELLING_PAUSE_MS, SpellingDriver, type Cancel, type SpellingEnginePort, type SpellingPagePort } from './spelling';
import { type SpellingState } from '../review/check-model';
import type { SpellingTarget } from '../../../editor-web/protocol';

type SpaceHandle = ReturnType<typeof Space.open>;

export interface SpellingMenuState {
  readonly target: SpellingTarget;
  readonly suggestions: readonly string[];
}

export type SpellingController = ReturnType<typeof useSpelling>;

/** The desktop's own commands, through the bridge. */
export function enginePort(space: SpaceHandle, work: string): SpellingEnginePort {
  return {
    settings: () => {
      const out = outcomeOfCall<SpellingSettings>(() => space.spellingSettings(undefined));
      return out.kind === 'done' ? out.value : null;
    },
    check: (paragraphs) => {
      // The practice guide belongs to no work: the engine is told none, not an empty one.
      const out = outcomeOfCall<SpellingCheck>(() => space.checkSpelling(work || undefined, JSON.stringify(paragraphs)));
      return out.kind === 'done' ? out.value : null;
    },
  };
}

function pagePort(editor: RefObject<EditorHandle | null>): SpellingPagePort {
  return {
    paragraphs: async (whole) => {
      const answer = await (editor.current as EditorHandle).ask({ kind: 'spellParagraphs', whole });
      return { token: answer.token, whole: answer.whole, paragraphs: answer.paragraphs };
    },
    show: async (token, whole, results, underlined) => {
      const answer = await (editor.current as EditorHandle).ask({ kind: 'spellShow', token, whole, results, underlined });
      return { drawn: answer.drawn, count: answer.count, words: answer.words };
    },
  };
}

export function useSpelling(ports: { space: SpaceHandle | null; work: string; part: string; editor: RefObject<EditorHandle | null> }) {
  const { space, work, part, editor } = ports;
  const [state, setState] = useState<SpellingState>(NO_SPELLING);
  const [menu, setMenu] = useState<SpellingMenuState | null>(null);
  const [failed, setFailed] = useState(false);
  const live = useRef<Cancel | null>(null);
  const { refresh: aiRefresh, flush: aiFlush } = useAi();
  const timer = useRef<ReturnType<typeof setTimeout> | null>(null);

  const driver = useMemo(() => (space ? new SpellingDriver(enginePort(space, work), pagePort(editor), setState) : null), [space, work, editor]);

  const stop = useCallback(() => {
    if (timer.current) clearTimeout(timer.current);
    timer.current = null;
    if (live.current) live.current.aborted = true;
    live.current = null;
  }, []);

  /** After a pause in typing (or at once with `now`): the paragraphs she edited are checked again. */
  const later = useCallback(
    (now = false) => {
      stop();
      if (!driver) return;
      const cancel: Cancel = { aborted: false };
      live.current = cancel;
      timer.current = setTimeout(() => void driver.run(cancel), now ? 0 : SPELLING_PAUSE_MS);
    },
    [driver, stop],
  );

  /** The editor says the text moved, or that another part was loaded and none of its marks are known. */
  const edited = useCallback(
    (whole: boolean) => {
      if (whole) {
        driver?.forget();
        setState(NO_SPELLING);
      }
      later();
    },
    [driver, later],
  );

  useEffect(() => {
    setMenu(null);
    setFailed(false);
    return stop;
  }, [work, part, driver, stop]);

  /** The author pressed a marked word: the checker's guesses come first, so the rows never move under her finger. */
  const open = useCallback(
    (target: SpellingTarget) => {
      if (!space) return;
      setFailed(false);
      const out = outcomeOfCall<string[]>(() => space.spellingSuggestions(target.word));
      setMenu({ target, suggestions: out.kind === 'done' ? out.value : [] });
    },
    [space],
  );
  const dismiss = useCallback(() => setMenu(null), []);

  /** A suggestion in place of the word: one step of her own typing, which she can undo. */
  const use = useCallback(
    async (text: string) => {
      const chosen = menu;
      setMenu(null);
      if (!chosen) return;
      await editor.current?.ask({ kind: 'spellReplace', target: chosen.target, text });
    },
    [menu, editor],
  );

  /** «Añadir al diccionario propio»: the word goes into her dictionary, in the space's settings, through the store. */
  const keep = useCallback(
    (word: string) => {
      setMenu(null);
      if (!space) return;
      const edit: SpellingEdit = { kind: 'add', word };
      // Her dictionary is the Mac's too: the word counts here at once and waits for the Mac in the queue.
      const out = outcomeOfCall<SpellingSettings>(() => space.changeSpelling(JSON.stringify(edit)));
      setFailed(out.kind !== 'done');
      aiRefresh();
      void aiFlush();
      driver?.forget();
      later(true);
    },
    [space, driver, later, aiRefresh, aiFlush],
  );

  /** «Ignorar en este árbol»: the word is left alone in this work, in the work's own sidecar. */
  const ignore = useCallback(
    (word: string) => {
      setMenu(null);
      if (!space) return;
      const edit: IgnoreEdit = { kind: 'word', word };
      const out = outcomeOfCall<IgnoredWords>(() => space.ignoreSpelling(work, JSON.stringify(edit)));
      setFailed(out.kind !== 'done');
      driver?.forget();
      later(true);
    },
    [space, work, driver, later],
  );

  /** «Ir a la falta»: the word is brought into view and its menu opens. */
  const goTo = useCallback((index: number) => editor.current?.send({ type: 'spellGo', index }), [editor]);

  const words = state.words;
  return { state, words, menu, failed, edited, later, open, dismiss, use, keep, ignore, goTo };
}
