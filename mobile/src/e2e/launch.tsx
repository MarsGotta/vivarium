// Launch-time navigation for screenshots. This module is reached only through `process.env.EXPO_PUBLIC_E2E === '1'` in
// the root layout, so a normal build neither contains it nor reads any file. The plan is a file `e2e.json` in the app's
// documents, written by whoever takes the screenshots: {"route": "/biblioteca", "work": "tidewater"}.
import { File, Paths } from 'expo-file-system';
import { router } from 'expo-router';
import { useEffect, useRef, useState } from 'react';
import { Appearance, Dimensions, View } from 'react-native';
import type { Conversation } from '@engine/bindings';
import { pinClock as pinEngineClock } from 'vivarium-bridge';
import { useSafeAreaInsets, type EdgeInsets } from 'react-native-safe-area-context';

import { useAi } from '../features/team/ai-context';
import { useHub } from '../features/phone/hub-context';
import type { AiClient } from '../features/team/ai-client';
import { askSteps } from './steps';
import { useSpace } from '../space/space-context';
import { useSync } from '../features/phone/use-sync';
import { nowSeconds, pinClock, zoneSeconds } from '../platform/clock';
import { Waiting } from '../features/phone/PairingSheet';
import { usePalette } from '../theme/palette';
import { note } from './note';
import { useSearchSteps } from './search';
import { firstNote, runSteps } from './notes';
import { buildOrientation, hold } from './orientation';
import { parsePlan, type LaunchPlan } from './plan';
import { AppModal } from '../ui/modal';
import { Welcome } from '../features/library/Welcome';
import { useStates } from './states';

/** A launch's plan is carried out once per process: the effect below runs again whenever the hooks it uses change, and a second
 * pairing with the same code is refused by the Mac (and may leave the phone holding keys the Mac never saw). */
let carriedOut = false;

/** The note she settles on the sheet, once it waits, and the plan's notes and decisions: each taken once per launch. */
let settledNote = false;
let notesTaken = false;

/** The client answers for the Mac's conversations with the plan's own. */
function tell(client: AiClient, talks: readonly unknown[]): void {
  const ask = client.ask.bind(client);
  client.ask = (call, waits) =>
    (JSON.parse(call) as { type: string }).type === 'conversations' ? Promise.resolve({ kind: 'reply', reply: { type: 'conversations', items: talks as Conversation[] } }) : ask(call, waits);
}

export function E2eLaunch() {
  const { choose, space, reload } = useSpace();
  const { pair } = useHub();
  const { openSheet, state, resolve, now: syncNow } = useSync();
  const [code, setCode] = useState<string | null>(null);
  const [plan, setPlan] = useState<LaunchPlan | null>(null);
  const { welcome } = useStates();
  useEffect(() => {
    if (!plan?.notes || !space || notesTaken) return;
    notesTaken = true;
    const done = runSteps(space, plan.notes);
    note('notes-steps.json', { done });
    reload();
    syncNow('manual');
  }, [plan, space, reload, syncNow]);
  useEffect(() => {
    const held = firstNote(state.conflicts);
    if (!plan?.choose || !held || settledNote) return;
    settledNote = true;
    void resolve(held.path, plan.choose, held.stamp, held.id);
    note('notes-choice.json', { ...held, choice: plan.choose });
  }, [plan, state.conflicts, resolve]);
  useSearchSteps(plan?.search);
  const { client } = useAi();
  useEffect(() => {
    if (client && plan?.talks) tell(client, plan.talks);
  }, [client, plan]);
  const p = usePalette();
  const insets = useRef<EdgeInsets | null>(null);
  insets.current = useSafeAreaInsets();
  useEffect(() => {
    if (carriedOut) return;
    carriedOut = true;
    // The build's orientation (EXPO_PUBLIC_E2E_ORIENTATION) is held from the first frame, with or without a plan. The note says how
    // the window and its safe area stood once it turned.
    if (buildOrientation) {
      void hold(buildOrientation).then((ms) =>
        setTimeout(() => note('orientation.json', { orientation: buildOrientation, ms, window: Dimensions.get('window'), insets: insets.current }), 1000),
      );
    }
    const file = new File(Paths.document, 'e2e.json');
    if (!file.exists) return;
    const plan = parsePlan(file.textSync());
    setPlan(plan);
    if (plan.steps) askSteps(plan.steps);
    if (plan.now) {
      // Both clocks: the one the pages read and the one the engine dates what she writes with.
      pinClock(plan.now);
      pinEngineClock(nowSeconds(), zoneSeconds());
    }
    if (plan.scheme) Appearance.setColorScheme(plan.scheme);
    if (plan.work) choose(plan.work);
    // The same code the camera's scan reaches: only the way the text arrives differs.
    if (plan.pair) {
      void pair(plan.pair, (digits) => {
        setCode(digits);
        note('code.json', { code: digits });
      }).then((result) => {
        setCode(null);
        note('pairing.json', result);
        if (plan.route) router.replace(plan.route as never);
      });
    } else if (plan.route) {
      // Once the app's own opening has sent her to where she writes: a route taken before that is taken back by it.
      setTimeout(() => router.replace(plan.route as never), 1200);
    }
    if (plan.sheet) setTimeout(openSheet, 6000);
  }, [choose, pair, openSheet]);
  // The waiting screen the camera's sheet shows, drawn here too because the sheet is opened by a scan.
  if (welcome) {
    return (
      <AppModal visible animationType="none">
        <View style={{ flex: 1, backgroundColor: p.window }}>
          <Welcome />
        </View>
      </AppModal>
    );
  }
  return code ? (
    <AppModal transparent animationType="none">
      <View style={{ flex: 1, justifyContent: 'center', backgroundColor: p.window }}>
        <Waiting code={code} />
      </View>
    </AppModal>
  ) : null;
}
