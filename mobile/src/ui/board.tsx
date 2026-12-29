// The pieces the boards of Métricas and of the Cuaderno share: the detail that opens in place (a sheet on the iPhone, the column at
// the right on the iPad), the notice with its «Deshacer», the quiet action and the chip.
import { useCallback, useEffect, useRef, useState, type ReactNode } from 'react';
import { Pressable, ScrollView, Text, View, useWindowDimensions } from 'react-native';

import { touched } from '../model/copy';
import { shellFor } from '../model/layout';
import { SidePanel } from '../review/frame';
import { LowSheet } from '../shell/touch-detail';
import { usePalette, withAlpha } from '../theme/palette';
import { Icon } from './Icon';
import { IconButton, prose } from './kit';
import { titleCap } from './title-cap';

/** Whether this window has the iPad's shape, where the detail is a column and not a sheet. */
export function useWide(): boolean {
  const { width } = useWindowDimensions();
  return shellFor(width) === 'sidebar';
}

/**
 * The detail of what she touched. It opens in place and never takes her to another screen: the small line over it, its name, and
 * what the caller puts inside.
 */
export function BoardDetail({ over, title, onClose, testID, children }: { over?: string; title: ReactNode; onClose: () => void; testID: string; children: ReactNode }) {
  const p = usePalette();
  const wide = useWide();
  const { height } = useWindowDimensions();
  const head = (
    <View style={{ flex: 1 }}>
      {over ? <Text maxFontSizeMultiplier={1.4} style={{ fontSize: 13, lineHeight: 18, color: p.ink3 }}>{over}</Text> : null}
      {title ? (
        <Text accessibilityRole="header" maxFontSizeMultiplier={titleCap(19)} style={{ fontSize: 19, lineHeight: 26, fontWeight: '600', color: p.ink }}>
          {title}
        </Text>
      ) : null}
    </View>
  );
  const close = <IconButton name="x" label={touched.close} color={p.ink2} onPress={onClose} testID={`${testID}-x`} />;
  if (wide) {
    return (
      <SidePanel header={<><View style={{ flex: 1 }} />{close}</>} testID={testID}>
        <View style={{ marginBottom: 8, flexDirection: 'row' }}>{head}</View>
        {children}
      </SidePanel>
    );
  }
  return (
    <LowSheet onClose={onClose} testID={testID}>
      <View style={{ flexDirection: 'row', alignItems: 'flex-start', gap: 8, marginBottom: 8 }}>
        {head}
        {close}
      </View>
      <ScrollView keyboardShouldPersistTaps="handled" style={{ maxHeight: height * 0.56 }}>
        {children}
      </ScrollView>
    </LowSheet>
  );
}

/** A line of a detail: what is said, and what it is. */
export function Fact({ name, value }: { name: string; value: string }) {
  const p = usePalette();
  return (
    <View style={{ flexDirection: 'row', gap: 12, paddingVertical: 11, borderTopWidth: 1, borderTopColor: p.line }}>
      <Text maxFontSizeMultiplier={1.4} style={{ minWidth: 96, fontSize: 15, lineHeight: 21, color: p.ink3 }}>{name}</Text>
      <Text maxFontSizeMultiplier={1.4} style={{ flex: 1, fontSize: 15, lineHeight: 21, color: p.ink }}>{value}</Text>
    </View>
  );
}

/** The summary of a part, in prose. */
export function Summary({ children }: { children: string }) {
  const p = usePalette();
  return children ? <Text style={[prose(false), { marginBottom: 12, fontSize: 16, lineHeight: 25, color: p.ink2 }]}>{children}</Text> : null;
}

/** An action said in moss words, with a target of 44 points. */
export function TextAction({ label, onPress, testID, muted, disabled, accessibilityLabel }: { label: string; onPress: () => void; testID?: string; muted?: boolean; disabled?: boolean; accessibilityLabel?: string }) {
  const p = usePalette();
  return (
    <Pressable
      testID={testID}
      accessibilityRole="button"
      accessibilityLabel={accessibilityLabel ?? label}
      accessibilityState={{ disabled: disabled ?? false }}
      disabled={disabled}
      onPress={onPress}
      style={{ minHeight: 44, justifyContent: 'center', opacity: disabled ? 0.4 : 1 }}
    >
      <Text style={{ fontSize: 15, fontWeight: '500', color: muted ? p.ink3 : p.moss }}>{label}</Text>
    </Pressable>
  );
}

/** A chip that filters or marks; it rises when it is the one chosen. */
export function Chip({ label, on, onPress, testID }: { label: string; on: boolean; onPress: () => void; testID?: string }) {
  const p = usePalette();
  return (
    <Pressable
      testID={testID}
      accessibilityRole="button"
      accessibilityState={{ selected: on }}
      accessibilityLabel={label}
      onPress={onPress}
      hitSlop={4}
      style={{ minHeight: 36, justifyContent: 'center', paddingHorizontal: 14, borderRadius: 18, backgroundColor: on ? p.mossTint : p.raised, borderWidth: 1, borderColor: on ? p.mossLine : p.line }}
    >
      <Text style={{ fontSize: 15, color: on ? p.mossInk : p.ink }}>{label}</Text>
    </Pressable>
  );
}

/** What was just done, or could not be, and the one thing to do about it. */
export interface Passing {
  readonly text: string;
  readonly action?: string;
  readonly act?: () => void;
  /** It says that something was done, and carries the tick of the boards. */
  readonly done?: boolean;
}

/** How long a passing notice stays, with its «Deshacer», as the desktop keeps it. */
export const NOTICE_MS = 8_000;

export function useNotice(): { notice: Passing | null; say: (notice: Passing) => void; hush: () => void } {
  const [notice, setNotice] = useState<Passing | null>(null);
  const timer = useRef<ReturnType<typeof setTimeout> | undefined>(undefined);
  const hush = useCallback(() => {
    clearTimeout(timer.current);
    setNotice(null);
  }, []);
  const say = useCallback((next: Passing) => {
    clearTimeout(timer.current);
    setNotice(next);
    timer.current = setTimeout(() => setNotice(null), NOTICE_MS);
  }, []);
  useEffect(() => () => clearTimeout(timer.current), []);
  return { notice, say, hush };
}

/** The notice at the foot of the page. */
export function NoticeBar({ notice, onDone }: { notice: Passing | null; onDone: () => void }) {
  const p = usePalette();
  if (!notice) return null;
  return (
    <View pointerEvents="box-none" style={{ position: 'absolute', left: 16, right: 16, bottom: 12, alignItems: 'center' }}>
      <View
        testID="notice"
        accessibilityLiveRegion="polite"
        accessibilityRole="alert"
        style={{ minHeight: 48, flexDirection: 'row', alignItems: 'center', gap: 16, paddingHorizontal: 16, borderRadius: 12, backgroundColor: p.ink, boxShadow: `0 8px 24px -8px ${withAlpha(p.shadowRgb, 0.4)}` }}
      >
        {notice.done ? <Icon name="check" size={16} color={p.paper} /> : null}
        <Text style={{ flexShrink: 1, paddingVertical: 10, fontSize: 15, lineHeight: 20, color: p.paper }}>{notice.text}</Text>
        {notice.action && notice.act ? (
          <Pressable
            testID="notice-action"
            accessibilityRole="button"
            accessibilityLabel={notice.action}
            onPress={() => {
              onDone();
              notice.act?.();
            }}
            style={{ minHeight: 44, justifyContent: 'center' }}
          >
            <Text style={{ fontSize: 15, fontWeight: '600', color: p.paper, textDecorationLine: 'underline' }}>{notice.action}</Text>
          </Pressable>
        ) : null}
      </View>
    </View>
  );
}
