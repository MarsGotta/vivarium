// The iPad's sidebar: 320 points, with the Árbol fixed over its three tabs and the author's menu in its foot.
import { es } from '@ui/copy/es';
import { router } from 'expo-router';
import { useState, type ReactNode } from 'react';
import { Pressable, ScrollView, Text, View } from 'react-native';

import { useLaunchStep } from '../platform/launch-step';
import { library, sidebar, tabs, you } from '../copy/copy';
import { BAR, SIDEBAR } from '../platform/layout';
import { usePalette, withAlpha } from '../theme/palette';
import { Icon } from '../ui/Icon';
import { IconButton } from '../ui/kit';
import { AppModal } from '../ui/modal';
import { useInsets } from '../ui/insets';
import { Avatar } from '../ui/wide';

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

/** The icon and the word of the copy in the cloud. */
export interface CloudRow {
  readonly icon: string;
  readonly word: string;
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
  /** How the copy in the cloud stands, for its row of the author's menu. */
  readonly cloud: CloudRow;
  /** The list of the chosen tab: the only part that scrolls. */
  readonly children: ReactNode;
}

/** `.vt-side`: the sidebar. */
export function Sidebar({ title, author, tree, mode, onMode, onHide, cloud, children }: SidebarProps) {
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
      <AuthorMenu visible={menu} onClose={() => setMenu(false)} cloud={cloud} />
    </View>
  );
}

/** The author's menu: the library, her voice, the guide and Ajustes, as the Mac draws it. */
function AuthorMenu({ visible, onClose, cloud }: { visible: boolean; onClose: () => void; cloud: CloudRow }) {
  const p = usePalette();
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
          {item(cloud.icon, es.cloud.title, () => {
            onClose();
            router.push('/copia');
          }, cloud.word)}
          {item('settings', you.settings, () => {
            onClose();
            router.push('/ajustes');
          })}
        </View>
      </Pressable>
    </AppModal>
  );
}
