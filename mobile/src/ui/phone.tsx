// The iPhone's frame: navigation bar, large title and the grouped body, as `vivarium-movil.css` draws them.
import { type ReactNode, type ComponentRef, useRef, useState } from 'react';
import { Pressable, ScrollView, Text, View } from 'react-native';

import { useLaunchStep } from '../platform/launch-step';
import { usePalette } from '../theme/palette';
import { Icon } from './Icon';
import { prose } from './kit';
import { useInsets } from './insets';
import { titleCap } from './title-cap';

/** Wider than anything an end of the bar holds. */
const END_ROOM = 320;

/** An end of the bar. It keeps the width of what it holds, measured where nothing squeezes it, so that a long title gives way. */
function End({ side, children }: { side: 'flex-start' | 'flex-end'; children?: ReactNode }) {
  const [taken, setTaken] = useState(0);
  return (
    <View pointerEvents="box-none" style={{ flexGrow: 1, flexShrink: 0, flexBasis: 0, minWidth: taken, alignItems: side }}>
      <View pointerEvents="box-none" style={{ width: END_ROOM, alignItems: side }}>
        <View onLayout={({ nativeEvent }) => setTaken(Math.ceil(nativeEvent.layout.width))} style={{ flexDirection: 'row', gap: 2 }}>
          {children}
        </View>
      </View>
    </View>
  );
}

/** `.vm-nav`: 44 points with the back link on the left, the title in the middle and the actions on the right. */
export function NavBar({ back, title, actions }: { back?: { label: string; onPress: () => void }; title?: ReactNode; actions?: ReactNode }) {
  const p = usePalette();
  return (
    <View style={{ height: 44, flexDirection: 'row', alignItems: 'center', paddingHorizontal: 8 }}>
      <End side="flex-start">
        {back ? (
          <Pressable
            testID="nav-back"
            accessibilityRole="button"
            accessibilityLabel={back.label}
            onPress={back.onPress}
            style={{ minHeight: 44, flexDirection: 'row', alignItems: 'center', maxWidth: 150 }}
          >
            <Icon name="chevron-left" size={24} color={p.moss} />
            <Text numberOfLines={1} maxFontSizeMultiplier={1.2} style={{ fontSize: 17, color: p.moss }}>
              {back.label}
            </Text>
          </Pressable>
        ) : null}
      </End>
      {title ? <View style={{ flexShrink: 1, marginHorizontal: 6 }}>{title}</View> : null}
      <End side="flex-end">{actions}</End>
    </View>
  );
}

/** `.vm-large`: the large title in Literata. */
export function LargeTitle({ children }: { children: string }) {
  const p = usePalette();
  return (
    <Text
      accessibilityRole="header"
      maxFontSizeMultiplier={titleCap(32)}
      style={[
        prose(true, 32),
        { paddingTop: 2, paddingBottom: 10, paddingHorizontal: 20, fontSize: 32, lineHeight: 38, letterSpacing: -0.32, color: p.ink },
      ]}
    >
      {children}
    </Text>
  );
}

/** A phone screen on the grouped background: the status area, then what the screen draws. */
export function PhoneScreen({ children, testID, paper }: { children: ReactNode; testID: string; paper?: boolean }) {
  const p = usePalette();
  const insets = useInsets();
  return (
    <View testID={testID} style={{ flex: 1, backgroundColor: paper ? p.paper : p.window, paddingTop: insets.top }}>
      {children}
    </View>
  );
}

/** `.vm-body`: the scrolling area with 16 points at the sides. */
export function PhoneBody({ children, flush, scrolls }: { children: ReactNode; flush?: boolean; /** Names the step that scrolls this page for a picture of what stands below the fold. */ scrolls?: string }) {
  const list = useRef<ComponentRef<typeof ScrollView>>(null);
  useLaunchStep(scrolls ?? '', (y) => list.current?.scrollTo({ y: Number(y), animated: false }), Boolean(scrolls));
  return (
    <ScrollView ref={list} contentContainerStyle={{ paddingHorizontal: flush ? 0 : 16, paddingTop: flush ? 0 : 2, paddingBottom: 16 }} contentInsetAdjustmentBehavior="never">
      {children}
    </ScrollView>
  );
}
