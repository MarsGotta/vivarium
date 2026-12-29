// The frames of the library's boards: a sheet that rises over the page, a small menu where she touched, and a dialog in the middle.
import { useEffect, useState, type ReactNode } from 'react';
import { AccessibilityInfo, KeyboardAvoidingView, Pressable, ScrollView, Text, View, useWindowDimensions } from 'react-native';

import { touched } from '../model/copy';
import { usePalette, withAlpha } from '../theme/palette';
import { useInsets } from './insets';
import { IconButton } from './kit';
import { AppModal } from './modal';
import { titleCap } from './title-cap';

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

/**
 * `.vm-sheet`: from the foot on the iPhone; in the middle and no wider than a column where the window is wide. `dialog` is the width
 * of a board's own card there (`.vv-dlg`), white and with its margin of 24; `window` is then the iPhone's sheet alone.
 */
export function Sheet({ onClose, testID, window: onWindow, dialog, children }: { onClose: () => void; testID: string; window?: boolean; dialog?: number; children: ReactNode }) {
  const p = usePalette();
  const insets = useInsets();
  const still = useStill();
  const { width } = useWindowDimensions();
  const middle = width >= 700;
  const card = middle && dialog !== undefined;
  const corner = card ? 16 : 14;
  return (
    <AppModal visible transparent animationType={still ? 'none' : middle ? 'fade' : 'slide'} onRequestClose={onClose}>
      {/* Whatever it holds, it never reaches under the status bar: what does not fit below it scrolls. */}
      <KeyboardAvoidingView behavior="padding" style={{ flex: 1, justifyContent: middle ? 'center' : 'flex-end', alignItems: 'center', paddingTop: insets.top + 8 }}>
        <Scrim onClose={onClose} />
        <View
          testID={testID}
          accessibilityViewIsModal
          style={{ width: card ? dialog : middle ? 520 : '100%', maxHeight: '100%', flexShrink: 1, backgroundColor: onWindow && !card ? p.window : p.raised, borderTopLeftRadius: corner, borderTopRightRadius: corner, borderBottomLeftRadius: middle ? corner : 0, borderBottomRightRadius: middle ? corner : 0 }}
        >
          {middle ? null : <View style={{ alignSelf: 'center', marginTop: 6, width: 36, height: 5, borderRadius: 3, backgroundColor: p.line2 }} />}
          <ScrollView keyboardShouldPersistTaps="handled" contentContainerStyle={card ? { padding: 24 } : { paddingTop: 12, paddingHorizontal: 16, paddingBottom: middle ? 16 : Math.max(insets.bottom, 34) }}>
            {children}
          </ScrollView>
        </View>
      </KeyboardAvoidingView>
    </AppModal>
  );
}

/** The head of a sheet with no second line: the title in the middle, the close button on its line and, at the left, the way back. */
export function SheetHead({ title, onClose, back, testID, close = { label: touched.close, testID: `${testID}-x` } }: { title: string; onClose: () => void; back?: () => void; testID: string; close?: { label: string; testID: string } }) {
  const p = usePalette();
  return (
    <View style={{ flexDirection: 'row', alignItems: 'center', marginTop: -6, marginHorizontal: -6, marginBottom: 6 }}>
      {back ? <IconButton name="chevron-left" label={touched.back} onPress={back} testID={`${testID}-back`} /> : <View style={{ width: 44 }} />}
      <Text accessibilityRole="header" maxFontSizeMultiplier={titleCap(17)} style={{ flex: 1, textAlign: 'center', fontSize: 17, lineHeight: 22, fontWeight: '600', color: p.ink }}>{title}</Text>
      <IconButton name="x" label={close.label} color={p.ink2} onPress={onClose} testID={close.testID} />
    </View>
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
  const insets = useInsets();
  return (
    <AppModal visible transparent animationType="fade" onRequestClose={onClose}>
      <View style={{ flex: 1, justifyContent: 'center', alignItems: 'center', paddingHorizontal: 24, paddingTop: Math.max(24, insets.top + 8), paddingBottom: Math.max(24, insets.bottom) }}>
        <Scrim onClose={onClose} />
        {/* A question longer than the window, at the largest text, scrolls: its answers stay within reach. */}
        <View testID={testID} accessibilityViewIsModal style={{ width: '100%', maxWidth: 360, maxHeight: '100%', borderRadius: 14, backgroundColor: p.raised }}>
          <ScrollView style={{ flexGrow: 0 }} contentContainerStyle={{ padding: 18 }} keyboardShouldPersistTaps="handled">
            {children}
          </ScrollView>
        </View>
      </View>
    </AppModal>
  );
}
