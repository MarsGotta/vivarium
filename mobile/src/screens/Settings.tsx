// P15 Ajustes, for this wave its Conexiones and Archivos: the Mac (reached over the same Wi-Fi or Tailscale), Claude and Codex «en el
// Mac», and where the works live. The rest of the board waits for its wave.
import { router, useLocalSearchParams } from 'expo-router';
import { useEffect, useRef, useState } from 'react';
import { ScrollView, Text, View, useWindowDimensions } from 'react-native';

import { useHub } from '../lib/hub-context';
import { useSync } from '../lib/use-sync';
import { hub as words, settings, you } from '../model/copy';
import { shellFor } from '../model/layout';
import { stateText } from '../model/status';
import { usePalette } from '../theme/palette';
import { Btn, Group, Row, Sec, prose } from '../ui/kit';
import { Detail, SideRow } from '../shell/wide';
import { LargeTitle, NavBar, PhoneBody, PhoneScreen } from '../shell/phone';
import { useInsets } from '../ui/insets';
import { TextButton } from '../ui/roots-kit';
import { HealthSheet, useHealth } from './Health';
import { PairingSheet } from './PairingSheet';

function Connections() {
  const { mac, state, facts, refresh } = useHub();
  const sync = useSync();
  const [pairing, setPairing] = useState(false);
  useEffect(() => {
    void refresh();
    // Looking again when the screen opens: the Mac may have come back since the app last met it.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);
  const offline = state.kind === 'none' || state.kind === 'offline' || state.kind === 'forgotten';
  const known = (value: boolean | undefined) => (value === undefined ? words.unknown : value ? words.connected : words.notConnected);
  return (
    <>
      <Group testID="connections">
        <Row
          title={words.mac}
          detail={mac?.name}
          meta={state.kind === 'none' ? undefined : stateText(state)}
          trailing={
            state.kind === 'none' || state.kind === 'forgotten' ? (
              <Btn small variant="secondary" label={words.macConnect} onPress={() => setPairing(true)} testID="connect-mac" />
            ) : undefined
          }
          testID="mac-row"
        />
        {sync.line.kind !== 'none' ? (
          <Row
            title={sync.line.text}
            warn={sync.line.kind === 'choose'}
            chevron={sync.line.kind === 'choose' ? 'right' : undefined}
            onPress={sync.line.kind === 'choose' ? sync.openSheet : undefined}
            testID="sync-state"
          />
        ) : null}
        <Row title={words.claude} detail={words.onTheMac} meta={offline ? words.unknown : known(facts?.claude)} testID="claude-row" />
        <Row title={words.codex} detail={words.onTheMac} meta={offline ? words.unknown : known(facts?.codex)} testID="codex-row" />
      </Group>
      <PairingSheet visible={pairing} onClose={() => setPairing(false)} />
    </>
  );
}

function Files({ device }: { device: 'iPhone' | 'iPad' }) {
  return (
    <>
      <Sec>{settings.files}</Sec>
      <Group>
        <Row title={device === 'iPad' ? settings.filesRowIPad : settings.filesRow} testID="files-row" />
      </Group>
    </>
  );
}

export function Settings() {
  const { width } = useWindowDimensions();
  const p = usePalette();
  if (shellFor(width) === 'tabs') {
    return (
      <PhoneScreen testID="settings">
        <NavBar back={{ label: 'Tú', onPress: () => router.navigate('/tu') }} title={<NavTitle />} />
        <PhoneBody>
          <Sec first>{settings.connections}</Sec>
          <Connections />
          <Files device="iPhone" />
        </PhoneBody>
      </PhoneScreen>
    );
  }
  return <WideSettings />;
}

/**
 * The iPad's Ajustes, as its board draws it: the sections in the 320 point side column under «Ajustes» in Literata, and the page of
 * the one she is on beside it, with «Hecho» in its bar. The sections are the ones this app has: Conexiones and Archivos on the page,
 * and Salud, which opens over the list as the board's popover. On the iPhone Salud hangs from Tú.
 */
function WideSettings() {
  const p = usePalette();
  const insets = useInsets();
  const page = useRef<React.ComponentRef<typeof ScrollView>>(null);
  const [filesAt, setFilesAt] = useState(0);
  // `?health=1` opens Salud at once, as on Tú: the screenshots' way to it.
  const { health: opened } = useLocalSearchParams<{ health?: string }>();
  const [health, setHealth] = useState(opened === '1');
  const healthRead = useHealth();
  const warnings = healthRead.rows?.length ?? 0;
  return (
    <View style={{ flex: 1, flexDirection: 'row' }}>
      <View testID="settings-sections" style={{ width: 320, backgroundColor: p.panel, borderRightWidth: 1, borderRightColor: p.line, paddingTop: insets.top }}>
        <View style={{ height: 50, flexDirection: 'row', alignItems: 'center', paddingHorizontal: 10 }}>
          <Text accessibilityRole="header" style={[prose(), { paddingLeft: 10, fontSize: 22, color: p.ink }]}>
            {settings.title}
          </Text>
        </View>
        <ScrollView contentContainerStyle={{ paddingHorizontal: 10, paddingVertical: 4 }}>
          <SideRow icon="plug" title={settings.connections} current onPress={() => page.current?.scrollTo({ y: 0 })} testID="section-connections" />
          <SideRow icon="folder" title={settings.files} onPress={() => page.current?.scrollTo({ y: filesAt })} testID="section-files" />
          <SideRow icon="heart-pulse" title={you.health} warn={warnings > 0} onPress={() => setHealth(true)} testID="open-health" />
        </ScrollView>
      </View>
      <Detail tone="window" testID="settings">
        <View style={{ height: 50, flexDirection: 'row', alignItems: 'center', gap: 4, paddingHorizontal: 12 }}>
          <Text accessibilityRole="header" numberOfLines={1} style={{ paddingLeft: 8, fontSize: 17, fontWeight: '600', color: p.ink }}>
            {settings.connections}
          </Text>
          <View style={{ flex: 1 }} />
          <TextButton label={settings.done} onPress={() => router.navigate('/ramas')} testID="settings-done" />
        </View>
        <ScrollView ref={page} contentContainerStyle={{ paddingHorizontal: 28, paddingBottom: 24 }}>
          <View style={{ maxWidth: 600 }}>
            <Sec first>{settings.connections}</Sec>
            <Connections />
            <View onLayout={(event) => setFilesAt(event.nativeEvent.layout.y)}>
              <Files device="iPad" />
            </View>
          </View>
        </ScrollView>
      </Detail>
      <HealthSheet visible={health} onClose={() => setHealth(false)} health={healthRead} />
    </View>
  );
}

function NavTitle() {
  const p = usePalette();
  return (
    <Text accessibilityRole="header" style={{ textAlign: 'center', fontSize: 17, fontWeight: '600', color: p.ink }}>
      {settings.title}
    </Text>
  );
}
