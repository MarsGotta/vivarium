// The search of a screenshot launch: what a hand would do on the page, since a simulator takes no taps from a script. Only a
// build made with EXPO_PUBLIC_E2E=1 holds it.
import { File, Paths } from 'expo-file-system';
import { useEffect } from 'react';
import { Dimensions, Keyboard } from 'react-native';
import type { SearchArea, SearchResult } from '@engine/bindings';

import { useSearchSession } from '../features/search/search-context';
import { useSpace } from '../space/space-context';
import type { SearchSession } from '../features/search/search-model';

export interface SearchSteps {
  /** The last searches to have, oldest first. */
  readonly recent?: readonly string[];
  readonly words?: string;
  readonly filter?: SearchArea;
  /** Opens the nth folded place of the first grouped place, where the board has it open. */
  readonly group?: number;
  /** Chooses the nth listed result; on the iPhone its sheet comes out. */
  readonly pick?: number;
  /** Opens the nth listed result at its place. */
  readonly open?: number;
  /** Files of the space to write over, or to take away (null text), after the search: what a sync would bring. */
  readonly then?: readonly (readonly [string, string | null])[];
  /** The search never answers, or fails. */
  readonly answer?: 'never' | 'fail';
}

const wait = (ms: number) => new Promise<void>((done) => setTimeout(done, ms));

function nth(session: SearchSession, at: number): SearchResult | undefined {
  const listed = session.listed();
  const all = listed.length ? listed : [...session.get().lists.values()].flat();
  return [...all].sort((one, other) => one.ordinal - other.ordinal)[at];
}

async function unfold(session: SearchSession, at: number, wide: boolean): Promise<void> {
  const found = session.get().answer?.report.areas.find((area) => area.groups.length > 0);
  const group = found?.groups[at];
  if (!found || !group) return;
  if (wide) await session.toggle(found.area, group.id);
  else await session.enterGroup({ area: found.area, group: group.id, title: group.label });
}

function change(files: NonNullable<SearchSteps['then']>): void {
  for (const [relative, text] of files) {
    const file = new File(Paths.document, 'Espacio de autoría', ...relative.split('/'));
    if (file.exists) file.delete();
    if (text === null) continue;
    file.parentDirectory.create({ intermediates: true, idempotent: true });
    file.create();
    file.write(text);
  }
}

async function run(session: SearchSession, steps: SearchSteps, wide: boolean, reload: () => void): Promise<void> {
  for (const words of steps.recent ?? []) {
    session.type(words);
    session.remember();
  }
  if (steps.recent) session.type('');
  if (steps.answer === 'never') session.stub = () => new Promise<string>(() => undefined);
  if (steps.answer === 'fail') session.stub = () => Promise.reject(new Error('the screenshot asks for it'));
  if (steps.words !== undefined) await Promise.race([session.enter(steps.words), wait(3000)]);
  if (steps.filter) session.filterBy(steps.filter);
  if (steps.group !== undefined) await unfold(session, steps.group, wide);
  if (steps.then) {
    change(steps.then);
    reload();
    await wait(500);
  }
  const picked = steps.pick === undefined ? undefined : nth(session, steps.pick);
  if (picked && wide) session.choose(picked.ordinal);
  if (picked && !wide) session.show(picked.ordinal);
  const opened = steps.open === undefined ? undefined : nth(session, steps.open);
  if (opened) session.openResult(opened);
  // The boards are drawn with no keyboard over them.
  Keyboard.dismiss();
}

let taken = false;

export function useSearchSteps(steps: SearchSteps | undefined): void {
  const session = useSearchSession();
  const { space, current, reload } = useSpace();
  useEffect(() => {
    if (!steps || !session || !space || !current || taken) return undefined;
    // Once the route of the plan is on screen.
    const timer = setTimeout(() => {
      if (taken) return;
      taken = true;
      const { width, height } = Dimensions.get('window');
      void run(session, steps, Math.min(width, height) >= 700, reload);
    }, 2500);
    return () => clearTimeout(timer);
  }, [steps, session, space, current, reload]);
}
