// The frame every document view shares: on the iPhone a navigation bar with the way back and the Vista / Texto switch; on the iPad the
// detail's bar with the sidebar folded, the title, the switch and the two actions that wait for the Mac. Plus the small pieces the views
// draw with: the initials chip, the point-of-view pill, the shapes of a state and «Notas».
import { router } from 'expo-router';
import { type ReactNode } from 'react';
import { Pressable, ScrollView, Text, View, useWindowDimensions } from 'react-native';

import { docCopy, noteText } from '../model/docs';
import { shellFor } from '../model/layout';
import { Detail } from '../shell/wide';
import { NavBar, PhoneScreen } from '../shell/phone';
import { usePalette, withAlpha, type Palette } from '../theme/palette';
import { Icon } from '../ui/Icon';
import { IconButton, prose, proseItalic } from '../ui/kit';
import type { Block } from '@engine/bindings';
import '../ui/icons';

/** Whether the window is the iPad's: the Mac's layout with the sidebar folded, in place of the stack of the iPhone. */
export function useWide(): boolean {
  const { width } = useWindowDimensions();
  return shellFor(width) === 'sidebar';
}

export interface SegmentOption<T extends string> {
  readonly value: T;
  readonly label: string;
}

/** `.vm-seg`: the segmented control; the chosen option rises, it is never filled with ink. */
export function Segment<T extends string>({ options, value, onChange, width, label, testID }: { options: readonly SegmentOption<T>[]; value: T; onChange: (value: T) => void; width?: number; label: string; testID?: string }) {
  const p = usePalette();
  return (
    <View accessibilityRole="tablist" accessibilityLabel={label} testID={testID} style={{ flexDirection: 'row', padding: 2, borderRadius: 9, backgroundColor: p.sunk, width }}>
      {options.map((option) => {
        const on = option.value === value;
        return (
          <Pressable
            key={option.value}
            accessibilityRole="tab"
            accessibilityState={{ selected: on }}
            onPress={() => onChange(option.value)}
            testID={`seg-${option.value}`}
            style={{ flex: 1, minHeight: 32, borderRadius: 7, alignItems: 'center', justifyContent: 'center', backgroundColor: on ? p.raised : 'transparent', boxShadow: on ? `0 1px 3px ${withAlpha(p.shadowRgb, 0.14)}` : undefined }}
          >
            <Text numberOfLines={1} style={{ fontSize: 13, fontWeight: on ? '600' : '500', color: p.ink }}>
              {option.label}
            </Text>
          </Pressable>
        );
      })}
    </View>
  );
}

export type ViewMode = 'view' | 'text';

/** The two ways to read a document: its Vista, or the plain text in the writing screen. */
export function viewOptions(): SegmentOption<ViewMode>[] {
  return [
    { value: 'view', label: docCopy.view },
    { value: 'text', label: docCopy.text },
  ];
}

/**
 * The page of a document. `phoneNav` replaces what the iPhone's bar holds at the right (the Escaleta has two icons there and puts its
 * three-way switch in the page); `onText` is what «Texto» does.
 */
export function DocFrame({
  testID,
  title,
  back,
  onText,
  switchOptions,
  switchValue,
  onSwitch,
  switchWidth,
  phoneNav,
  children,
}: {
  testID: string;
  title: string;
  back: { label: string; onPress: () => void };
  onText: () => void;
  /** The three-way switch of the Escaleta, which holds «Texto» as its last option. */
  switchOptions?: readonly SegmentOption<string>[];
  switchValue?: string;
  onSwitch?: (value: string) => void;
  switchWidth?: number;
  phoneNav?: ReactNode;
  children: ReactNode;
}) {
  const p = usePalette();
  const wide = useWide();
  const choose = (value: string) => (value === 'text' ? onText() : onSwitch?.(value));
  const switcher = (width: number | undefined) =>
    switchOptions ? (
      <Segment options={switchOptions} value={switchValue ?? ''} onChange={choose} width={width} label={docCopy.view} testID="doc-switch" />
    ) : (
      <Segment options={viewOptions()} value="view" onChange={(value) => value === 'text' && onText()} width={width} label={docCopy.view} testID="doc-switch" />
    );
  if (!wide) {
    return (
      <PhoneScreen testID={testID}>
        <NavBar back={back} actions={phoneNav ?? <View style={{ justifyContent: 'center', paddingRight: 4 }}>{switcher(142)}</View>} />
        <ScrollView contentContainerStyle={{ paddingHorizontal: 16, paddingBottom: 24 }} contentInsetAdjustmentBehavior="never">
          {children}
        </ScrollView>
      </PhoneScreen>
    );
  }
  return (
    <Detail tone="paper" testID={testID}>
      <View style={{ height: 50, flexDirection: 'row', alignItems: 'center', gap: 4, paddingHorizontal: 12 }}>
        <IconButton name="panel-left" label="Mostrar lateral" onPress={back.onPress} testID="nav-back" />
        <Text accessibilityRole="header" numberOfLines={1} style={{ fontSize: 17, fontWeight: '600', color: p.ink }}>
          {title}
        </Text>
        <View style={{ flex: 1 }} />
        {switcher(switchWidth ?? 180)}
        <IconButton name="sparkles" label="Preguntar a la IA" disabled />
        <IconButton name="ellipsis" label="Más" disabled />
      </View>
      {/* The Escaleta's board fills the rest of the screen, as its columns do on the Mac. */}
      <ScrollView contentContainerStyle={{ flexGrow: 1, paddingBottom: 32 }}>{children}</ScrollView>
    </Detail>
  );
}

/** The column of a wide page: up to `max` points with 32 at the sides, in the middle. */
export function Wrap({ max, children }: { max: number; children: ReactNode }) {
  return <View style={{ width: '100%', maxWidth: max + 64, alignSelf: 'center', paddingHorizontal: 32, paddingTop: 22 }}>{children}</View>;
}

/** `.vm-doc-h`: where the document belongs, with its icon in moss. */
export function DocHead({ icon, children, tail }: { icon: string; children: string; tail?: ReactNode }) {
  const p = usePalette();
  return (
    <View style={{ flexDirection: 'row', alignItems: 'center', gap: 6, marginHorizontal: 4, marginBottom: 4 }}>
      <Icon name={icon} size={14} color={p.moss} />
      <Text numberOfLines={1} style={{ flexShrink: 1, fontSize: 13, lineHeight: 18, color: p.ink3 }}>
        {children}
      </Text>
      {tail ? <View style={{ marginLeft: 'auto', flexShrink: 1 }}>{tail}</View> : null}
    </View>
  );
}

/** `.vm-h1` and `.ds-` titles: the page's name in Literata. */
export function H1({ children, size = 30, italic }: { children: string; size?: number; italic?: boolean }) {
  const p = usePalette();
  return (
    <Text accessibilityRole="header" style={[italic ? proseItalic() : prose(), { marginHorizontal: 4, marginBottom: 8, fontSize: size, lineHeight: Math.round(size * 1.2), color: p.ink }]}>
      {children}
    </Text>
  );
}

/** `.vv-mention`: a root named in the text, underlined as dots. */
export function Mention({ children }: { children: string }) {
  const p = usePalette();
  return <Text style={{ textDecorationLine: 'underline', textDecorationStyle: 'dotted', textDecorationColor: p.moss }}>{children}</Text>;
}

/** The tone's ink and its soft ground (`--vv-hilo-N`, `--vv-hilo-N-bg`). */
export function toneOf(p: Palette, tone: number): { ink: string; bg: string } {
  return { ink: p.hilo[tone] ?? p.hilo[0], bg: p.hiloBg[tone] ?? p.hiloBg[0] };
}

/** `.vv-ini`: the round chip with initials, in a thread's tone. */
export function Ini({ text, tone, size = 28 }: { text: string; tone: number; size?: number }) {
  const p = usePalette();
  const t = toneOf(p, tone);
  return (
    <View style={{ width: size, height: size, borderRadius: size / 2, alignItems: 'center', justifyContent: 'center', backgroundColor: t.bg }}>
      <Text style={{ fontSize: Math.max(9, Math.round(size * 0.36)), fontWeight: '600', color: t.ink }}>{text}</Text>
    </View>
  );
}

/** `.vv-pov`: who tells a part, as a small pill with a dot. */
export function Pov({ name, tone }: { name: string; tone: number }) {
  const p = usePalette();
  const t = toneOf(p, tone);
  return (
    <View style={{ flexDirection: 'row', alignItems: 'center', gap: 5, height: 20, paddingHorizontal: 8, borderRadius: 10, backgroundColor: t.bg }}>
      <View style={{ width: 6, height: 6, borderRadius: 3, backgroundColor: t.ink }} />
      <Text numberOfLines={1} style={{ fontSize: 12, fontWeight: '500', color: t.ink }}>
        {name}
      </Text>
    </View>
  );
}

/** `.vv-st`: a state's shape, full, half or empty. */
export function StateDot({ shape, size = 9 }: { shape: 'pub' | 'bor' | 'no'; size?: number }) {
  const p = usePalette();
  const ink = p.ink3;
  return (
    <View style={{ width: size, height: size, borderRadius: size / 2, borderWidth: 1.5, borderColor: shape === 'no' ? p.ink4 : ink, backgroundColor: shape === 'pub' ? ink : 'transparent', overflow: 'hidden', flexDirection: 'row' }}>
      {shape === 'bor' ? <View style={{ width: '50%', height: '100%', backgroundColor: ink }} /> : null}
    </View>
  );
}

/** `.ds-ok`: «✓ Decidido». */
export function Decided({ label, day, small }: { label: string; day?: string | null; small?: boolean }) {
  const p = usePalette();
  const size = small ? 12 : 13;
  return (
    <View style={{ flexDirection: 'row', alignItems: 'center', gap: 4 }}>
      <Icon name="check" size={12} color={p.moss} />
      <Text style={{ fontSize: size, fontWeight: '500', color: p.moss }}>{label}</Text>
      {day ? <Text style={{ fontSize: size, color: p.ink3 }}>{`· ${day}`}</Text> : null}
    </View>
  );
}

/** «Notas»: what the view does not recognise, as the author wrote it. */
export function Notes({ notes }: { notes: readonly Block[] }) {
  const p = usePalette();
  if (notes.length === 0) return null;
  return (
    <View testID="doc-notes" style={{ marginTop: 28, paddingTop: 18, borderTopWidth: 1, borderTopColor: p.line }}>
      <Text style={{ fontSize: 14, fontWeight: '600', color: p.ink }}>
        {docCopy.notes} <Text style={{ fontWeight: '400', color: p.ink3 }}>{docCopy.notesHint}</Text>
      </Text>
      <View style={{ marginTop: 10, gap: 8 }}>
        {notes.map((note) => {
          const { text, heading } = noteText(note);
          return (
            <Text key={note.id} style={{ fontSize: 15, lineHeight: 24, fontWeight: heading ? '600' : '400', color: p.ink2 }}>
              {text}
            </Text>
          );
        })}
      </View>
    </View>
  );
}

/** What a view says while it reads, and when it could not. */
export function ReadState({ failed, onRetry }: { failed: boolean; onRetry: () => void }) {
  const p = usePalette();
  return (
    <View style={{ marginTop: 24, alignItems: 'center', gap: 8 }}>
      <Text style={{ fontSize: 15, color: p.ink3 }}>{failed ? docCopy.failed : docCopy.loading}</Text>
      {failed ? (
        <Pressable accessibilityRole="button" onPress={onRetry}>
          <Text style={{ fontSize: 15, color: p.moss }}>{docCopy.retry}</Text>
        </Pressable>
      ) : null}
    </View>
  );
}

/** Where the way back of a document goes: the route that opened it, or the tab it hangs from. */
export function goBack(fallback: string): void {
  if (router.canGoBack()) router.back();
  else router.replace(fallback as never);
}

