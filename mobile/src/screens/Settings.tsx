// P15 Ajustes, for this wave its Conexiones and Archivos: the Mac (reached over the same Wi-Fi or Tailscale), Claude and Codex «en el
// Mac», and where the works live. The rest of the board waits for its wave.
import { router } from 'expo-router';
import { useEffect, useState } from 'react';
import { Text, View, useWindowDimensions } from 'react-native';

import { useHub } from '../lib/hub-context';
import { useSync } from '../lib/use-sync';
import { hub as words, settings } from '../model/copy';
import { shellFor } from '../model/layout';
import { stateText } from '../model/status';
import { usePalette } from '../theme/palette';
import { Btn, Group, Row, Sec, prose } from '../ui/kit';
import { Detail } from '../shell/wide';
import { LargeTitle, NavBar, PhoneBody, PhoneScreen } from '../shell/phone';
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
  return (
    <Detail tone="window" testID="settings">
      <View style={{ height: 50, flexDirection: 'row', alignItems: 'center', paddingHorizontal: 12 }}>
        <Text accessibilityRole="header" style={[prose(), { paddingLeft: 16, fontSize: 24, color: p.ink }]}>
          {settings.connections}
        </Text>
        <View style={{ flex: 1 }} />
        <Btn small variant="quiet" label={settings.done} onPress={() => router.navigate('/ramas')} testID="settings-done" />
      </View>
      <View style={{ paddingHorizontal: 28 }}>
        <View style={{ maxWidth: 600 }}>
          <Sec first>{settings.connections}</Sec>
          <Connections />
          <Files device="iPad" />
        </View>
      </View>
    </Detail>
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
