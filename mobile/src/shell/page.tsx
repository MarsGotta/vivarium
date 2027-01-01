// The frame of a page that hangs from the Cuaderno or from Tú, as the boards draw it: on the iPhone a navigation bar with the way
// back, the title in the middle and the actions at the right; on the iPad the detail's bar with the title and the actions.
import { type ComponentRef, type ReactNode, useRef } from 'react';
import { Pressable, ScrollView, Text, View, useWindowDimensions } from 'react-native';

import { BAR, shellFor } from '../platform/layout';
import { BarButton, WideBar } from './bar';
import { Detail } from '../ui/wide';
import { NavBar, PhoneScreen } from '../ui/phone';
import { usePalette } from '../theme/palette';
import { Bringer } from '../ui/bring';
import { Icon } from '../ui/Icon';
import { IconButton } from '../ui/kit';
import { NavTitle } from '../ui/page-parts';
import '../ui/icons';

export interface PageAction {
  readonly label: string;
  readonly icon: string;
  readonly onPress?: () => void;
  readonly disabled?: boolean;
  readonly testID?: string;
}

/** A pushed page. `back` is the label of where it came from. On the iPad the bar shows the title (or the way back when the board
 * draws one), and `centered` puts the page's column in the middle as the voice's board does. */
export interface PageProps {
  readonly testID: string;
  readonly title: string;
  /** Where the page hangs from, before its title in the iPad's bar. */
  readonly crumb?: string;
  readonly back: { label: string; onPress: () => void };
  readonly actions?: readonly PageAction[];
  readonly max: number;
  readonly centered?: boolean;
  /** A page of the author space: its bar on the iPad is the way back, with no sidebar and none of the work's views. */
  readonly wideBack?: boolean;
  /** What lies over the page without moving it: the notice with its «Deshacer», the iPhone's sheet. */
  readonly over?: ReactNode;
  /** The iPad's column at the right of the page. */
  readonly panel?: ReactNode;
  /** What stands under the bar: the strip of a search that brought her here. */
  readonly strip?: ReactNode;
  /** The strip is there: the column starts a little lower. */
  readonly found?: boolean;
  /** The iPad's page on paper, where its board draws it so. */
  readonly paper?: boolean;
  /** The iPad's margin at each side of the column. */
  readonly gutter?: number;
  readonly children: ReactNode;
}

export function Page({ testID, title, crumb, back, actions = [], max, centered, wideBack, over, panel, strip = null, found = false, paper, gutter = 28, children }: PageProps) {
  const { width } = useWindowDimensions();
  const scroll = useRef<ComponentRef<typeof ScrollView>>(null);
  const drawn = <Bringer scroll={scroll}>{children}</Bringer>;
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
        {strip}
        <ScrollView ref={scroll} keyboardShouldPersistTaps="handled" automaticallyAdjustKeyboardInsets contentContainerStyle={{ paddingHorizontal: 16, paddingTop: found ? 10 : 0, paddingBottom: 24 }} contentInsetAdjustmentBehavior="never">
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
        <ScrollView ref={scroll} style={{ flex: 1 }} keyboardShouldPersistTaps="handled" automaticallyAdjustKeyboardInsets contentContainerStyle={{ paddingHorizontal: gutter, paddingTop: found ? 10 : 0, paddingBottom: 24 }}>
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
