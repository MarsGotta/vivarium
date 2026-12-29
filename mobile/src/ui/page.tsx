// The frame of a page that hangs from the Cuaderno or from Tú, as the boards draw it: on the iPhone a navigation bar with the way
// back, the title in the middle and the actions at the right; on the iPad the detail's bar with the title and the actions.
import type { SearchResult } from '@engine/bindings';
import { type ComponentRef, type ReactNode, useRef } from 'react';
import { Pressable, ScrollView, Text, View, useWindowDimensions } from 'react-native';

import { es } from '@ui/copy/es';
import { useTrip } from '../lib/search-context';
import { BAR, shellFor } from '../model/layout';
import { SearchStrip } from '../search/strip';
import { useTravel } from '../search/use-travel';
import { BarButton, WideBar } from '../shell/bar';
import { Detail } from '../shell/wide';
import { NavBar, PhoneScreen } from '../shell/phone';
import { usePalette, withAlpha } from '../theme/palette';
import { Bringer } from './bring';
import { Icon } from './Icon';
import { IconButton } from './kit';
import './icons';

export interface PageAction {
  readonly label: string;
  readonly icon: string;
  readonly onPress?: () => void;
  readonly disabled?: boolean;
  readonly testID?: string;
}

const nowhere = () => false;

/** `.vm-nav-t`: the title of a pushed page. */
export function NavTitle({ children }: { children: string }) {
  const p = usePalette();
  return (
    <Text accessibilityRole="header" numberOfLines={1} adjustsFontSizeToFit maxFontSizeMultiplier={1.2} style={{ flexShrink: 1, fontSize: 17, fontWeight: '600', color: p.ink }}>
      {children}
    </Text>
  );
}

/**
 * A pushed page. `back` is the label of where it came from. On the iPad the bar shows the title (or the way back when the board
 * draws one), and `centered` puts the page's column in the middle as the voice's board does.
 */
export function Page({
  testID,
  title,
  crumb,
  back,
  actions = [],
  max,
  centered,
  wideBack,
  over,
  panel,
  searched,
  paper,
  gutter = 28,
  children,
}: {
  testID: string;
  title: string;
  /** Where the page hangs from, before its title in the iPad's bar. */
  crumb?: string;
  back: { label: string; onPress: () => void };
  actions?: readonly PageAction[];
  max: number;
  centered?: boolean;
  /** A page of the author space: its bar on the iPad is the way back, with no sidebar and none of the work's views. */
  wideBack?: boolean;
  /** What lies over the page without moving it: the notice with its «Deshacer», the iPhone's sheet. */
  over?: ReactNode;
  /** The iPad's column at the right of the page. */
  panel?: ReactNode;
  /** Whether a result of the search is read on this page: the strip then stands under the bar. */
  searched?: (result: SearchResult) => boolean;
  /** The iPad's page on paper, where its board draws it so. */
  paper?: boolean;
  /** The iPad's margin at each side of the column. */
  gutter?: number;
  children: ReactNode;
}) {
  const hit = useTrip(searched ?? nowhere);
  const toSearch = useTravel().back;
  const strip = searched ? <SearchStrip here={searched} /> : null;
  const { width } = useWindowDimensions();
  const scroll = useRef<ComponentRef<typeof ScrollView>>(null);
  const drawn = <Bringer scroll={scroll}>{children}</Bringer>;
  if (shellFor(width) === 'tabs') {
    return (
      <PhoneScreen testID={testID}>
        <NavBar
          back={hit ? { label: es.search.strip.backShort, onPress: toSearch } : back}
          title={<NavTitle>{title}</NavTitle>}
          actions={actions.map((action) => (
            <IconButton key={action.label} name={action.icon} label={action.label} onPress={action.onPress} disabled={action.disabled ?? !action.onPress} testID={action.testID} />
          ))}
        />
        {strip}
        <ScrollView ref={scroll} keyboardShouldPersistTaps="handled" automaticallyAdjustKeyboardInsets contentContainerStyle={{ paddingHorizontal: 16, paddingTop: hit ? 10 : 0, paddingBottom: 24 }} contentInsetAdjustmentBehavior="never">
          {drawn}
        </ScrollView>
        {over}
      </PhoneScreen>
    );
  }
  const buttons = actions.map((action) => (
    <BarButton key={action.label} label={action.label} icon={action.icon} disabled={action.disabled} onPress={action.onPress} testID={action.testID} />
  ));
  return (
    <Detail tone={paper ? 'paper' : 'window'} testID={testID}>
      {wideBack ? <BackBar title={title} back={back}>{buttons}</BackBar> : <WideBar crumb={crumb} title={title} panel={Boolean(panel)}>{buttons}</WideBar>}
      {strip}
      <View style={{ flex: 1, flexDirection: 'row' }}>
        <ScrollView ref={scroll} style={{ flex: 1 }} keyboardShouldPersistTaps="handled" automaticallyAdjustKeyboardInsets contentContainerStyle={{ paddingHorizontal: gutter, paddingTop: hit ? 10 : 0, paddingBottom: 24 }}>
          <View style={{ maxWidth: max, width: '100%', alignSelf: centered ? 'center' : 'flex-start' }}>{drawn}</View>
        </ScrollView>
        {panel}
      </View>
      {over}
    </Detail>
  );
}

/** The iPad's bar of a page of the author space: the way back at the left and the title in the middle, as the voice's board draws it. */
function BackBar({ title, back, children }: { title: string; back: { label: string; onPress: () => void }; children?: ReactNode }) {
  const p = usePalette();
  return (
    <View style={{ height: BAR, flexDirection: 'row', alignItems: 'center', gap: 4, paddingHorizontal: 12 }}>
      <Pressable
        accessibilityRole="button"
        accessibilityLabel={back.label}
        onPress={back.onPress}
        testID="nav-back"
        style={{ minHeight: 44, flexDirection: 'row', alignItems: 'center', maxWidth: 150 }}
      >
        <Icon name="chevron-left" size={24} color={p.moss} />
        <Text numberOfLines={1} maxFontSizeMultiplier={1.2} style={{ fontSize: 17, color: p.moss }}>
          {back.label}
        </Text>
      </Pressable>
      <View style={{ flex: 1 }} />
      <NavTitle>{title}</NavTitle>
      <View style={{ flex: 1 }} />
      {children}
    </View>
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
