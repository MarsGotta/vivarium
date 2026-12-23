// The iPad's frame: the 320 point sidebar with its three modes and the author's menu in its foot, and the detail beside it.
import { router } from 'expo-router';
import { useState, type ReactNode } from 'react';
import { Pressable, ScrollView, Text, View } from 'react-native';

import { library, sidebar, tabs, you } from '../model/copy';
import { usePalette, withAlpha } from '../theme/palette';
import { Icon } from '../ui/Icon';
import { IconButton } from '../ui/kit';
import { AppModal } from '../ui/modal';
import { useInsets } from '../ui/insets';

export type Mode = 'ramas' | 'raices' | 'cuaderno';

const MODES: readonly { name: Mode; label: string }[] = [
  { name: 'ramas', label: tabs.ramas },
  { name: 'raices', label: tabs.raices },
  { name: 'cuaderno', label: tabs.cuaderno },
];

/** `.vm-seg`: the segmented control; the chosen option rises, it is never filled with ink. */
export function Segmented({ mode, onSelect }: { mode: Mode; onSelect: (mode: Mode) => void }) {
  const p = usePalette();
  return (
    <View
      accessibilityRole="tablist"
      accessibilityLabel={sidebar.mode}
      testID="sidebar-modes"
      style={{ flex: 1, flexDirection: 'row', padding: 2, borderRadius: 9, backgroundColor: p.sunk }}
    >
      {MODES.map((item) => {
        const on = item.name === mode;
        return (
          <Pressable
            key={item.name}
            testID={`mode-${item.name}`}
            accessibilityRole="tab"
            accessibilityState={{ selected: on }}
            onPress={() => onSelect(item.name)}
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
            <Text style={{ fontSize: 13, fontWeight: on ? '600' : '500', color: p.ink }}>{item.label}</Text>
          </Pressable>
        );
      })}
    </View>
  );
}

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
      {meta || chevron ? (
        <View style={{ flexDirection: 'row', alignItems: 'center', gap: 6 }}>
          {meta ? <Text style={{ fontSize: 15, color: p.ink3 }}>{meta}</Text> : null}
          {chevron ? <Icon name={chevron === 'right' ? 'chevron-right' : 'chevron-down'} size={16} color={p.ink4} /> : null}
        </View>
      ) : null}
    </Pressable>
  );
}

/** `.vm-sec` inside the sidebar: 12 points. */
export function SideSec({ children }: { children: string }) {
  const p = usePalette();
  return (
    <Text style={{ marginTop: 14, marginHorizontal: 12, marginBottom: 4, fontSize: 12, lineHeight: 18, color: p.ink3, textTransform: 'uppercase', letterSpacing: 0.24 }}>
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
      <Text style={{ fontSize: large ? 15 : 11, fontWeight: '600', letterSpacing: 0.02 * (large ? 15 : 11), color: p.mossInk }}>{initials(name)}</Text>
    </View>
  );
}

/** `.vt-side`: the sidebar. `children` is the list of the chosen mode. */
export function Sidebar({ mode, author, onMode, children }: { mode: Mode; author: string; onMode: (mode: Mode) => void; children: ReactNode }) {
  const p = usePalette();
  const insets = useInsets();
  const [menu, setMenu] = useState(false);
  return (
    <View
      testID="sidebar"
      style={{ width: 320, backgroundColor: p.panel, borderRightWidth: 1, borderRightColor: p.line, paddingTop: insets.top }}
    >
      <View style={{ height: 50, flexDirection: 'row', alignItems: 'center', gap: 4, paddingHorizontal: 10 }}>
        <Segmented mode={mode} onSelect={onMode} />
      </View>
      <ScrollView style={{ flex: 1 }} contentContainerStyle={{ paddingHorizontal: 10, paddingVertical: 4 }}>
        {children}
      </ScrollView>
      <Pressable
        testID="author-menu"
        accessibilityRole="button"
        accessibilityLabel={`${author}, ${sidebar.menu}`}
        onPress={() => setMenu(true)}
        style={{
          flexDirection: 'row',
          alignItems: 'center',
          gap: 10,
          paddingTop: 10,
          paddingHorizontal: 20,
          paddingBottom: Math.max(26, insets.bottom + 6),
          borderTopWidth: 1,
          borderTopColor: p.line,
        }}
      >
        <Avatar name={author} />
        <Text style={{ fontSize: 15, color: p.ink }}>{author}</Text>
        <View style={{ marginLeft: 'auto' }}>
          <Icon name="chevrons-up-down" size={16} color={p.ink3} />
        </View>
      </Pressable>
      <AuthorMenu visible={menu} onClose={() => setMenu(false)} />
    </View>
  );
}

/** The author's menu: the library, her voice, the guide and Ajustes, as the Mac draws it. */
function AuthorMenu({ visible, onClose }: { visible: boolean; onClose: () => void }) {
  const p = usePalette();
  const insets = useInsets();
  const item = (icon: string, label: string, onPress: () => void) => (
    <Pressable
      key={label}
      testID={`menu-${icon}`}
      accessibilityRole="menuitem"
      onPress={onPress}
      style={{ minHeight: 44, flexDirection: 'row', alignItems: 'center', gap: 12, paddingHorizontal: 12, borderRadius: 8 }}
    >
      <Icon name={icon} size={20} color={p.moss} />
      <Text style={{ fontSize: 15, color: p.ink }}>{label}</Text>
    </Pressable>
  );
  return (
    <AppModal visible={visible} transparent animationType="fade" onRequestClose={onClose}>
      <Pressable accessibilityLabel={sidebar.menu} style={{ flex: 1 }} onPress={onClose}>
        <View
          style={{
            position: 'absolute',
            left: 10,
            bottom: Math.max(26, insets.bottom + 6) + 56,
            width: 300,
            padding: 6,
            borderRadius: 14,
            backgroundColor: p.raised,
            boxShadow: `0 0 0 1px ${withAlpha(p.shadowRgb, 0.08)}, 0 8px 24px -6px ${withAlpha(p.shadowRgb, 0.18)}`,
          }}
        >
          {item('library', library.title, () => {
            onClose();
            router.push('/biblioteca');
          })}
          {item('feather', you.voice, () => {
            onClose();
            router.push('/voz');
          })}
          {item('target', you.guide, () => {
            onClose();
            router.push({ pathname: '/documento', params: { doc: 'guide' } });
          })}
          <View style={{ height: 1, marginVertical: 4, marginHorizontal: 6, backgroundColor: p.line }} />
          {item('settings', you.settings, () => {
            onClose();
            router.push('/ajustes');
          })}
        </View>
      </Pressable>
    </AppModal>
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
