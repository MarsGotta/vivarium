// Where a review lives. On the iPhone a sheet rises over the part and the part is still seen above it; it closes and returns to the
// part (`.vm-sheet`, 14 points of radius, a grabber, a 50 point header). On the iPad it is the 340 point column to the right of the
// text, as on the Mac (`.vt-panel`), for as long as it is needed.
import { type ReactNode } from 'react';
import { KeyboardAvoidingView, Modal, Platform, Pressable, ScrollView, Text, View, useWindowDimensions } from 'react-native';
import { useSafeAreaInsets } from 'react-native-safe-area-context';

import { review as words } from '../model/copy';
import { shellFor } from '../model/layout';
import { usePalette, withAlpha } from '../theme/palette';
import { IconButton } from '../ui/kit';

/** The boards ring the grouped lists of the iPhone's sheets (`.vm[data-bg="papel"] .vm-group`); the iPad's column has none. */
export function useRing(): boolean {
  const { width } = useWindowDimensions();
  return shellFor(width) === 'tabs';
}

/** `.vm-sheet`: the sheet of the iPhone. `top` is where it starts, as the board draws it for each review. */
export function PhoneSheet({
  visible,
  top,
  onClose,
  title,
  center,
  testID,
  children,
}: {
  visible: boolean;
  top: number;
  onClose: () => void;
  title: string;
  /** What sits in the middle of the header in place of the title (the segmented control of the comments). */
  center?: ReactNode;
  testID: string;
  children: ReactNode;
}) {
  const p = usePalette();
  const insets = useSafeAreaInsets();
  const { height } = useWindowDimensions();
  const start = Math.min(top, Math.max(insets.top + 44, height - 320));
  return (
    <Modal visible={visible} transparent animationType="slide" onRequestClose={onClose}>
      <Pressable accessibilityLabel={words.close} onPress={onClose} style={{ position: 'absolute', top: 0, left: 0, right: 0, bottom: 0, backgroundColor: withAlpha(p.scrimRgb, 0.28) }} />
      <KeyboardAvoidingView
        behavior={Platform.OS === 'ios' ? 'padding' : undefined}
        pointerEvents="box-none"
        style={{ position: 'absolute', top: start, left: 0, right: 0, bottom: 0 }}
      >
        <View
          testID={testID}
          style={{ flex: 1, backgroundColor: p.window, borderTopLeftRadius: 14, borderTopRightRadius: 14, overflow: 'hidden', boxShadow: `0 -8px 30px -10px ${withAlpha(p.shadowRgb, 0.3)}` }}
        >
          <View style={{ alignSelf: 'center', width: 36, height: 5, marginTop: 6, borderRadius: 3, backgroundColor: p.line2 }} />
          <View style={{ height: 50, flexDirection: 'row', alignItems: 'center', paddingHorizontal: 8 }}>
            <View style={{ flex: 1 }} />
            {center ?? (
              <Text accessibilityRole="header" numberOfLines={1} style={{ fontSize: 17, fontWeight: '600', color: p.ink }}>
                {title}
              </Text>
            )}
            <View style={{ flex: 1, alignItems: 'flex-end' }}>
              <IconButton name="x" label={words.close} onPress={onClose} testID="sheet-close" />
            </View>
          </View>
          <ScrollView
            keyboardShouldPersistTaps="handled"
            contentContainerStyle={{ paddingHorizontal: 16, paddingBottom: Math.max(insets.bottom, 16) + 18, flexGrow: 1 }}
            contentInsetAdjustmentBehavior="never"
          >
            {children}
          </ScrollView>
        </View>
      </KeyboardAvoidingView>
    </Modal>
  );
}

/** `.vt-panel`: the iPad's column, 340 points, with the header the review gives it. */
export function SidePanel({ header, testID, children }: { header: ReactNode; testID: string; children: ReactNode }) {
  const p = usePalette();
  return (
    <View testID={testID} style={{ width: 340, borderLeftWidth: 1, borderLeftColor: p.line, backgroundColor: p.panel }}>
      <View style={{ height: 50, flexDirection: 'row', alignItems: 'center', gap: 6, paddingHorizontal: 12 }}>{header}</View>
      <ScrollView keyboardShouldPersistTaps="handled" contentContainerStyle={{ paddingHorizontal: 14, paddingTop: 4, paddingBottom: 24, flexGrow: 1 }}>
        {children}
      </ScrollView>
    </View>
  );
}
