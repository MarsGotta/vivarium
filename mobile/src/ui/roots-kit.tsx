// The pieces the Raíces boards share (`iPhoneRaiz`, `iPhoneRelacion`, `iPhoneCronologia`, `iPhoneCanon` and their iPad pairs): the
// avatar, the bars along the story and the 44 point text button.
import { type ReactNode } from 'react';
import { Pressable, ScrollView, Text, View, type StyleProp, type ViewStyle } from 'react-native';

import { usePalette, type Palette } from '../theme/palette';
import { Icon } from './Icon';
import { WaitMark } from './waits';

/** The ink and the fill of a thread tone, 0 to 3. */
export function tone(p: Palette, at: number): { ink: string; fill: string } {
  const index = ((at % 4) + 4) % 4;
  return { ink: p.hilo[index] ?? p.hilo[0], fill: p.hiloBg[index] ?? p.hiloBg[0] };
}

/** `.vv-ini`: a round avatar with the letters of a name, in a tone or in the moss tint. */
export function Ini({ text, icon, size = 28, toneAt, ring, testID }: { text: string; /** The mark of a kind that has one, in the place of the letters. */ icon?: string | null; size?: number; toneAt?: number; ring?: string; testID?: string }) {
  const p = usePalette();
  const colours = toneAt === undefined ? { ink: p.mossInk, fill: p.mossTint } : tone(p, toneAt);
  const font = size >= 64 ? 22 : size >= 44 ? 15 : 11;
  return (
    <View
      testID={testID}
      style={{
        width: size,
        height: size,
        borderRadius: size / 2,
        backgroundColor: colours.fill,
        alignItems: 'center',
        justifyContent: 'center',
        borderWidth: ring ? 2 : 0,
        borderColor: ring,
      }}
    >
      {icon ? <Icon name={icon} size={Math.round(size * 0.4)} color={colours.ink} /> : (
        <Text maxFontSizeMultiplier={1.2} style={{ fontSize: font, fontWeight: '600', letterSpacing: font * 0.02, color: colours.ink }}>{text}</Text>
      )}
    </View>
  );
}

/** `.vm-tl`: one bar for each episode, as tall as the share of its chapters, over its number. */
export function Bars({ bars, testID }: { bars: readonly { label: string; share: number }[]; testID?: string }) {
  const p = usePalette();
  return (
    <View testID={testID} style={{ backgroundColor: p.raised, borderRadius: 12, overflow: 'hidden' }}>
      <View style={{ height: 70, flexDirection: 'row', alignItems: 'flex-end', gap: 4, paddingTop: 10, paddingHorizontal: 12 }}>
        {bars.map((bar) => (
          <View
            key={bar.label}
            style={{
              flex: 1,
              height: bar.share > 0 ? `${Math.round(bar.share * 100)}%` : 4,
              borderTopLeftRadius: 3,
              borderTopRightRadius: 3,
              backgroundColor: bar.share > 0 ? p.moss3 : p.sunk,
            }}
          />
        ))}
      </View>
      <View style={{ flexDirection: 'row', gap: 4, paddingTop: 4, paddingBottom: 10, paddingHorizontal: 12 }}>
        {bars.map((bar) => (
          <Text key={bar.label} numberOfLines={1} style={{ flex: 1, fontSize: 11, color: p.ink3, textAlign: 'center' }}>
            {bar.label}
          </Text>
        ))}
      </View>
    </View>
  );
}

/** `.vm-txtb`: a text button of the title bar, 44 points tall. */
export function TextButton({ label, onPress, disabled, busy = false, testID }: { label: string; onPress?: () => void; disabled?: boolean; /** Its work is under way: it is off and spins in its place. */ busy?: boolean; testID?: string }) {
  const p = usePalette();
  const off = busy || (disabled ?? !onPress);
  return (
    <Pressable
      testID={testID}
      accessibilityRole="button"
      accessibilityLabel={label}
      accessibilityState={{ disabled: off, busy }}
      disabled={off}
      onPress={onPress}
      style={{ minHeight: 44, paddingHorizontal: 8, justifyContent: 'center', opacity: off && !busy ? 0.4 : 1 }}
    >
      <WaitMark waiting={busy} doing={label}>
        <Text maxFontSizeMultiplier={1.2} style={{ fontSize: 17, fontWeight: '600', color: p.moss }}>{label}</Text>
      </WaitMark>
    </Pressable>
  );
}

/** The centred title of a pushed screen's bar. */
export function BarTitle({ children }: { children: string }) {
  const p = usePalette();
  return (
    <Text accessibilityRole="header" numberOfLines={1} maxFontSizeMultiplier={1.2} style={{ fontSize: 17, fontWeight: '600', color: p.ink }}>
      {children}
    </Text>
  );
}

/** A block under a section title that keeps its own space. */
export function Block({ children, style }: { children: ReactNode; style?: StyleProp<ViewStyle> }) {
  return <View style={style}>{children}</View>;
}

/** `.vm-seg`: the segmented control of the boards; the chosen option rises, it is never filled with ink. */
export function Seg<T extends string>({
  options,
  value,
  onChange,
  label,
  testID,
}: {
  options: readonly { id: T; label: string; disabled?: boolean }[];
  value: T;
  onChange: (id: T) => void;
  label: string;
  testID?: string;
}) {
  const p = usePalette();
  return (
    <View testID={testID} accessibilityRole="tablist" accessibilityLabel={label} style={{ flexDirection: 'row', padding: 2, borderRadius: 9, backgroundColor: p.sunk }}>
      {options.map((option) => {
        const on = option.id === value;
        return (
          <Pressable
            key={option.id}
            testID={`${testID ?? 'seg'}-${option.id}`}
            accessibilityRole="tab"
            accessibilityState={{ selected: on, disabled: option.disabled ?? false }}
            disabled={option.disabled}
            onPress={() => onChange(option.id)}
            style={{
              flex: 1,
              minHeight: 32,
              borderRadius: 7,
              alignItems: 'center',
              justifyContent: 'center',
              opacity: option.disabled ? 0.4 : 1,
              backgroundColor: on ? p.raised : 'transparent',
              boxShadow: on ? `0 1px 3px rgba(${p.shadowRgb}, 0.14)` : undefined,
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

/** A row of choices that scrolls sideways, each 36 points tall: the one chosen is raised. */
export function Chips({ options, value, onChange, label, testID }: { options: readonly { id: string; label: string }[]; value: string; onChange: (id: string) => void; label: string; testID?: string }) {
  const p = usePalette();
  return (
    <ScrollView horizontal showsHorizontalScrollIndicator={false} accessibilityLabel={label} testID={testID} style={{ flexGrow: 0, marginBottom: 10 }} contentContainerStyle={{ gap: 6 }}>
      {options.map((option) => {
        const on = option.id === value;
        return (
          <Pressable
            key={option.id}
            testID={`${testID ?? 'chip'}-${option.id}`}
            accessibilityRole="button"
            accessibilityState={{ selected: on }}
            onPress={() => onChange(option.id)}
            style={{ height: 36, paddingHorizontal: 14, borderRadius: 18, justifyContent: 'center', backgroundColor: on ? p.raised : p.sunk, boxShadow: on ? `0 0 0 1px ${p.line}` : undefined }}
          >
            <Text style={{ fontSize: 15, fontWeight: on ? '600' : '400', color: p.ink }}>{option.label}</Text>
          </Pressable>
        );
      })}
    </ScrollView>
  );
}
