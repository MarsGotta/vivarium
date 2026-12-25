// `.vt-bar`: the iPad's bar over the detail, one for every screen. It says where she is, keeps Mapa and Métricas always at hand and,
// after a line, holds the actions of what is open. The iPhone has its own bar (`NavBar`) and never draws this one.
import { KiButton } from '@kimen/react-native/ki-button';
import { KiIcon } from '@kimen/react-native/ki-icon';
import { router } from 'expo-router';
import { es } from '@ui/copy/es';
import { Children, createContext, useContext, type ReactNode } from 'react';
import { Pressable, Text, View } from 'react-native';

import { useSpace } from '../lib/space-context';
import { useLate } from '../lib/use-wait';
import { places as words, sidebar } from '../model/copy';
import { BAR } from '../model/layout';
import { SHOW_AFTER } from '../model/waits';
import { usePalette } from '../theme/palette';
import { Icon } from '../ui/Icon';
import '../ui/icons';
import { IconButton } from '../ui/kit';
import { WaitMark } from '../ui/waits';
import { useBarWords, useSide } from './side';

/** Whether the bar an action stands in has room for words. */
const InWords = createContext(true);

interface BarButtonProps {
  readonly label: string;
  readonly icon: string;
  readonly onPress?: () => void;
  readonly disabled?: boolean;
  /** Its work is under way: it is off and spins without changing its width. */
  readonly busy?: boolean;
  readonly testID?: string;
}

/** An action of the bar: its icon and its word, or the icon alone, a 44 point target, where the bar has no room for words. */
export function BarButton({ label, icon, onPress, disabled, busy = false, testID }: BarButtonProps) {
  const inWords = useContext(InWords);
  const spinning = useLate(busy, SHOW_AFTER);
  const off = busy || (disabled ?? !onPress);
  if (!inWords) {
    return (
      <WaitMark waiting={busy} doing={label}>
        <IconButton name={icon} label={label} onPress={onPress} disabled={off} testID={testID} />
      </WaitMark>
    );
  }
  // Kimen's button puts itself at the top of the row that holds it: in a box of its own it stays on the bar's middle line.
  return (
    <View>
      <KiButton variant="quaternary" size="sm" disabled={off && !spinning} loading={spinning} loadingLabel={label} onClick={busy ? undefined : onPress} start={<KiIcon name={icon} />} testID={testID}>
        {label}
      </KiButton>
    </View>
  );
}

/** The view that is open, pressed in the bar: a chip on the moss tint, or its icon on a round of the same tint. */
function OpenPlace({ label, icon, onPress, testID }: Required<Omit<BarButtonProps, 'disabled' | 'busy'>>) {
  const p = usePalette();
  const inWords = useContext(InWords);
  return (
    <Pressable
      testID={testID}
      accessibilityRole="button"
      accessibilityLabel={label}
      accessibilityState={{ selected: true }}
      onPress={onPress}
      hitSlop={inWords ? { top: 6, bottom: 6 } : undefined}
      style={{
        minHeight: inWords ? 32 : 44,
        width: inWords ? undefined : 44,
        paddingHorizontal: inWords ? 12 : 0,
        borderRadius: 22,
        flexDirection: 'row',
        alignItems: 'center',
        justifyContent: 'center',
        gap: 6,
        backgroundColor: p.mossTint,
      }}
    >
      <Icon name={icon} size={inWords ? 13 : 22} color={inWords ? p.mossInk : p.moss} />
      {inWords ? <Text style={{ fontSize: 12, fontWeight: '500', color: p.mossInk }}>{label}</Text> : null}
    </Pressable>
  );
}

/** The magnifier, an icon by itself wherever the bar stands, lit on its page. */
function SearchPlace() {
  const { here } = useSide();
  const open = () => router.navigate('/buscar');
  return (
    <InWords.Provider value={false}>
      {here === 'buscar' ? (
        <OpenPlace label={es.search.heading} icon="search" onPress={open} testID="open-search" />
      ) : (
        <BarButton label={es.search.heading} icon="search" onPress={open} testID="open-search" />
      )}
    </InWords.Provider>
  );
}

/** The magnifier, Mapa and Métricas. `centre` is the root the map opens around, when the page is about one. */
function Places({ centre }: { centre?: string }) {
  const { here } = useSide();
  const { current } = useSpace();
  if (!current) return null;
  const work = current.id;
  const place = (route: 'mapa' | 'metricas', label: string, icon: string, onPress: () => void) => {
    const Button = here === route ? OpenPlace : BarButton;
    return <Button label={label} icon={icon} onPress={onPress} testID={`place-${route}`} />;
  };
  return (
    <>
      <SearchPlace />
      {place('mapa', words.map, 'waypoints', () => router.navigate({ pathname: '/mapa', params: centre ? { work, centre } : { work } }))}
      {place('metricas', words.metrics, 'chart-column', () => router.navigate('/metricas'))}
    </>
  );
}

/** The line between the two views of the work and the actions of what is open. */
function Divider() {
  const p = usePalette();
  return <View testID="bar-divider" style={{ width: 1, height: 20, marginHorizontal: 6, backgroundColor: p.line2 }} />;
}

interface WideBarProps {
  /** What the open thing hangs from, said before its name: «Personajes /». */
  readonly crumb?: string | null;
  readonly title: string;
  /** Whether the page has the work's two views at hand; the pages of the author space have not. */
  readonly places?: boolean;
  /** The root the page is about: the map opens around it. */
  readonly centre?: string;
  /** Whether the column at the right is open, which leaves the bar room for icons alone. */
  readonly panel?: boolean;
  /** The actions of what is open. */
  readonly children?: ReactNode;
}

export function WideBar({ crumb, title, places = true, centre, panel = false, children }: WideBarProps) {
  const p = usePalette();
  const { shown, show } = useSide();
  const { current } = useSpace();
  const inWords = useBarWords(panel);
  const actions = Children.toArray(children).length > 0;
  return (
    <InWords.Provider value={inWords}>
      <View testID="wide-bar" style={{ height: BAR, flexDirection: 'row', alignItems: 'center', gap: 4, paddingHorizontal: 12 }}>
        {shown ? null : <IconButton name="panel-left" label={sidebar.show} onPress={show} testID="show-sidebar" />}
        {crumb ? (
          <Text numberOfLines={1} style={{ paddingLeft: shown ? 8 : 0, fontSize: 15, color: p.ink3 }}>
            {`${crumb} /`}
          </Text>
        ) : null}
        <Text accessibilityRole="header" numberOfLines={1} style={{ flexShrink: 1, paddingLeft: crumb || !shown ? 0 : 8, fontSize: 17, fontWeight: '600', color: p.ink }}>
          {title}
        </Text>
        <View style={{ flex: 1 }} />
        {places ? <Places centre={centre} /> : null}
        {places && current && actions ? <Divider /> : null}
        {children}
      </View>
    </InWords.Provider>
  );
}
