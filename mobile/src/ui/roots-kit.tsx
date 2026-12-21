// The pieces the Raíces boards share (`iPhoneRaiz`, `iPhoneRelacion`, `iPhoneCronologia`, `iPhoneCanon` and their iPad pairs): the
// avatar, the sheet's rows, the tags, the bars along the story, the iPad's bar, and the 44 point text button.
import { KiButton } from '@kimen/react-native/ki-button';
import { KiIcon } from '@kimen/react-native/ki-icon';
import { type ReactNode } from 'react';
import { Pressable, ScrollView, Text, View, useWindowDimensions, type StyleProp, type ViewStyle } from 'react-native';

import { usePalette, type Palette } from '../theme/palette';
import { panelPlacement } from '../model/layout';
import { IconButton, prose } from './kit';

/** The ink and the fill of a thread tone, 0 to 3. */
export function tone(p: Palette, at: number): { ink: string; fill: string } {
  const index = ((at % 4) + 4) % 4;
  return { ink: p.hilo[index] ?? p.hilo[0], fill: p.hiloBg[index] ?? p.hiloBg[0] };
}

/** `.vv-ini`: a round avatar with the letters of a name, in a tone or in the moss tint. */
export function Ini({ text, size = 28, toneAt, ring, testID }: { text: string; size?: number; toneAt?: number; ring?: string; testID?: string }) {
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
      <Text style={{ fontSize: font, fontWeight: '600', letterSpacing: font * 0.02, color: colours.ink }}>{text}</Text>
    </View>
  );
}

/** `.vm-hero`: the avatar, the name in Literata and the line that says what it is. */
export function Hero({ initials, name, line, toneAt }: { initials: string; name: string; line: string; toneAt: number }) {
  const p = usePalette();
  return (
    <View style={{ flexDirection: 'row', alignItems: 'center', gap: 14, marginTop: 4, marginHorizontal: 4, marginBottom: 14 }}>
      <Ini text={initials} size={64} toneAt={toneAt} />
      <View style={{ flex: 1 }}>
        <Text accessibilityRole="header" style={[prose(), { fontSize: 28, lineHeight: 34, color: p.ink }]}>
          {name}
        </Text>
        <Text style={{ marginTop: 2, fontSize: 14, lineHeight: 20, color: p.ink3 }}>{line}</Text>
      </View>
    </View>
  );
}

/** `.vm-tags`: the names a root answers to. */
export function Tags({ items }: { items: readonly string[] }) {
  const p = usePalette();
  if (!items.length) return null;
  return (
    <View style={{ flexDirection: 'row', flexWrap: 'wrap', gap: 6, marginHorizontal: 4, marginBottom: 6 }}>
      {items.map((item) => (
        <View key={item} style={{ height: 28, paddingHorizontal: 10, borderRadius: 14, backgroundColor: p.sunk, justifyContent: 'center' }}>
          <Text style={{ fontSize: 14, color: p.ink2 }}>{item}</Text>
        </View>
      ))}
    </View>
  );
}

/** `.vm-kv`: a row of the sheet, its name in 96 points and its value beside it. */
export function Kv({ label, children, first }: { label: string; children: ReactNode; first?: boolean }) {
  const p = usePalette();
  return (
    <View style={{ flexDirection: 'row', gap: 12, paddingVertical: 11, paddingHorizontal: 16 }}>
      {first ? null : <View style={{ position: 'absolute', top: 0, left: 16, right: 0, height: 1, backgroundColor: p.line }} />}
      <Text style={{ width: 96, fontSize: 15, lineHeight: 22, color: p.ink3 }}>{label}</Text>
      <View style={{ flex: 1, minWidth: 0 }}>{children}</View>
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
export function TextButton({ label, onPress, disabled, testID }: { label: string; onPress?: () => void; disabled?: boolean; testID?: string }) {
  const p = usePalette();
  const off = disabled ?? !onPress;
  return (
    <Pressable
      testID={testID}
      accessibilityRole="button"
      accessibilityLabel={label}
      accessibilityState={{ disabled: off }}
      disabled={off}
      onPress={onPress}
      style={{ minHeight: 44, paddingHorizontal: 8, justifyContent: 'center', opacity: off ? 0.4 : 1 }}
    >
      <Text style={{ fontSize: 17, fontWeight: '600', color: p.moss }}>{label}</Text>
    </Pressable>
  );
}

/** The centred title of a pushed screen's bar. */
export function BarTitle({ children }: { children: string }) {
  const p = usePalette();
  return (
    <Text accessibilityRole="header" numberOfLines={1} style={{ fontSize: 17, fontWeight: '600', color: p.ink }}>
      {children}
    </Text>
  );
}

/** `.vt-bar`: the iPad's bar over the detail: where it is, its name and its actions. */
export function DetailBar({ crumb, title, children }: { crumb?: string | null; title: string; children?: ReactNode }) {
  const p = usePalette();
  return (
    <View style={{ height: 50, flexDirection: 'row', alignItems: 'center', gap: 4, paddingHorizontal: 12 }}>
      {crumb ? (
        <Text numberOfLines={1} style={{ paddingLeft: 8, fontSize: 15, color: p.ink3 }}>
          {`${crumb} /`}
        </Text>
      ) : null}
      <Text accessibilityRole="header" numberOfLines={1} style={{ flexShrink: 1, paddingLeft: crumb ? 0 : 8, fontSize: 17, fontWeight: '600', color: p.ink }}>
        {title}
      </Text>
      <View style={{ flex: 1 }} />
      {children}
    </View>
  );
}

/**
 * A quaternary button of the iPad's bar, with its icon in front. In a window too narrow for the column at the right to stand beside the
 * detail (an iPad held upright), the bar keeps the page's name and shows its actions by their icons alone, each a 44 point target.
 */
export function BarButton({ label, icon, onPress, disabled, testID }: { label: string; icon: string; onPress?: () => void; disabled?: boolean; testID?: string }) {
  const { width } = useWindowDimensions();
  if (panelPlacement(width) === 'over') return <IconButton name={icon} label={label} onPress={onPress} disabled={disabled ?? !onPress} testID={testID} />;
  return (
    <KiButton variant="quaternary" size="sm" disabled={disabled ?? !onPress} onClick={onPress} start={<KiIcon name={icon} />} testID={testID}>
      {label}
    </KiButton>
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
            <Text numberOfLines={1} style={{ fontSize: 13, fontWeight: on ? '600' : '500', color: p.ink }}>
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
