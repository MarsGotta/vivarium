// The frames of the library's boards: a sheet that rises over the page, a small menu where she touched, and a dialog in the middle.
import { useEffect, useState, type ReactNode } from 'react';
import { AccessibilityInfo, KeyboardAvoidingView, Pressable, ScrollView, View, useWindowDimensions } from 'react-native';

import { touched } from '../model/copy';
import { usePalette, withAlpha } from '../theme/palette';
import { useInsets } from './insets';
import { AppModal } from './modal';

function useStill(): boolean {
  const [still, setStill] = useState(false);
  useEffect(() => {
    let there = true;
    void AccessibilityInfo.isReduceMotionEnabled?.()?.then((on) => there && setStill(on));
    return () => {
      there = false;
    };
  }, []);
  return still;
}

function Scrim({ onClose }: { onClose: () => void }) {
  const p = usePalette();
  return <Pressable testID="scrim" accessibilityLabel={touched.close} onPress={onClose} style={{ position: 'absolute', top: 0, left: 0, right: 0, bottom: 0, backgroundColor: withAlpha(p.shadowRgb, 0.25) }} />;
}

/** `.vm-sheet`: from the foot on the iPhone; in the middle and no wider than a column where the window is wide. */
export function Sheet({ onClose, testID, window: onWindow, children }: { onClose: () => void; testID: string; window?: boolean; children: ReactNode }) {
  const p = usePalette();
  const insets = useInsets();
  const still = useStill();
  const { width, height } = useWindowDimensions();
  const middle = width >= 700;
  return (
    <AppModal visible transparent animationType={still ? 'none' : middle ? 'fade' : 'slide'} onRequestClose={onClose}>
      <KeyboardAvoidingView behavior="padding" style={{ flex: 1, justifyContent: middle ? 'center' : 'flex-end', alignItems: 'center' }}>
        <Scrim onClose={onClose} />
        <View
          testID={testID}
          accessibilityViewIsModal
          style={{ width: middle ? 520 : '100%', maxHeight: height - insets.top - 24, backgroundColor: onWindow ? p.window : p.raised, borderTopLeftRadius: 14, borderTopRightRadius: 14, borderBottomLeftRadius: middle ? 14 : 0, borderBottomRightRadius: middle ? 14 : 0 }}
        >
          {middle ? null : <View style={{ alignSelf: 'center', marginTop: 6, width: 36, height: 5, borderRadius: 3, backgroundColor: p.line2 }} />}
          <ScrollView keyboardShouldPersistTaps="handled" contentContainerStyle={{ paddingTop: 12, paddingHorizontal: 16, paddingBottom: middle ? 16 : Math.max(insets.bottom, 34) }}>
            {children}
          </ScrollView>
        </View>
      </KeyboardAvoidingView>
    </AppModal>
  );
}

export interface Spot {
  readonly x: number;
  readonly y: number;
}

/** A menu beside what she touched, kept inside the window. */
export function Menu({ at, wide = 250, onClose, testID, children }: { at: Spot; wide?: number; onClose: () => void; testID: string; children: ReactNode }) {
  const p = usePalette();
  const still = useStill();
  const { width, height } = useWindowDimensions();
  const [tall, setTall] = useState(0);
  return (
    <AppModal visible transparent animationType={still ? 'none' : 'fade'} onRequestClose={onClose}>
      <Pressable testID="scrim" accessibilityLabel={touched.close} onPress={onClose} style={{ flex: 1 }} />
      <View
        testID={testID}
        accessibilityViewIsModal
        onLayout={(event) => setTall(event.nativeEvent.layout.height)}
        style={{ position: 'absolute', width: wide, left: Math.max(8, Math.min(at.x - wide + 24, width - wide - 8)), top: Math.max(48, Math.min(at.y + 14, height - tall - 24)), padding: 4, borderRadius: 10, backgroundColor: p.raised, borderWidth: 1, borderColor: p.line, boxShadow: `0 12px 32px -12px ${withAlpha(p.shadowRgb, 0.35)}` }}
      >
        {children}
      </View>
    </AppModal>
  );
}

/** A question in the middle of the window. */
export function Dialog({ onClose, testID, children }: { onClose: () => void; testID: string; children: ReactNode }) {
  const p = usePalette();
  return (
    <AppModal visible transparent animationType="fade" onRequestClose={onClose}>
      <View style={{ flex: 1, justifyContent: 'center', alignItems: 'center', padding: 24 }}>
        <Scrim onClose={onClose} />
        <View testID={testID} accessibilityViewIsModal style={{ width: '100%', maxWidth: 360, padding: 18, borderRadius: 14, backgroundColor: p.raised }}>
          {children}
        </View>
      </View>
    </AppModal>
  );
}
