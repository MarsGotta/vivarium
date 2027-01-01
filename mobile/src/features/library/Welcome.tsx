// P1 Bienvenida: the words of the app, the AI «si la quieres» (the Mac, where Claude and Codex work) and the way in.
import { es } from '@ui/copy/es';
import { router } from 'expo-router';
import { useState } from 'react';
import { ScrollView, Text, View, useWindowDimensions } from 'react-native';

import { useHub } from '../phone/hub-context';
import { hub as words, welcome, type Device } from '../../copy/copy';
import { shellFor } from '../../platform/layout';
import { usePalette } from '../../theme/palette';
import { Emblem } from '../../ui/emblem';
import { Icon } from '../../ui/Icon';
import { Btn, Foot, Group, Row, Sec, prose } from '../../ui/kit';
import { PairingSheet } from '../phone/PairingSheet';
import { useInsets } from '../../ui/insets';
import { titleCap } from '../../ui/title-cap';

function Brand({ size }: { size: 'phone' | 'wide' }) {
  const p = usePalette();
  const wide = size === 'wide';
  return (
    <View style={{ flexDirection: 'row', alignItems: 'center', gap: 14, ...(wide ? { marginBottom: 12 } : { marginTop: 10, marginHorizontal: 4, marginBottom: 4 }) }}>
      <Emblem />
      <View style={{ flexShrink: 1 }}>
        <Text accessibilityRole="header" maxFontSizeMultiplier={titleCap(wide ? 34 : 30)} style={[prose(true, wide ? 34 : 30), { fontSize: wide ? 34 : 30, lineHeight: wide ? 40 : 36, color: p.ink }]}>
          Vivarium
        </Text>
        <Text style={{ fontSize: 15, color: p.ink3 }}>{welcome.tagline}</Text>
      </View>
    </View>
  );
}

function Vocabulary() {
  return (
    <>
      <Sec>{welcome.vocabularyTitle}</Sec>
      <Group testID="vocabulary">
        {welcome.vocabulary.map((entry) => (
          <Row key={entry.term} icon={entry.icon} strong title={entry.term} detail={entry.text} />
        ))}
      </Group>
    </>
  );
}

function Ai({ onConnect }: { onConnect: () => void }) {
  const p = usePalette();
  const { state } = useHub();
  const linked = state.kind === 'connected' || state.kind === 'checking';
  return (
    <Group testID="ai">
      <Row
        title={welcome.mac.name}
        detail={welcome.mac.detail}
        trailing={
          linked ? (
            <View testID="mac-linked" style={{ flexDirection: 'row', alignItems: 'center', gap: 4 }}>
              <Icon name="check" size={16} color={p.moss} />
              <Text style={{ fontSize: 15, color: p.moss }}>{words.welcomeConnected}</Text>
            </View>
          ) : (
            <Btn small variant="secondary" label={welcome.mac.connect} onPress={onConnect} testID="connect-mac" />
          )
        }
      />
      <Row
        title={welcome.dictation.name}
        detail={welcome.dictation.detail}
        trailing={
          <View style={{ flexDirection: 'row', alignItems: 'center', gap: 4 }}>
            <Icon name="check" size={16} color={p.moss} />
            <Text style={{ fontSize: 15, color: p.moss }}>{welcome.dictation.ready}</Text>
          </View>
        }
      />
    </Group>
  );
}

const start = () => router.replace('/ramas');
const bring = () => router.push('/traer-espacio');

export function Welcome() {
  const { width } = useWindowDimensions();
  const device: Device = shellFor(width) === 'sidebar' ? 'iPad' : 'iPhone';
  const p = usePalette();
  const insets = useInsets();
  const [pairing, setPairing] = useState(false);
  const sheet = <PairingSheet visible={pairing} onClose={() => setPairing(false)} />;

  if (device === 'iPhone') {
    return (
      <View testID="welcome" style={{ flex: 1, backgroundColor: p.window, paddingTop: insets.top }}>
        <ScrollView contentContainerStyle={{ paddingHorizontal: 16, paddingBottom: 16 }}>
          <Brand size="phone" />
          <Vocabulary />
          <Sec>{welcome.aiTitle}</Sec>
          <Ai onConnect={() => setPairing(true)} />
          <Foot>{welcome.livesIPhone}</Foot>
        </ScrollView>
        <View style={{ paddingTop: 6, paddingHorizontal: 10, paddingBottom: Math.max(insets.bottom, 16), gap: 2, backgroundColor: p.window }}>
          <Btn wide label={welcome.start} onPress={start} testID="start" />
          <View style={{ flexDirection: 'row', flexWrap: 'wrap', justifyContent: 'space-around' }}>
            <Btn variant="quiet" label={welcome.withoutAi} onPress={start} testID="start-without-ai" />
            <Btn variant="quiet" label={es.cloud.bring.option} onPress={bring} testID="bring-my-space" />
          </View>
        </View>
        {sheet}
      </View>
    );
  }
  return (
    <View testID="welcome" style={{ flex: 1, backgroundColor: p.window, paddingTop: insets.top }}>
      <View style={{ height: 50 }} />
      <ScrollView contentContainerStyle={{ paddingHorizontal: 28, paddingBottom: 24 }}>
        <View style={{ width: '100%', maxWidth: 880, alignSelf: 'center', marginTop: 24, flexDirection: 'row', gap: 28 }}>
          <View style={{ flex: 1 }}>
            <Brand size="wide" />
            <Vocabulary />
          </View>
          <View style={{ flex: 1 }}>
            <View style={{ marginTop: 84 - 18 }}>
              <Sec>{welcome.aiTitle}</Sec>
            </View>
            <Ai onConnect={() => setPairing(true)} />
            <Foot>{welcome.aiFootIPad}</Foot>
            <Foot style={{ marginTop: 18 }}>{welcome.livesIPad}</Foot>
            <Group style={{ marginTop: 10 }}>
              <Row icon="cloud-download" title={es.cloud.bring.option} detail={es.cloud.bring.optionWhy} chevron="right" onPress={bring} testID="bring-my-space" />
            </Group>
            <View style={{ flexDirection: 'row', gap: 10, marginTop: 28 }}>
              <Btn label={welcome.start} onPress={start} style={{ flex: 1 }} testID="start" />
              <Btn label={welcome.withoutAi} variant="secondary" onPress={start} testID="start-without-ai" />
            </View>
          </View>
        </View>
      </ScrollView>
      {sheet}
    </View>
  );
}
