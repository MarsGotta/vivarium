// The small pieces the boards draw on a page: the title of its bar, its segmented control, its switch and the line it says while
// it reads.
import { Pressable, Text, View } from 'react-native';

import { usePalette, withAlpha } from '../theme/palette';

/** `.vm-nav-t`: the title of a pushed page. */
export function NavTitle({ children }: { children: string }) {
  const p = usePalette();
  return (
    <Text accessibilityRole="header" numberOfLines={1} adjustsFontSizeToFit maxFontSizeMultiplier={1.2} style={{ flexShrink: 1, fontSize: 17, fontWeight: '600', color: p.ink }}>
      {children}
    </Text>
  );
}

/** `.vm-seg`: the segmented control of a page; the chosen option rises, it is never filled with ink. */
export function Seg<T extends string>({ options, value, onChange, label, testID }: { options: readonly { value: T; label: string }[]; value: T; onChange: (value: T) => void; label: string; testID?: string }) {
  const p = usePalette();
  return (
    <View accessibilityRole="tablist" accessibilityLabel={label} testID={testID} style={{ flexDirection: 'row', padding: 2, borderRadius: 9, backgroundColor: p.sunk, marginBottom: 12 }}>
      {options.map((option) => {
        const on = option.value === value;
        return (
          <Pressable
            key={option.value}
            accessibilityRole="tab"
            accessibilityState={{ selected: on }}
            onPress={() => onChange(option.value)}
            testID={`seg-${option.value}`}
            style={{
              flex: 1,
              minHeight: 32,
              borderRadius: 7,
              alignItems: 'center',
              justifyContent: 'center',
              backgroundColor: on ? p.raised : 'transparent',
              boxShadow: on ? `0 1px 3px ${withAlpha(p.shadowRgb, 0.14)}` : undefined,
            }}
          >
            <Text numberOfLines={1} adjustsFontSizeToFit maxFontSizeMultiplier={1.4} style={{ fontSize: 13, fontWeight: on ? '600' : '500', color: p.ink }}>
              {option.label}
            </Text>
          </Pressable>
        );
      })}
    </View>
  );
}

/** `.vm-sw`: the switch, drawn as the board draws it (51 by 31); `dimmed` is a switch that waits for the Mac. */
export function Switch({ on, dimmed }: { on: boolean; dimmed?: boolean }) {
  const p = usePalette();
  return (
    <View accessibilityRole="switch" accessibilityState={{ checked: on, disabled: dimmed ?? false }} style={{ width: 51, height: 31, borderRadius: 16, backgroundColor: on ? p.moss : p.sunk, opacity: dimmed ? 0.4 : 1 }}>
      <View style={{ position: 'absolute', top: 2, [on ? 'right' : 'left']: 2, width: 27, height: 27, borderRadius: 14, backgroundColor: '#FFFFFF', boxShadow: '0 2px 4px rgba(0,0,0,0.2)' }} />
    </View>
  );
}

/** A page reading from the engine says so while it waits, and says so when it could not. */
export function Quiet({ children }: { children: string }) {
  const p = usePalette();
  return <Text style={{ marginTop: 24, textAlign: 'center', fontSize: 15, color: p.ink3 }}>{children}</Text>;
}
