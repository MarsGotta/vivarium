// The clocks of the waits (`model/waits.ts`) as hooks: where a wait stands, whether something has lasted long enough to be said, and a
// button's press from the finger to its end.
import { useCallback, useEffect, useRef, useState } from 'react';
import { AccessibilityInfo } from 'react-native';
import { es } from '@ui/copy/es';

import { DONE_FOR, nextLook, REST, settled, stageOf, type ButtonState, type Outcome, type WaitStage } from '../model/waits';

/** Where a wait stands while it is `active`. `beat` changes with every sign of life of who was asked; `goOn` counts the thirty seconds again. */
export function useStage(active: boolean, beat?: unknown): { stage: WaitStage; goOn: () => void } {
  const [stage, setStage] = useState<WaitStage>('quiet');
  const [asked, setAsked] = useState(0);
  const started = useRef(0);
  useEffect(() => {
    if (!active) return undefined;
    started.current = Date.now();
    return () => setStage('quiet');
  }, [active]);
  useEffect(() => {
    if (!active) return undefined;
    const heard = Date.now();
    let timer: ReturnType<typeof setTimeout> | undefined;
    const look = () => {
      const now = Date.now();
      setStage(stageOf(now - started.current, now - heard));
      const wait = nextLook(now - started.current, now - heard);
      if (wait !== null) timer = setTimeout(look, wait);
    };
    look();
    return () => clearTimeout(timer);
  }, [active, beat, asked]);
  const goOn = useCallback(() => setAsked((count) => count + 1), []);
  return { stage, goOn };
}

/** Whether `active` has lasted `after` milliseconds. */
export function useLate(active: boolean, after: number): boolean {
  const [late, setLate] = useState(false);
  useEffect(() => {
    if (!active) return undefined;
    const timer = setTimeout(() => setLate(true), after);
    return () => {
      clearTimeout(timer);
      setLate(false);
    };
  }, [active, after]);
  return active && late;
}

/** Once what was drawn last is on the screen: a read that follows holds the app's thread, and the gaps have to be there first. */
export const painted = (): Promise<void> => new Promise((done) => setTimeout(done, 0));

/** What a press does: it may end at once, or later. */
export type Work = () => Outcome | Promise<Outcome>;

const later = (answer: Outcome | Promise<Outcome>): answer is Promise<Outcome> => typeof (answer as Promise<Outcome> | undefined)?.then === 'function';

/**
 * A button's press: `work` starts inside the press, a second press waits for the first to end, and what it did or why it could not is
 * said for two seconds or until it is tried again.
 */
export function usePress(work: Work): { state: ButtonState; press: () => void } {
  const [state, setState] = useState<ButtonState>(REST);
  const busy = useRef(false);
  const here = useRef(true);
  const timer = useRef<ReturnType<typeof setTimeout> | undefined>(undefined);
  useEffect(() => {
    here.current = true;
    return () => {
      here.current = false;
      clearTimeout(timer.current);
    };
  }, []);
  const settle = (outcome: Outcome) => {
    busy.current = false;
    if (!here.current) return;
    const next = settled(outcome);
    setState(next);
    if (next.kind === 'done') timer.current = setTimeout(() => setState(REST), DONE_FOR);
    if (next.kind === 'failed') AccessibilityInfo.announceForAccessibility(next.reason);
  };
  const press = () => {
    if (busy.current) return;
    clearTimeout(timer.current);
    const answer = work();
    if (!later(answer)) return settle(answer);
    busy.current = true;
    setState({ kind: 'waiting' });
    answer.then(settle, () => settle({ failed: es.waits.failed }));
  };
  return { state, press };
}
