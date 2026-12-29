// The iPad's frame: the 320 point sidebar, with the Árbol fixed over its three tabs and the author's menu in its foot, and the detail
// beside it.
import { es } from '@ui/copy/es';
import { barView } from '@ui/rules/cloud';
import { router } from 'expo-router';
import { useState, type ReactNode } from 'react';
import { Pressable, ScrollView, Text, View } from 'react-native';

import { useCloud } from '../lib/cloud-context';
import { useLaunchStep } from '../lib/launch-step';
import { rowWord } from '../model/cloud';
import { library, sidebar, tabs, you } from '../model/copy';
import { BAR, SIDEBAR } from '../model/layout';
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
            <Text numberOfLines={1} adjustsFontSizeToFit maxFontSizeMultiplier={1.4} style={{ fontSize: 13, fontWeight: on ? '600' : '500', color: p.ink }}>{item.label}</Text>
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

interface SidebarProps {
  /** The open work's name, over everything that is about it. */
  readonly title: string;
  readonly author: string;
  /** The Árbol, which stays where it is while the list scrolls. */
  readonly tree: ReactNode;
  readonly mode: Mode;
  readonly onMode: (mode: Mode) => void;
  readonly onHide: () => void;
  /** The list of the chosen tab: the only part that scrolls. */
  readonly children: ReactNode;
}

/** `.vt-side`: the sidebar. */
export function Sidebar({ title, author, tree, mode, onMode, onHide, children }: SidebarProps) {
  const p = usePalette();
  const insets = useInsets();
  const [menu, setMenu] = useState(false);
  useLaunchStep('space-menu', () => setMenu(true));
  return (
    <View
      testID="sidebar"
      style={{ width: SIDEBAR, backgroundColor: p.panel, borderRightWidth: 1, borderRightColor: p.line, paddingTop: insets.top }}
    >
      <View style={{ height: BAR, flexDirection: 'row', alignItems: 'center', gap: 4, paddingHorizontal: 10 }}>
        <IconButton name="panel-left" label={sidebar.hide} onPress={onHide} testID="hide-sidebar" />
        <Text accessibilityRole="header" numberOfLines={1} style={{ flex: 1, fontSize: 15, fontWeight: '600', color: p.ink }}>
          {title}
        </Text>
      </View>
      {tree}
      <View style={{ flexDirection: 'row', paddingVertical: 8, paddingHorizontal: 12, borderTopWidth: 1, borderTopColor: p.line }}>
        <Segmented mode={mode} onSelect={onMode} />
      </View>
      <ScrollView testID="sidebar-list" style={{ flex: 1 }} contentContainerStyle={{ paddingHorizontal: 10, paddingVertical: 4 }}>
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
  const { status } = useCloud();
  const insets = useInsets();
  const item = (icon: string, label: string, onPress: () => void, word?: string) => (
    <Pressable
      key={label}
      testID={`menu-${icon}`}
      accessibilityRole="menuitem"
      onPress={onPress}
      style={{ minHeight: 44, flexDirection: 'row', alignItems: 'center', gap: 12, paddingHorizontal: 12, borderRadius: 8 }}
    >
      <Icon name={icon} size={20} color={p.moss} />
      <Text style={{ fontSize: 15, color: p.ink }}>{label}</Text>
      {word ? <Text style={{ marginLeft: 'auto', fontSize: 13, color: p.ink3 }}>{word}</Text> : null}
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
          {item(barView(status)?.icon ?? 'cloud', es.cloud.title, () => {
            onClose();
            router.push('/copia');
          }, rowWord(status).word)}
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
