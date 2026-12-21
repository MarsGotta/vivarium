// The frame of a page that hangs from the Cuaderno or from Tú, as the boards draw it: on the iPhone a navigation bar with the way
// back, the title in the middle and the actions at the right; on the iPad the detail's bar with the title and the actions.
import { KiButton } from '@kimen/react-native/ki-button';
import { KiIcon } from '@kimen/react-native/ki-icon';
import { type ReactNode } from 'react';
import { Pressable, ScrollView, Text, View, useWindowDimensions } from 'react-native';

import { shellFor } from '../model/layout';
import { Detail } from '../shell/wide';
import { NavBar, PhoneScreen } from '../shell/phone';
import { usePalette, withAlpha } from '../theme/palette';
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

/** `.vm-nav-t`: the title of a pushed page. */
function NavTitle({ children }: { children: string }) {
  const p = usePalette();
  return (
    <Text accessibilityRole="header" numberOfLines={1} style={{ fontSize: 17, fontWeight: '600', color: p.ink }}>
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
  back,
  actions = [],
  max,
  centered,
  wideBack,
  children,
}: {
  testID: string;
  title: string;
  back: { label: string; onPress: () => void };
  actions?: readonly PageAction[];
  max: number;
  centered?: boolean;
  /** The iPad's bar shows the way back in place of the title, and the title in the middle (the voice's board). */
  wideBack?: boolean;
  children: ReactNode;
}) {
  const p = usePalette();
  const { width } = useWindowDimensions();
  if (shellFor(width) === 'tabs') {
    return (
      <PhoneScreen testID={testID}>
        <NavBar
          back={back}
          title={<NavTitle>{title}</NavTitle>}
          actions={actions.map((action) => (
            <IconButton key={action.label} name={action.icon} label={action.label} onPress={action.onPress} disabled={action.disabled ?? !action.onPress} testID={action.testID} />
          ))}
        />
        <ScrollView contentContainerStyle={{ paddingHorizontal: 16, paddingBottom: 24 }} contentInsetAdjustmentBehavior="never">
          {children}
        </ScrollView>
      </PhoneScreen>
    );
  }
  return (
    <Detail tone="window" testID={testID}>
      <View style={{ height: 50, flexDirection: 'row', alignItems: 'center', gap: 4, paddingHorizontal: 12 }}>
        {wideBack ? (
          <>
            <Pressable
              accessibilityRole="button"
              accessibilityLabel={back.label}
              onPress={back.onPress}
              testID="nav-back"
              style={{ minHeight: 44, flexDirection: 'row', alignItems: 'center', maxWidth: 150 }}
            >
              <Icon name="chevron-left" size={24} color={p.moss} />
              <Text numberOfLines={1} style={{ fontSize: 17, color: p.moss }}>
                {back.label}
              </Text>
            </Pressable>
            <View style={{ flex: 1 }} />
            <NavTitle>{title}</NavTitle>
            <View style={{ flex: 1 }} />
          </>
        ) : (
          <>
            <View style={{ paddingLeft: 8 }}>
              <NavTitle>{title}</NavTitle>
            </View>
            <View style={{ flex: 1 }} />
          </>
        )}
        {actions.map((action) => (
          <KiButton
            key={action.label}
            variant="quaternary"
            size="sm"
            disabled={action.disabled ?? !action.onPress}
            onClick={action.onPress}
            start={<KiIcon name={action.icon} />}
            testID={action.testID}
          >
            {action.label}
          </KiButton>
        ))}
      </View>
      <ScrollView contentContainerStyle={{ paddingHorizontal: 28, paddingBottom: 24 }}>
        <View style={{ maxWidth: max, width: '100%', alignSelf: centered ? 'center' : 'flex-start' }}>{children}</View>
      </ScrollView>
    </Detail>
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
            <Text numberOfLines={1} style={{ fontSize: 13, fontWeight: on ? '600' : '500', color: p.ink }}>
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
