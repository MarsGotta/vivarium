// The iPhone's frame: navigation bar, large title and the four tabs at the bottom, as `vivarium-movil.css` draws them.
import { type ReactNode, type ComponentRef, useRef, useState } from 'react';
import { Pressable, ScrollView, Text, View } from 'react-native';

import { tabs } from '../model/copy';
import { useLaunchStep } from '../lib/launch-step';
import { usePalette, withAlpha } from '../theme/palette';
import { Icon } from '../ui/Icon';
import { prose } from '../ui/kit';
import { useInsets } from '../ui/insets';
import { titleCap } from '../ui/title-cap';

export type TabName = 'ramas' | 'raices' | 'cuaderno' | 'tu';

const TABS: readonly { name: TabName; label: string; icon: string }[] = [
  { name: 'ramas', label: tabs.ramas, icon: 'git-branch' },
  { name: 'raices', label: tabs.raices, icon: 'network' },
  { name: 'cuaderno', label: tabs.cuaderno, icon: 'notebook-pen' },
  { name: 'tu', label: tabs.tu, icon: 'circle-user-round' },
];

/** `.vm-tabs`: 49 points of tabs above the home indicator, a hairline on top and the paper at 94 %. */
export function PhoneTabBar({ current, onSelect, dot }: { current: TabName; onSelect: (tab: TabName) => void; dot?: TabName }) {
  const p = usePalette();
  const insets = useInsets();
  return (
    <View
      accessibilityRole="tablist"
      accessibilityLabel={tabs.label}
      testID="phone-tabs"
      style={{
        height: 49 + insets.bottom,
        paddingTop: 6,
        flexDirection: 'row',
        borderTopWidth: 1,
        borderTopColor: p.line,
        backgroundColor: withAlpha(p.paperRgb, 0.94),
      }}
    >
      {TABS.map((tab) => {
        const on = tab.name === current;
        const ink = on ? p.moss : p.ink3;
        return (
          <Pressable
            key={tab.name}
            testID={`tab-${tab.name}`}
            accessibilityRole="tab"
            accessibilityLabel={tab.label}
            accessibilityState={{ selected: on }}
            onPress={() => onSelect(tab.name)}
            style={{ flex: 1, alignItems: 'center', gap: 2 }}
          >
            <View>
              <Icon name={tab.icon} size={25} color={ink} />
              {tab.name === dot ? <View testID={`tab-${tab.name}-dot`} style={{ position: 'absolute', top: 0, right: -4, width: 8, height: 8, borderRadius: 4, backgroundColor: p.warn }} /> : null}
            </View>
            <Text numberOfLines={1} maxFontSizeMultiplier={1.4} style={{ fontSize: 10, fontWeight: '500', color: ink }}>{tab.label}</Text>
          </Pressable>
        );
      })}
    </View>
  );
}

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
