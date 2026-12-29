// Where a review lives. On the iPhone a sheet rises over the part and the part is still seen above it; it closes and returns to the
// part (`.vm-sheet`, 14 points of radius, a grabber, a 50 point header). On the iPad it is the 340 point column to the right of the
// text, as on the Mac (`.vt-panel`), for as long as it is needed.
import { type ComponentRef, type ReactNode, type Ref } from 'react';
import { KeyboardAvoidingView, Platform, Pressable, ScrollView, Text, View, useWindowDimensions, type NativeScrollEvent, type NativeSyntheticEvent } from 'react-native';

import { review as words } from '../model/copy';
import { BAR, PANEL, shellFor } from '../model/layout';
import { usePanelPlacement } from '../shell/side';
import { usePalette, withAlpha } from '../theme/palette';
import { IconButton } from '../ui/kit';
import { AppModal } from '../ui/modal';
import { useInsets } from '../ui/insets';

/** The boards ring the grouped lists of the iPhone's sheets (`.vm[data-bg="papel"] .vm-group`); the iPad's column has none. */
export function useRing(): boolean {
  const { width } = useWindowDimensions();
  return shellFor(width) === 'tabs';
}

/** `.vm-sheet`: the sheet of the iPhone. `top` is where it starts, as the board draws it for each review. */
export function PhoneSheet({
  visible,
  top = Infinity,
  onClose,
  title,
  center,
  back,
  testID,
  bare,
  children,
}: {
  visible: boolean;
  /** Where it starts; a bare sheet takes the height of what it says. */
  top?: number;
  onClose: () => void;
  title: string;
  /** What sits in the middle of the header in place of the title (the segmented control of the comments). */
  center?: ReactNode;
  /** The step before this one, at the left of the header. */
  back?: { label: string; onPress: () => void };
  testID: string;
  /** A sheet with a grabber and no header, closed by pressing outside it: what it says carries its own title, and it is as tall as that. */
  bare?: boolean;
  children: ReactNode;
}) {
  const p = usePalette();
  const insets = useInsets();
  const { height, fontScale } = useWindowDimensions();
  // At the largest text a title is as large as what it heads and wraps over several lines: it goes under the buttons, and scrolls.
  const under = fontScale > 1.6 && !center && !bare;
  const heading = (
    <Text accessibilityRole="header" style={{ flexShrink: 1, textAlign: 'center', fontSize: 17, fontWeight: '600', color: p.ink }}>
      {title}
    </Text>
  );
  const highest = insets.top + 44;
  const start = bare ? highest : Math.min(top, Math.max(highest, height - 320));
  return (
    <AppModal visible={visible} transparent animationType="slide" onRequestClose={onClose}>
      <Pressable accessibilityLabel={words.close} onPress={onClose} style={{ position: 'absolute', top: 0, left: 0, right: 0, bottom: 0, backgroundColor: withAlpha(p.scrimRgb, 0.28) }} />
      <KeyboardAvoidingView
        behavior={Platform.OS === 'ios' ? 'padding' : undefined}
        pointerEvents="box-none"
        style={{ position: 'absolute', top: start, left: 0, right: 0, bottom: 0, justifyContent: 'flex-end' }}
      >
        <View
          testID={testID}
          style={{ flexGrow: bare ? 0 : 1, flexShrink: 1, flexBasis: bare ? 'auto' : 0, backgroundColor: bare ? p.raised : p.window, borderTopLeftRadius: 14, borderTopRightRadius: 14, overflow: 'hidden', boxShadow: `0 -8px 30px -10px ${withAlpha(p.shadowRgb, 0.3)}` }}
        >
          <View style={{ alignSelf: 'center', width: 36, height: 5, marginTop: 6, borderRadius: 3, backgroundColor: p.line2 }} />
          {bare ? <View style={{ height: 18 }} /> : (
            <View style={{ minHeight: 50, flexDirection: 'row', alignItems: 'center', paddingHorizontal: 8 }}>
              <View style={{ flexGrow: 1, alignItems: 'flex-start' }}>
                {back ? <IconButton name="chevron-left" label={back.label} onPress={back.onPress} testID="sheet-back" /> : null}
              </View>
              {center ?? (under ? null : heading)}
              <View style={{ flexGrow: 1, alignItems: 'flex-end' }}>
                <IconButton name="x" label={words.close} onPress={onClose} testID="sheet-close" />
              </View>
            </View>
          )}
          <ScrollView
            style={{ flexGrow: bare ? 0 : 1 }}
            keyboardShouldPersistTaps="handled"
            contentContainerStyle={{ paddingHorizontal: bare ? 20 : 16, paddingBottom: Math.max(insets.bottom, 16) + 18, flexGrow: 1 }}
            contentInsetAdjustmentBehavior="never"
          >
            {under ? heading : null}
            {children}
          </ScrollView>
        </View>
      </KeyboardAvoidingView>
    </AppModal>
  );
}

/**
 * `.vt-panel`: the iPad's column, 340 points, with the header the review gives it. Beside the text when
 * the window has room for both (`panelPlacement`), and over the text's right edge when it has not.
 */
export function SidePanel({ header, testID, fromTop, scroll, children }: {
  /** Null for a column with no header of its own, which starts with its body. */
  header: ReactNode;
  testID: string;
  fromTop?: boolean;
  /** Where the column is scrolled to, for a body that keeps her place. */
  scroll?: { ref: Ref<ComponentRef<typeof ScrollView>>; onScroll: (event: NativeSyntheticEvent<NativeScrollEvent>) => void } | undefined;
  children: ReactNode;
}) {
  const p = usePalette();
  const insets = useInsets();
  const over = usePanelPlacement() === 'over';
  return (
    <View
      testID={testID}
      style={{
        width: PANEL,
        borderLeftWidth: 1,
        borderLeftColor: p.line,
        backgroundColor: p.panel,
        // Beside the writing column it runs from the top of the screen (the board's `.vt-panel`); over it, it starts under the bar.
        ...(over
          ? { position: 'absolute', top: fromTop ? insets.top + BAR : 0, right: 0, bottom: 0, boxShadow: `-12px 0 32px -16px ${withAlpha(p.shadowRgb, 0.3)}` }
          : { paddingTop: fromTop ? insets.top : 0 }),
      }}
    >
      {header === null ? null : <View style={{ height: 50, flexDirection: 'row', alignItems: 'center', gap: 6, paddingHorizontal: 12 }}>{header}</View>}
      <ScrollView ref={scroll?.ref} onScroll={scroll?.onScroll} scrollEventThrottle={64} keyboardShouldPersistTaps="handled" contentContainerStyle={{ paddingHorizontal: 14, paddingTop: 4, paddingBottom: 24, flexGrow: 1 }}>
        {children}
      </ScrollView>
    </View>
  );
}
