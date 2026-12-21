// Launch-time navigation for screenshots. This module is reached only through `process.env.EXPO_PUBLIC_E2E === '1'` in
// the root layout, so a normal build neither contains it nor reads any file. The plan is a file `e2e.json` in the app's
// documents, written by whoever takes the screenshots: {"route": "/biblioteca", "work": "tidewater"}.
import { File, Paths } from 'expo-file-system';
import { router } from 'expo-router';
import { useEffect, useState } from 'react';
import { Appearance, Modal, View } from 'react-native';

import { useHub } from '../lib/hub-context';
import { useSpace } from '../lib/space-context';
import { useSync } from '../lib/use-sync';
import { pinClock } from '../model/clock';
import { Waiting } from '../screens/PairingSheet';
import { usePalette } from '../theme/palette';
import { note } from './note';
import { parsePlan } from './plan';

export function E2eLaunch() {
  const { choose } = useSpace();
  const { pair } = useHub();
  const { openSheet } = useSync();
  const [code, setCode] = useState<string | null>(null);
  const p = usePalette();
  useEffect(() => {
    const file = new File(Paths.document, 'e2e.json');
    if (!file.exists) return;
    const plan = parsePlan(file.textSync());
    if (plan.now) pinClock(plan.now);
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
    } else if (plan.route) router.replace(plan.route as never);
    if (plan.sheet) setTimeout(openSheet, 6000);
  }, [choose, pair, openSheet]);
  // The waiting screen the camera's sheet shows, drawn here too because the sheet is opened by a scan.
  return code ? (
    <Modal transparent animationType="none">
      <View style={{ flex: 1, justifyContent: 'center', backgroundColor: p.window }}>
        <Waiting code={code} />
      </View>
    </Modal>
  ) : null;
}
