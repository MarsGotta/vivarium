// The iPhone's frame: navigation bar, large title and the four tabs at the bottom, as `vivarium-movil.css` draws them.
import { type ReactNode } from 'react';
import { Pressable, ScrollView, Text, View } from 'react-native';
import { useSafeAreaInsets } from 'react-native-safe-area-context';

import { tabs } from '../model/copy';
import { usePalette, withAlpha } from '../theme/palette';
import { Icon } from '../ui/Icon';
import { prose } from '../ui/kit';

export type TabName = 'ramas' | 'raices' | 'cuaderno' | 'tu';

const TABS: readonly { name: TabName; label: string; icon: string }[] = [
  { name: 'ramas', label: tabs.ramas, icon: 'git-branch' },
  { name: 'raices', label: tabs.raices, icon: 'network' },
  { name: 'cuaderno', label: tabs.cuaderno, icon: 'notebook-pen' },
  { name: 'tu', label: tabs.tu, icon: 'circle-user-round' },
];

/** `.vm-tabs`: 49 points of tabs above the home indicator, a hairline on top and the paper at 94 %. */
export function PhoneTabBar({ current, onSelect }: { current: TabName; onSelect: (tab: TabName) => void }) {
  const p = usePalette();
  const insets = useSafeAreaInsets();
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
            <Icon name={tab.icon} size={25} color={ink} />
            <Text style={{ fontSize: 10, fontWeight: '500', color: ink }}>{tab.label}</Text>
          </Pressable>
        );
      })}
    </View>
  );
}

/** `.vm-nav`: 44 points with the back link on the left, the title in the middle and the actions on the right. */
export function NavBar({ back, title, actions }: { back?: { label: string; onPress: () => void }; title?: ReactNode; actions?: ReactNode }) {
  const p = usePalette();
  return (
    <View style={{ height: 44, flexDirection: 'row', alignItems: 'center', paddingHorizontal: 8 }}>
      <View style={{ flex: 1, alignItems: 'flex-start' }}>
        {back ? (
          <Pressable
            testID="nav-back"
            accessibilityRole="button"
            accessibilityLabel={back.label}
            onPress={back.onPress}
            style={{ minHeight: 44, flexDirection: 'row', alignItems: 'center', maxWidth: 150 }}
          >
            <Icon name="chevron-left" size={24} color={p.moss} />
            <Text numberOfLines={1} style={{ fontSize: 17, color: p.moss }}>
              {back.label}
            </Text>
          </Pressable>
        ) : null}
      </View>
      {title}
      <View style={{ flex: 1, flexDirection: 'row', justifyContent: 'flex-end', gap: 2 }}>{actions}</View>
    </View>
  );
}

/** `.vm-large`: the large title in Literata. */
export function LargeTitle({ children }: { children: string }) {
  const p = usePalette();
  return (
    <Text
      accessibilityRole="header"
      style={[
        prose(),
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
  const insets = useSafeAreaInsets();
  return (
    <View testID={testID} style={{ flex: 1, backgroundColor: paper ? p.paper : p.window, paddingTop: insets.top }}>
      {children}
    </View>
  );
}

/** `.vm-body`: the scrolling area with 16 points at the sides. */
export function PhoneBody({ children, flush }: { children: ReactNode; flush?: boolean }) {
  return (
    <ScrollView contentContainerStyle={{ paddingHorizontal: flush ? 0 : 16, paddingBottom: 16 }} contentInsetAdjustmentBehavior="never">
      {children}
    </ScrollView>
  );
}
