// The iPhone's four tabs at the bottom, as `vivarium-movil.css` draws them.
import { Pressable, Text, View } from 'react-native';

import { tabs } from '../copy/copy';
import { usePalette, withAlpha } from '../theme/palette';
import { Icon } from '../ui/Icon';
import { useInsets } from '../ui/insets';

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
