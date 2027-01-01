// The frame every document view shares: on the iPhone a navigation bar with the way back and the Vista / Texto switch; on the iPad the
// bar over the detail with the title, the work's two views and the switch, beside a sidebar that opens folded.
import { router } from 'expo-router';
import { type ReactNode } from 'react';
import { Pressable, ScrollView, Text, View } from 'react-native';

import { docCopy } from './docs';
import { WideBar } from '../../shell/bar';
import { NavBar, PhoneScreen } from '../../ui/phone';
import { NavTitle } from '../../ui/page-parts';
import { Detail } from '../../ui/wide';
import { usePalette } from '../../theme/palette';
import { Segment, useWide, Wrap, type SegmentOption } from './chrome';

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
  phoneTitle = false,
  bar,
  places,
  aside,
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
  /** Whether the iPhone's bar names the document, where its switch leaves the bar free (`iPhoneEscaleta`). */
  phoneTitle?: boolean;
  /** Replaces the switch in the iPad's bar, for a view with actions of its own. */
  bar?: ReactNode;
  /** Whether the document is the work's, with Mapa and Métricas at hand; the guide is the author's. */
  places?: boolean;
  /** What stands outside the page's scroll: the panel of what was touched, or a notice over it. */
  aside?: ReactNode;
  children: ReactNode;
}) {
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
        <NavBar back={back} title={phoneTitle ? <NavTitle>{title}</NavTitle> : undefined} actions={phoneNav ?? <View style={{ justifyContent: 'center', paddingRight: 4 }}>{switcher(142)}</View>} />
        <ScrollView keyboardShouldPersistTaps="handled" automaticallyAdjustKeyboardInsets contentContainerStyle={{ paddingHorizontal: 16, paddingBottom: 24 }} contentInsetAdjustmentBehavior="never">
          {children}
        </ScrollView>
        {aside}
      </PhoneScreen>
    );
  }
  return (
    <>
    <Detail tone="paper" testID={testID}>
      <WideBar title={title} places={places}>
        {bar ?? switcher(switchWidth ?? 180)}
      </WideBar>
      {/* The Escaleta's board fills the rest of the screen, as its columns do on the Mac. */}
      <ScrollView keyboardShouldPersistTaps="handled" automaticallyAdjustKeyboardInsets contentContainerStyle={{ flexGrow: 1, paddingBottom: 32 }}>{children}</ScrollView>
    </Detail>
    {aside}
    </>
  );
}

/** What stands in a view until it is read: `gaps`, the shape of the document, or that it could not be read and the way to try again. */
export function ReadState({ failed, onRetry, gaps }: { failed: boolean; onRetry: () => void; gaps: ReactNode }) {
  const p = usePalette();
  const wide = useWide();
  if (!failed) return wide ? <Wrap max={720}>{gaps}</Wrap> : gaps;
  return (
    <View style={{ marginTop: 24, alignItems: 'center', gap: 8 }}>
      <Text style={{ fontSize: 15, color: p.ink3 }}>{docCopy.failed}</Text>
      <Pressable accessibilityRole="button" onPress={onRetry} testID="doc-retry">
        <Text style={{ fontSize: 15, color: p.moss }}>{docCopy.retry}</Text>
      </Pressable>
    </View>
  );
}

/** Where the way back of a document goes: the route that opened it, or the tab it hangs from. */
export function goBack(fallback: string): void {
  if (router.canGoBack()) router.back();
  else router.replace(fallback as never);
}

