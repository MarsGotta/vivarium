// What a hand would do on a page, for a screenshot launch, since a simulator takes no taps from a script: the plan names steps
// (`"steps": ["quit", "type:Siete."]`) and the component that can carry one out does, once, a moment after it is drawn. Only a
// build made with EXPO_PUBLIC_E2E=1 holds this.
import { useEffect, useRef, useState } from 'react';

let asked: string[] = [];
const listeners = new Set<() => void>();

export function askSteps(steps: readonly string[]): void {
  asked = [...steps];
  for (const listener of listeners) listener();
}

/** Runs `run` with what follows `name:`, when the launch asks for the step and `ready` holds. */
export function useStep(name: string, run: (value: string) => void, ready = true): void {
  const latest = useRef(run);
  latest.current = run;
  const [tick, setTick] = useState(0);
  useEffect(() => {
    const listener = () => setTick((value) => value + 1);
    listeners.add(listener);
    return () => void listeners.delete(listener);
  }, []);
  useEffect(() => {
    const step = asked.find((one) => one === name || one.startsWith(`${name}:`));
    if (!ready || !step) return undefined;
    // Steps are carried out in the order the plan names them.
    const timer = setTimeout(
      () => {
        const at = asked.indexOf(step);
        if (at < 0) return;
        asked.splice(at, 1);
        latest.current(step.slice(name.length + 1));
      },
      2000 + asked.indexOf(step) * 900,
    );
    return () => clearTimeout(timer);
  }, [name, ready, tick]);
}
