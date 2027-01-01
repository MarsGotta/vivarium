// What the iPad's frame is drawn with: the pane beside the sidebar, its rows and the author's initials.
import { type ReactNode } from 'react';
import { Pressable, Text, View } from 'react-native';

import { usePalette } from '../theme/palette';
import { Icon } from './Icon';
import { useInsets } from './insets';

/** `.vt-side .vm-row`: a row of the sidebar, 40 points tall with 10 points of radius and no lines between. */
export function SideRow({
  icon,
  indent,
  title,
  meta,
  chevron,
  current,
  warn,
  mark,
  trailing,
  onPress,
  testID,
}: {
  icon?: string;
  indent?: 1 | 2;
  title: string;
  meta?: string;
  chevron?: 'right' | 'down';
  current?: boolean;
  /** Something asks to be put right: the quiet 8 point dot at the end, never red. */
  warn?: boolean;
  /** What waits for her, in words after the same dot: under the title, which keeps the width of the narrow sidebar. */
  mark?: string;
  /** What stands at the end in place of `meta` until it is known. */
  trailing?: ReactNode;
  onPress?: () => void;
  testID?: string;
}) {
  const p = usePalette();
  const left = indent === 2 ? 52 : indent === 1 ? 34 : 12;
  const ink = current ? p.mossInk : p.ink;
  return (
    <Pressable
      testID={testID}
      accessibilityRole="button"
      accessibilityLabel={[title, mark, meta].filter(Boolean).join(', ')}
      accessibilityState={{ selected: current ?? false, disabled: onPress === undefined }}
      disabled={onPress === undefined}
      onPress={onPress}
      style={({ pressed }) => ({
        minHeight: indent ? 36 : 40,
        paddingVertical: 8,
        paddingLeft: left,
        paddingRight: 12,
        borderRadius: 10,
        flexDirection: 'row',
        alignItems: 'center',
        gap: 12,
        backgroundColor: current ? p.mossTint : pressed && onPress ? p.sunk : 'transparent',
      })}
    >
      {icon ? <Icon name={icon} size={20} color={p.moss} /> : null}
      <View style={{ flexShrink: 1, flexGrow: 1 }}>
        <Text numberOfLines={1} style={{ fontSize: indent ? 14 : 15, lineHeight: 22, color: ink, fontWeight: current ? '600' : '400' }}>
          {title}
        </Text>
        {mark ? (
          <View style={{ flexDirection: 'row', alignItems: 'center', gap: 6 }}>
            <View style={{ width: 8, height: 8, borderRadius: 4, backgroundColor: p.warn }} />
            <Text style={{ fontSize: 13, lineHeight: 18, color: p.ink3 }}>{mark}</Text>
          </View>
        ) : null}
      </View>
      {warn ? <View testID={testID ? `${testID}-warn` : undefined} style={{ width: 8, height: 8, borderRadius: 4, backgroundColor: p.warn }} /> : null}
      {meta || chevron || trailing ? (
        <View style={{ flexDirection: 'row', alignItems: 'center', gap: 6 }}>
          {meta ? <Text style={{ fontSize: 15, color: p.ink3 }}>{meta}</Text> : null}
          {trailing}
          {chevron ? <Icon name={chevron === 'right' ? 'chevron-right' : 'chevron-down'} size={16} color={p.ink4} /> : null}
        </View>
      ) : null}
    </Pressable>
  );
}

/** `.vm-sec` inside the sidebar: 12 points. */
export function SideSec({ children, first }: { children: string; first?: boolean }) {
  const p = usePalette();
  return (
    <Text style={{ marginTop: first ? 0 : 14, marginHorizontal: 12, marginBottom: 4, fontSize: 12, lineHeight: 18, color: p.ink3, textTransform: 'uppercase', letterSpacing: 0.24 }}>
      {children}
    </Text>
  );
}

/** The two letters of an avatar: the first of each of the first two words. */
export function initials(name: string): string {
  return name
    .split(/\s+/)
    .filter(Boolean)
    .slice(0, 2)
    .map((word) => word[0]?.toLocaleUpperCase('es') ?? '')
    .join('');
}

/** `.vv-ini`: the round avatar with the author's initials. */
export function Avatar({ name, large }: { name: string; large?: boolean }) {
  const p = usePalette();
  const edge = large ? 44 : 28;
  return (
    <View style={{ width: edge, height: edge, borderRadius: edge / 2, backgroundColor: p.mossTint, alignItems: 'center', justifyContent: 'center' }}>
      <Text maxFontSizeMultiplier={1.2} style={{ fontSize: large ? 15 : 11, fontWeight: '600', letterSpacing: 0.02 * (large ? 15 : 11), color: p.mossInk }}>{initials(name)}</Text>
    </View>
  );
}

/** `.vt-detail` with its bar: the pane beside the sidebar. */
export function Detail({ children, tone, testID }: { children?: ReactNode; tone: 'paper' | 'window'; testID: string }) {
  const p = usePalette();
  const insets = useInsets();
  return (
    <View testID={testID} style={{ flex: 1, minWidth: 0, backgroundColor: tone === 'paper' ? p.paper : p.window, paddingTop: insets.top }}>
      {children}
    </View>
  );
}
